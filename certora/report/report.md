# AutoProver report: `channel`

- **Result:** 22 properties, 24 rules, **all VERIFIED**, all non-vacuous (`rule_sanity` advanced). No suspected bugs.
- **Scope:** `contracts/channel` only. `channel-factory` is out of scope.
- **Method:** Certora's `certora-autoprover-soroban` skill (AutoProver `3b9c029e`, branch `cnandi/soroban-skill`), with Claude Code as the agent and the judge in sequential mode.
- **Prover:** a local build of `Certora/CertoraProver` master `b65ac9c` (2026-11-30), run in Docker, not the Certora cloud, because no `CERTORAKEY` was available. Settings: `loop_iter` 3, `optimistic_loop` off, no token model.
- **Mutation checks:** 4 out of 4 injected bugs were caught by the rule written for them.

## Verdicts by group

| Group | Property | Rule(s) | Verdict |
|---|---|---|---|
| Access control | `top_up` needs funder auth | `top_up_requires_funder_auth` | VERIFIED |
| | `__constructor` needs `from` auth, for every amount | `constructor_requires_funder_auth` | VERIFIED |
| | `settle` needs recipient auth | `settle_requires_recipient_auth` | VERIFIED |
| | `close` needs recipient auth | `close_requires_recipient_auth` | VERIFIED |
| | `close_start` needs funder auth | `close_start_requires_funder_auth` | VERIFIED |
| | `refund` needs funder auth | `refund_requires_funder_auth` | VERIFIED |
| Negative amounts rejected | `top_up`, `__constructor`, `settle`, `close` | `*_rejects_negative_amount` (4 rules) | VERIFIED |
| Withdrawal accounting | `settle` records `max(withdrawn, amount)` | `settle_records_cumulative_withdrawal` | VERIFIED |
| | `close` records `max(withdrawn, amount)` | `close_records_cumulative_withdrawal` | VERIFIED |
| | Withdrawn amount is never negative (invariant) | `withdrawn_non_negative_{constructor,settle,close}` | VERIFIED |
| Close lifecycle and waiting period | `settle` does not change the close state | `settle_preserves_close_state` | VERIFIED |
| | `close` makes the close effective now | `close_makes_close_effective_now` | VERIFIED |
| | `close` does not move an effective close | `close_keeps_an_effective_close` | VERIFIED |
| | `close_start` gives the full waiting period | `close_start_gives_full_waiting_period` | VERIFIED |
| | `close_start` fails once the close is effective | `close_start_cannot_reopen_effective_close` | VERIFIED |
| | `refund` only after the close is effective | `refund_only_after_close_is_effective` | VERIFIED |
| Configuration and state preservation | `__constructor` stores token, from, to, key, period | `constructor_stores_configuration` | VERIFIED |
| | `top_up` changes neither withdrawn nor the close state | `top_up_preserves_channel_state` | VERIFIED |
| | `refund` changes neither withdrawn nor the close state | `refund_preserves_withdrawal_record` | VERIFIED |

## Mutation checks

Each bug was put into `lib.rs`, proved, and then removed (the restored file has the same SHA-1).

| Injected bug | Caught by |
|---|---|
| `settle` without `to.require_auth()` | `settle_requires_recipient_auth` |
| `settle` records `payout` instead of `amount` | `settle_records_cumulative_withdrawal` |
| `close_start` adds `refund_waiting_period / 2` | `close_start_gives_full_waiting_period` |
| `refund` allowed one ledger early | `refund_only_after_close_is_effective` |

The mutated run covered `withdrawal` and `closing`. In those two modules, no other rule changed verdict.

## Coverage gaps

- **Token movements (no token model).** The prover does not follow token calls, so no rule checks:
  - that `settle` and `close` transfer exactly `amount - withdrawn` to the recipient;
  - that `refund` and the `close` auto-refund send the balance to the funder;
  - that `top_up` moves exactly `amount` from the funder.

  `certora-cvlr setup --token-model` would cover these. Verdicts then assume a standard SEP-41 token.
- **Commitment signature.** That `ed25519_verify` checks the stored key over the right payload is not checked: cryptography is excluded on this backend.
- **Events.** `Open`, `Close`, `Withdraw` and `Refund` cannot be observed by CVLR.
- **Liveness.** That `close` succeeds even when the auto-refund fails (the `try_transfer` design) is an acceptance property, which this backend cannot state.
- **Getters (`views`).** No properties. `balance` and `deposited` read the unfollowed token.

Property classes with no property, by design: division rounding (no division), fees and splits (none), price or ordering advantage (no price), two roles with one address (`from == to` changes no accounting in this contract).

## Assumptions behind the verdicts

- `withdrawn_non_negative_constructor` assumes no `WithdrawnAmount` entry before `__constructor`; the host runs the constructor once, on a new instance.
- The `close_start` and `refund` rules assume `is_ok()` after the call; the host commits only `Ok` invocations.
- `close_keeps_an_effective_close` assumes the close was already effective (the property's precondition).
- The component rules assume no invariant. There is no bare `cvlr_assume!` beyond the three above.
- `loop_iter` 3 covers the loop in `token::Client::transfer` that builds its 3-argument vector. It is sound: `optimistic_loop` is off.

## Changes to the crate

`certora-cvlr setup` made these edits. None of them compiles into the contract unless the `certora` feature is on.

- `Cargo.toml`: pinned `cvlr` 0.6.2, `cvlr-soroban` and `cvlr-soroban-derive` 0.4.0, plus `[patch]` entries for the two `cvlr-soroban` crates (git rev `e69d7ac`).
- `contracts/channel/Cargo.toml`: the `certora` feature and one `certora_unit_*` feature per module.
- `contracts/channel/src/lib.rs`: `mod certora` and `impl Nondet` for `Error`, `DataKey` and `Commitment`.
- `contracts/channel/src/certora/`: the harness and the rule modules.
- `.gitignore`: `.certora`, `.certora_internal`, `certora_out`.

There were no dependency moves and no edits to the contract's own source.

## How to re-run

- **Cloud** (needs `CERTORAKEY`): `.certora_internal/cvlr/certora-cvlr prove . --package channel --component <module> --loop-iter 3`, then `wait <link> --for 480 --chain soroban`.
- **Local** (no key, needs only Docker): `certora/local/prove.sh [<module> ...]`, then `python3 certora/local/cex.py <module>` to print the counterexamples. The first call builds the image from `certora/local/Dockerfile` (about 6 minutes): CertoraProver `b65ac9c`, JDK 19, z3 5.5.0, cvc5 1.4.2, Rust 1.95.0 with `wasm32v1-none`, and `rustfilt`. Results go to `certora_out/<module>`. Run `docker build -t one-way-channel-certora:local certora/local` to rebuild the image after a change to the Dockerfile.

Modules: `invariant_rules`, `funding`, `withdrawal`, `closing`.
