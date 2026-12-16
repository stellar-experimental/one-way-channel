# AutoProver report: `channel`

- **Result:** 29 properties, 31 rules, **all VERIFIED**, all non-vacuous (`rule_sanity` advanced). No suspected bugs.
- **Scope:** `contracts/channel` only. `channel-factory` is out of scope.
- **Method:** Certora's `certora-autoprover-soroban` skill (AutoProver `3b9c029e`, branch `cnandi/soroban-skill`), with Claude Code as the agent and the judge in sequential mode.
- **Prover:** a local build of `Certora/CertoraProver` master `b65ac9c` (2026-11-30), run in Docker, not the Certora cloud, because no `CERTORAKEY` was available. Settings: `loop_iter` 3, `optimistic_loop` off, token model on.
- **Mutation checks:** 10 out of 10 injected bugs were caught by the rule written for them.

## Verdicts by group

| Group | Property | Rule(s) | Verdict |
|---|---|---|---|
| Token movements | `top_up` moves exactly `amount` from the funder to the channel | `top_up_moves_amount_from_funder` | VERIFIED |
| | `__constructor` moves exactly `amount` from `from` to the channel | `constructor_moves_amount_from_funder` | VERIFIED |
| | `settle` pays the recipient exactly `max(0, amount - withdrawn)` | `settle_pays_the_difference` | VERIFIED |
| | `close` pays the recipient exactly `max(0, amount - withdrawn)` | `close_pays_the_difference` | VERIFIED |
| | After `close`, the channel is empty, or the auto-refund failed and only the payout left | `close_leaves_the_channel_empty_or_unrefunded` | VERIFIED |
| | `close` gives the funder everything that left the channel beyond the payout | `close_refunds_the_rest_to_funder` | VERIFIED |
| | `refund` sends the whole balance to the funder | `refund_sends_whole_balance_to_funder` | VERIFIED |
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

For each bug, we changed one line of `lib.rs`, ran the target rules, and restored the file. The restored file has the same SHA-1 as before. Every target rule returned VIOLATED with a counterexample.

| Injected bug | Caught by |
|---|---|
| `settle` without `to.require_auth()` | `settle_requires_recipient_auth` |
| `settle` records `payout` instead of `amount` | `settle_records_cumulative_withdrawal` |
| `close_start` adds `refund_waiting_period / 2` | `close_start_gives_full_waiting_period` |
| `refund` allowed one ledger early | `refund_only_after_close_is_effective` |
| `top_up` transfers `amount - 1` | `top_up_moves_amount_from_funder`, `constructor_moves_amount_from_funder` |
| `settle` transfers `amount` instead of `payout` | `settle_pays_the_difference` |
| `close` transfers `amount` instead of `payout` | `close_pays_the_difference` |
| `close` auto-refunds `balance - 1` | `close_leaves_the_channel_empty_or_unrefunded` |
| `close` auto-refunds to the recipient | `close_refunds_the_rest_to_funder` |
| `refund` sends the balance to the recipient | `refund_sends_whole_balance_to_funder` |

The first four mutations ran before the token model, on all rules of `withdrawal` and `closing`. No other rule changed verdict. The last six ran with the token model, on their target rules only.

## Coverage gaps

- **Real token contracts.** The token rules use a model of a standard SEP-41 token. A token with fees, hooks or a different `balance` would need its own check.
- **Commitment signature.** No rule checks that `ed25519_verify` uses the stored key over the right payload. This backend excludes cryptography.
- **Events.** CVLR cannot observe `Open`, `Close`, `Withdraw` and `Refund`.
- **Liveness.** That `close` succeeds even when the auto-refund fails (the `try_transfer` design) is an acceptance property. This backend cannot state it. `close_leaves_the_channel_empty_or_unrefunded` covers only the safety side: a failed refund moves no tokens.
- **Getters (`views`).** No properties.

Property classes with no property, by design: division rounding (no division), fees and splits (none), price or ordering advantage (no price), two roles with one address (`from == to` changes no accounting in this contract).

## Assumptions behind the verdicts

- The token rules assume a standard SEP-41 token: `transfer` needs `from` auth and panics on a negative amount or a low balance. `try_transfer` can fail for any reason.
- The token rules assume that the funder, the recipient and the channel are different addresses, as each rule states. When two of them are the same, a transfer between them changes no balance, so the exact-amount assertions do not apply.
- `withdrawn_non_negative_constructor` assumes no `WithdrawnAmount` entry before `__constructor`. The host runs the constructor once, on a new instance.
- The `close_start` and `refund` rules assume `is_ok()` after the call. The host commits only `Ok` invocations.
- `close_keeps_an_effective_close` assumes the close was already effective (the property's precondition).
- The component rules assume no invariant. There is no bare `cvlr_assume!` beyond the ones above.
- `loop_iter` 3 covers the loop in `token::Client::transfer` that builds its 3-argument vector. It is sound because `optimistic_loop` is off.

## Changes to the crate

`certora-cvlr setup` made these edits. None of them changes the contract unless the `certora` feature is on.

- `Cargo.toml`: pinned `cvlr` 0.6.2, `cvlr-soroban` and `cvlr-soroban-derive` 0.4.0, plus `[patch]` entries for the two `cvlr-soroban` crates (git rev `e69d7ac`).
- `contracts/channel/Cargo.toml`: the `certora` feature and one `certora_unit_*` feature per module.
- `contracts/channel/src/lib.rs`: `mod certora`, `impl Nondet` for `Error`, `DataKey` and `Commitment`, and a `cfg`-gated `use`. With the `certora` feature, `token` resolves to `crate::certora::soroban_token_model`. Without it, `token` is `soroban_sdk::token` as before.
- `contracts/channel/src/certora/`: the rule modules, the nondeterminism helpers and the token model (`soroban_token_model.rs`).
- `.gitignore`: `.certora`, `.certora_internal`, `certora_out`.

There were no dependency moves and no edits to the contract's logic.

## Run times

The token model makes the transfer rules slow. The prover races z3, cvc5 and bitwuzla on each query, and bitwuzla 0.11.1 cut the `settle` proof by a factor of about 6.

| Rule | Without bitwuzla | With bitwuzla |
|---|---|---|
| `settle_pays_the_difference` | 25 min | 4.4 min |
| `close_pays_the_difference` | 82 min | not measured |
| `close_leaves_the_channel_empty_or_unrefunded` | 2 h 3 min | not measured |
| `close_refunds_the_rest_to_funder` | 5 h 3 min | not measured |

The other 27 rules each took under 9 minutes without bitwuzla. The `close` rules ran together in one container, and the `settle` times come from two back-to-back runs on the same machine.

## How to re-run

- **Cloud** (needs `CERTORAKEY`): `.certora_internal/cvlr/certora-cvlr prove . --package channel --component <module> --loop-iter 3`, then `wait <link> --for 480 --chain soroban`.
- **Local** (no key, needs only Docker): `certora/local/prove.sh [<module> ...]`, then `python3 certora/local/cex.py <module>` to print the counterexamples. Results go to `certora_out/<module>`.
  - The first call builds the image from `certora/local/Dockerfile`: CertoraProver `b65ac9c`, JDK 19, z3 5.5.0, cvc5 1.4.2, bitwuzla 0.11.1, Rust 1.95.0 with `wasm32v1-none`, and `rustfilt`.
  - After a change to the Dockerfile, rebuild the image with `docker build -t one-way-channel-certora:local certora/local`.
  - To run some rules of a module only, call `run_local.py` in the image: `docker run --rm -v "$PWD:/work" -v one-way-channel-certora-target:/work/target one-way-channel-certora:local python /work/certora/local/run_local.py /work <module> <rule> ...`.

Modules: `invariant_rules`, `funding`, `withdrawal`, `closing`.
