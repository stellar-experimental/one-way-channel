# AutoProver report: `channel`

- **Result:** 38 properties, 40 rules (38 assertion rules and 2 witness rules). All 40 are `VERIFIED` in a new run of all modules. No suspected bugs.
  - The 38 assertion rules passed `rule_sanity` `advanced`. The 2 witness rules (`cvlr_satisfy!`) found a witness.
- **Scope:** `contracts/channel` only. `channel-factory` is out of scope.
- **Method:** Certora's `certora-autoprover-soroban` skill (AutoProver `3b9c029e`), with Claude Code as the agent and the judge in sequential mode. The pull requests later merged: https://github.com/Certora/AutoProver/pull/393 (merge commit `2572164`) and https://github.com/Certora/autoprover-skill/pull/76 (merge commit `c785c5f`).
- **Prover:** a local build of `Certora/CertoraProver` master `b65ac9c` (2026-11-30), in Docker, not the Certora cloud. No `CERTORAKEY` was available.
- **Settings:** `loop_iter` 3, `optimistic_loop` off, `rule_sanity` `advanced`, `precise_bitwise_ops` on. The token model is on for all 40 rules.
  - Prover options for speed: `-depth 0` and `-solver [bitwuzla:def,z3:def,z3:arith2]`. "Run times" gives the effect of these options.
- **Mutation checks:** 28 mutations. 26 caught, 1 survivor (M27), 1 equivalent mutant (M28).
- **Gap:** the prover has no model of the signature check. No rule examines it, and mutation M27 shows it.

## Verdicts by group

The new run is one run of `certora/local/prove.sh`. It checked all 40 rules. Each module printed `N of N rules verified`, and the script ended with exit code 0.

After this run, the branch removed the empty `views` module. This change did not change the four rule modules. A build before the change and a build after it have equal code, equal data and the same rule names.

Then the branch removed the unused parts of the generated code: helpers, token model functions and the storage key variants that only they used. This change changed the code of the token model in the rule builds. A run of `certora/local/prove.sh` after the change verified all 40 rules in 1306 s. The times in this report are from the run before the change.

| Group | Property | Rule(s) | Verdict |
|---|---|---|---|
| Token movements | `top_up` moves `amount` from the funder to the channel | `top_up_moves_amount_from_funder` | VERIFIED |
|  | `__constructor` moves `amount` from `from` to the channel | `constructor_moves_amount_from_funder` | VERIFIED |
|  | `settle` pays the recipient `max(0, amount - withdrawn)` | `settle_pays_the_difference` | VERIFIED |
|  | `close` pays the recipient `max(0, amount - withdrawn)` | `close_pays_the_difference` | VERIFIED |
|  | After `close`, the channel is empty or holds its balance minus the payout | `close_leaves_the_channel_empty_or_unrefunded` | VERIFIED |
|  | `close` gives the funder the remainder that left the channel after the payout | `close_refunds_the_rest_to_funder` | VERIFIED |
|  | `refund` sends the full balance to the funder | `refund_sends_whole_balance_to_funder` | VERIFIED |
| Close witnesses (satisfy rules) | `close` can move the remaining balance out of the channel | `close_can_refund_the_remainder` | VERIFIED (witness) |
|  | `close` can pay the recipient and complete when the token refuses the refund | `close_returns_when_the_refund_is_refused` | VERIFIED (witness) |
| Access control | Funder auth is necessary for `top_up` | `top_up_requires_funder_auth` | VERIFIED |
|  | `from` auth is necessary for `__constructor`, for each amount | `constructor_requires_funder_auth` | VERIFIED |
|  | Recipient auth is necessary for `settle` | `settle_requires_recipient_auth` | VERIFIED |
|  | Recipient auth is necessary for `close` | `close_requires_recipient_auth` | VERIFIED |
|  | Funder auth is necessary for `close_start` | `close_start_requires_funder_auth` | VERIFIED |
|  | Funder auth is necessary for `refund` | `refund_requires_funder_auth` | VERIFIED |
| Negative amounts rejected | `top_up` rejects a negative amount | `top_up_rejects_negative_amount` | VERIFIED (no SMT query) |
|  | `__constructor` rejects a negative amount | `constructor_rejects_negative_amount` | VERIFIED (no SMT query) |
|  | `settle` rejects a negative amount | `settle_rejects_negative_amount` | VERIFIED (no SMT query) |
|  | `close` rejects a negative amount | `close_rejects_negative_amount` | VERIFIED (no SMT query) |
| Withdrawal accounting | `settle` records `max(withdrawn, amount)` | `settle_records_cumulative_withdrawal` | VERIFIED |
|  | `close` records `max(withdrawn, amount)` | `close_records_cumulative_withdrawal` | VERIFIED |
|  | The withdrawn amount is never negative (invariant) | `withdrawn_non_negative_{constructor,settle,close}` | VERIFIED |
| Close lifecycle and waiting period | `settle` does not change the close state | `settle_preserves_close_state` | VERIFIED |
|  | `close` makes the close effective at the current ledger, or keeps an earlier effective close | `close_makes_close_effective_now` | VERIFIED |
|  | `close` does not move an effective close | `close_keeps_an_effective_close` | VERIFIED |
|  | `close_start` gives the full waiting period | `close_start_gives_full_waiting_period` | VERIFIED |
|  | `close_start` does not succeed after the close is effective | `close_start_cannot_reopen_effective_close` | VERIFIED |
|  | `refund` only after the close is effective | `refund_only_after_close_is_effective` | VERIFIED |
| Configuration stays the same | `__constructor` stores token, from, to, key and period | `constructor_stores_configuration` | VERIFIED |
|  | `top_up` keeps the configuration | `top_up_keeps_configuration` | VERIFIED |
|  | `settle` keeps the configuration | `settle_keeps_configuration` | VERIFIED |
|  | `close` keeps the configuration | `close_keeps_configuration` | VERIFIED |
|  | `close_start` keeps the configuration | `close_start_keeps_configuration` | VERIFIED |
|  | `refund` keeps the configuration | `refund_keeps_configuration` | VERIFIED |
| Initial and preserved state | `__constructor` starts with 0 withdrawn and no close | `constructor_starts_with_nothing_withdrawn_and_no_close` | VERIFIED |
|  | `top_up` changes neither withdrawn nor the close state | `top_up_preserves_channel_state` | VERIFIED |
|  | `refund` changes neither withdrawn nor the close state | `refund_preserves_withdrawal_record` | VERIFIED |
|  | `close_start` changes neither withdrawn nor a token balance | `close_start_preserves_withdrawn_and_balances` | VERIFIED |

How to read the verdicts:

- `VERIFIED`: each assertion holds on all paths. The rule also passed `rule_sanity` `advanced`.
- `VERIFIED (witness)`: a satisfy rule (`cvlr_satisfy!`). The prover found one execution that reaches the end of the rule with the condition true. A satisfy rule has no sanity node.
- `VERIFIED (no SMT query)`: static analysis proved the assertions before the SMT step. The rule also passed `rule_sanity` `advanced`. See "Vacuity" below.

### Vacuity

- `rule_sanity` `advanced` adds a sanity check below each `Assertions` node. The check does not pass when no path reaches the end of the rule.
- A probe rule with contradictory assumptions and `cvlr_assert!(false)` got `SANITY_FAILED`. Thus the check flags contradictory assumptions.
- Known limit (from the Certora skill text, `SKILL.md`): when static analysis proves an assertion from the assumptions alone, the sanity check does not see a vacuity.
- A local probe showed this limit. The rule assumed `ok`, then asserted `ok`, after a call that cannot return `ok`. It passed its sanity check with a 10-line witness.
- The new run flagged these rules with "no SMT query was necessary":
  - `top_up_rejects_negative_amount` (M22 makes it `VIOLATED`)
  - `constructor_rejects_negative_amount` (no mutation makes it `VIOLATED`. M28 is equivalent)
  - `settle_rejects_negative_amount` (M23 makes it `VIOLATED`)
  - `close_rejects_negative_amount` (M24 makes it `VIOLATED`)
- The sanity witnesses of these rules go through the contract entry point (529 to 1919 lines). The vacuous probe had an empty call trace.

## Mutation checks

Each mutation changed `lib.rs` in a different copy of the repository, with the token model. Most runs used earlier copies of `withdrawal.rs` and `run_local.py`. Only M17b and M18b used the current text. The target rules then ran on the local prover. A target rule that returns `VIOLATED` catches the mutation.

| ID | Mutation | Target rule(s) | Result |
|---|---|---|---|
| M01 | `settle`: delete `to.require_auth()` | `settle_requires_recipient_auth` | caught |
| M02 | `settle`: store `payout`, not `amount`, as withdrawn | `settle_records_cumulative_withdrawal` | caught |
| M03 | `close_start`: wait `refund_waiting_period / 2` | `close_start_gives_full_waiting_period` | caught |
| M04 | `refund`: allow it one ledger before the effective ledger | `refund_only_after_close_is_effective` | caught |
| M05 | `top_up`: transfer `amount - 1` | `top_up_moves_amount_from_funder`, `constructor_moves_amount_from_funder` | caught |
| M06 | `settle`: transfer `amount`, not `payout` | `settle_pays_the_difference` | caught |
| M07 | `close`: transfer `amount`, not `payout` | `close_pays_the_difference` | caught |
| M08 | `close`: refund `balance - 1` | `close_leaves_the_channel_empty_or_unrefunded` | caught |
| M09 | `close`: refund to the recipient, not the funder | `close_refunds_the_rest_to_funder` | caught |
| M10 | `refund`: transfer to the recipient, not the funder | `refund_sends_whole_balance_to_funder` | caught |
| M11 | `top_up`: delete `from.require_auth()` | `top_up_requires_funder_auth`, `constructor_requires_funder_auth` | caught |
| M12 | `refund`: delete `from.require_auth()` | `refund_requires_funder_auth` | caught |
| M13 | `close_start`: effective-close check `>=` becomes `>` | `close_start_cannot_reopen_effective_close` | caught |
| M14 | `close`: `if !already_effective` becomes `if true` | `close_keeps_an_effective_close` | caught |
| M15 | `__constructor`: store close ledger 0 | `constructor_starts_with_nothing_withdrawn_and_no_close` | caught |
| M16 | `__constructor`: do not store `To` | `constructor_stores_configuration` | caught |
| M17b | `close`: delete the automatic refund | `close_can_refund_the_remainder` | caught |
| M18b | `close`: `try_transfer` becomes `transfer` for the refund | `close_returns_when_the_refund_is_refused` | caught |
| M19 | `close`: store close ledger 0 | `close_makes_close_effective_now` | caught |
| M20 | `settle`: overwrite `To` with the funder | `settle_keeps_configuration` | caught |
| M21 | `close_start`: set withdrawn to 0 | `close_start_preserves_withdrawn_and_balances` | caught |
| M22 | `top_up`: delete the `amount >= 0` check | `top_up_rejects_negative_amount` | caught |
| M23 | `settle`: delete the `amount >= 0` check | `settle_rejects_negative_amount` | caught |
| M24 | `close`: delete the `amount >= 0` check | `close_rejects_negative_amount` | caught |
| M25 | `close_start`: delete `from.require_auth()` | `close_start_requires_funder_auth` | caught |
| M26 | `close`: delete `to.require_auth()` | `close_requires_recipient_auth` | caught |
| M27 | `settle`: delete the signature check | `settle_requires_recipient_auth`, `settle_records_cumulative_withdrawal`, `settle_pays_the_difference` | **survivor** |
| M28 | `__constructor`: delete the `amount >= 0` check | `constructor_rejects_negative_amount` | equivalent |

- **M27, survivor:** the three `settle` rules stay `VERIFIED` without the signature check. "Coverage gaps" gives the cause.
- **M17b, M18b:** these rows ran on the current text of the two witness rules. For a satisfy rule, `VIOLATED` means that the prover found no witness.
- **M28, equivalent mutant:** `__constructor` calls `top_up`, and `top_up` has the same `amount >= 0` check. Thus the mutant rejects the same calls as the contract.
- **New prover options:** the table above comes from runs with the earlier options. After the option change, 12 mutants ran again, each one alone.
  - The mutants: M02, M05, M06, M07, M08, M09, M10, M14, M17b, M18b, M19 and M20.
  - All 12 made their target rules return `VIOLATED`. Thus these rules still catch these mutations with the new options.

## Coverage gaps

- **Commitment signature.** The prover has no model of the host function `verify_sig_ed25519`.
  - CertoraProver `CryptoModuleImpl.kt` implements only `compute_hash_keccak256`. For the other crypto functions, the host fallback gives only a label.
  - Thus the prover cannot give a correct result for a rule on the `ed25519_verify` call in `settle` and `close`. The suite has no such rule.
  - M27 shows the gap: three `settle` rules stay `VERIFIED` when `settle` does not check the signature.
  - `settle` and `close` call the same `Commitment::verify`. The unit test `test_invalid_signature` shows through `close` that an incorrect signature stops the call.
  - Unit tests: `test_invalid_signature` in `contracts/channel/src/test.rs` signs with an incorrect key and expects `close` to return an error. No unit test gives `settle` a bad signature.
- **Real token contracts.** The token model is a standard SEP-41 token. For a token with fees, hooks or a different `balance`, a different check is necessary.
- **Events.** CVLR cannot observe `Open`, `Close`, `Withdraw` and `Refund`.
- **Liveness.** A witness shows one execution, not all executions.
  - `close_returns_when_the_refund_is_refused` shows that `close` can pay the recipient and complete when the token refuses the refund. It does not prove this for each refused refund.
  - `close_can_refund_the_remainder` shows that the automatic refund can move the remaining balance out of the channel.
- **Behavior with no rule:**
  - The views `balance` and `deposited`.
  - `prepare_commitment`.
  - The error values of `close_start` and `refund`: `AlreadyClosed`, `NotClosed`, `RefundWaitingPeriodNotElapsed`.
  - A witness that `refund` succeeds when the current ledger is the effective ledger.
  - Token balances of holders other than the channel, the funder and the recipient.
  - A second token.
  - `from == to` for `close_pays_the_difference` and `close_refunds_the_rest_to_funder`. `close_leaves_the_channel_empty_or_unrefunded` covers it.

Property classes with no property, by design: division rounding (no division), fees and splits (none), price or ordering advantage (no price).

## Assumptions behind the verdicts

- **Token model for all rules.** `setup --token-model` replaces `soroban_sdk::token` with `src/certora/soroban_token_model.rs` under the `certora` feature. This applies to all 40 rules, not only to the token rules.
- **Standard SEP-41 token.** `transfer` makes `from` auth necessary and panics on a negative amount or a low balance. There is no fee, no hook and no call back into the channel.
  - `try_transfer` can return an error for any reason, and then it changes nothing.
- **No negative balance.** The model's `balance_of` assumes `balance >= 0` for each balance that it reads.
- **Stellar Asset Contract issuer.** For a SAC of a credit asset, the balance of the issuer is `i64::MAX`. A transfer from the issuer mints, and a transfer to the issuer burns.
  - Thus the balance-change rules hold only for holders that are not the issuer.
  - The channel is a contract address with an ordinary stored balance. A contract cannot be the issuer of a SAC.
- **Different addresses, per rule.** When two parties have the same address, a transfer between them changes no balance. The amount assertions then do not apply.
  - `from != channel`: `top_up_moves_amount_from_funder`, `constructor_moves_amount_from_funder`, `refund_sends_whole_balance_to_funder`.
  - `to != channel`: `settle_pays_the_difference`, `close_leaves_the_channel_empty_or_unrefunded`.
  - `from`, `to` and the channel all different: `close_pays_the_difference`, `close_refunds_the_rest_to_funder`, `close_can_refund_the_remainder`, `close_returns_when_the_refund_is_refused`.
  - The other rules, `close_start_preserves_withdrawn_and_balances` included, have no address assumption.
- **Induction hypothesis.** `withdrawn_non_negative_settle` and `withdrawn_non_negative_close` assume the invariant before the call.
- **Withdrawn amount not negative.** The two witness rules assume `withdrawn_before >= 0`, the `withdrawn_non_negative` invariant.
- **New instance.** The host runs `__constructor` one time, on a new instance.
  - `withdrawn_non_negative_constructor` assumes no `WithdrawnAmount` entry before the call.
  - `constructor_starts_with_nothing_withdrawn_and_no_close` assumes no `WithdrawnAmount` and no `CloseEffectiveAtLedger` entry before the call.
- **Committed calls only.** The `close_start` and `refund` rules assume `is_ok()` after the call. The host commits only `Ok` invocations.
- **Precondition.** `close_keeps_an_effective_close` assumes an effective close before the call.
- **Typed configuration reads.** The configuration rules read each stored value with its declared type (`specs/configuration.rs`).
  - A write of a value with another type stops the read, and the prover drops that path.
  - Thus these rules cover a missing value and a changed value of the same type, not a value of another type.
- No assertion rule of a component assumes the invariant. The specs have no other `cvlr_assume!`.
- **`loop_iter` 3.** `optimistic_loop` is off, so a bound that is too low gives a violated unwinding assertion, not a weaker pass.
  - With the token model, an experiment verified 18 rules of the earlier spec set at 2, and the `funding` rules also at 1. The other rules ran only at 3.

## Changes to the crate

`certora-cvlr setup`, `setup --token-model` and the rule work made these edits. None of them changes the contract unless the `certora` feature is on.

- `Cargo.toml`: pinned `cvlr` 0.6.2, `cvlr-soroban` and `cvlr-soroban-derive` 0.4.0, plus `[patch]` entries for the two `cvlr-soroban` crates (git rev `e69d7ac`).
- `contracts/channel/Cargo.toml`: the `certora` feature and one `certora_unit_*` feature per module.
- `contracts/channel/src/lib.rs`: `mod certora` and a `cfg`-gated `use` of `token`. With the `certora` feature, `token` resolves to `crate::certora::soroban_token_model`. Without it, `token` is `soroban_sdk::token` as before.
- `contracts/channel/src/certora/`: the rule modules, the nondeterminism helpers, the token model (`soroban_token_model.rs`) and the `Configuration` reader (`specs/configuration.rs`).
- `.gitignore`: `.certora`, `.certora_internal`, `certora_out`.

`Cargo.lock` has new crates for the `certora` feature: the `cvlr` crates, `getrandom` 0.4.4, `r-efi` and `uuid`. It also moves `libc` from 0.2.183 to 0.2.191. The versions of `soroban-sdk` and `ed25519-dalek` do not change. The contract's logic has no edits.

## Run times

The new run took 1192 s (20 min) of wall time. It used one container on a machine with 18 CPUs and 15.66 GiB of memory for Docker.

- `withdrawal` ran with `MAX_RULES` 6. At the same time, `invariant_rules`, `funding` and `closing` ran one after the other with `MAX_RULES` 3.
- `suite.sh` now calculates these values from the container: one rule for each 2 CPUs and each 1.5 GiB of memory. On this machine, the result is 6 and 3.
- `MAX_RULES` sets the number of rules that run at the same time in a module. Each module built its wasm into its own target directory.
- The wall time of a module includes its build. No other prover container ran on the machine during the run.
- The peak memory of the container was 12.26 GiB (`docker stats`, one sample each 20 s).
- In the run after the removal of the unused code, the peak was 12.94 GiB. An earlier run on the same code stopped after 5 minutes, because the Docker VM had no free memory.

| Module | Rules | Result | Wall time |
|---|---|---|---|
| `invariant_rules` | 3 | 3 of 3 verified | 276 s |
| `funding` | 10 | 10 of 10 verified | 265 s |
| `closing` | 10 | 10 of 10 verified | 125 s |
| `withdrawal` | 17 | 17 of 17 verified | 1192 s |
| All, `withdrawal` in parallel with the other three | 40 | 40 of 40 verified | 1192 s |

The slowest rules (prover time of each rule, with the other rules of the module at the same time):

| Rule | Time |
|---|---|
| `close_refunds_the_rest_to_funder` | 1115 s |
| `close_leaves_the_channel_empty_or_unrefunded` | 894 s |
| `close_pays_the_difference` | 808 s |
| `close_keeps_configuration` | 626 s |
| `settle_pays_the_difference` | 435 s |
| `close_can_refund_the_remainder` | 400 s |

- Each of the other 34 rules took 300 s or less.

### Earlier run and the cause of the change

The run before the option change took 10003 s of wall time in five batches. Its slowest rule, `close_refunds_the_rest_to_funder`, took 5566 s. The measurements show two causes:

- **Too many rules and solvers at the same time:** Up to 12 rules ran together, and each rule started about 8 solver processes on 18 CPUs.
  - `settle_pays_the_difference` took 259 s alone, and about 1432 s in the earlier run.
- **Split overhead:** The prover split a hard query into sub-queries, but a sub-query was not easier than its parent. Each split also added the time to make its query.
  - `close_pays_the_difference` took 2280 s alone with the default options, and 390 s with `-depth 0`.

### Prover options

`run_local.py` gives the prover these options:

- `-depth 0`: the prover sends one query for each rule and does not split it.
- `-solver [bitwuzla:def,z3:def,z3:arith2]`: three solver configurations race on each query. In the measured runs with `-depth 0`, these configurations solved the queries of these rules first.
- `-maxConcurrentRules`, from the `MAX_RULES` variable: the number of rules that run at the same time.

What the options do not change:

- They add no assumption and remove no assumption. They change only how the prover looks for a proof.
- `rule_sanity` stays `advanced`, `optimistic_loop` stays off, `loop_iter` stays 3 and `precise_bitwise_ops` stays on.

Risk: with `-depth 0`, the prover has no split to use on a hard query. A harder query can reach the `smt_timeout` of 6000 s. The result is then a timeout, not `VERIFIED`.

### Bitwuzla

With bitwuzla 0.11.1 in the image, four transfer proofs ran 1.7 to 5.8 times faster. These times come from runs before the option change, with the default split depth and the default solver race. They are older than the rule changes in this report.

| Rule | Without bitwuzla | With bitwuzla | Ratio |
|---|---|---|---|
| `settle_pays_the_difference` | 1513 s | 262 s | 5.8x |
| `close_pays_the_difference` | 4942 s | 2934 s | 1.7x |
| `close_leaves_the_channel_empty_or_unrefunded` | 7360 s | 2265 s | 3.2x |
| `close_refunds_the_rest_to_funder` | 18208 s | 4429 s | 4.1x |

- The ratio is not only solver speed. In the image without bitwuzla, the prover tried to start `bitwuzla`, `cvc4` and `yices-smt2`, and each start did not succeed.

## How to re-run

- **Local** (no key, only Docker is necessary): `sh certora/local/prove.sh [<module> ...]`. Results go to `certora_out/<module>/emv-*/Reports`, and the prover log goes to `certora_out/<module>/prover.log`.
  - With no module, it runs `certora/local/suite.sh` in one container. This script runs all modules with the layout of "Run times".
  - `suite.sh` writes the output of each module to `certora_out/<module>/run.log` and prints it when the module ends. Its exit code is 1 if a module does not pass.
  - With modules, it runs them one after the other, one container for each module.
  - Set `LOOP_ITER` to change the loop bound (default 3). Set `MAX_RULES` to change the number of rules that run at the same time. With no module, it is the total for the suite.
  - The suite needs about 1.5 GiB of Docker memory for each rule that runs at the same time. With less memory, `suite.sh` runs fewer rules, and the run takes more time.
  - The first call builds the image from `certora/local/Dockerfile`: CertoraProver `b65ac9c`, JDK 19, z3 5.5.0, cvc5 1.4.2, bitwuzla 0.11.1, Rust 1.95.0 with `wasm32v1-none`, and `rustfilt`.
  - After a change to the Dockerfile, rebuild the image with `docker build -t one-way-channel-certora:local certora/local`.
- **Some rules of a module:** call `run_local.py` in the image:

  ```sh
  docker run --rm -v "$PWD:/work" \
    -v one-way-channel-certora-target:/work/target \
    -v one-way-channel-certora-registry:/opt/cargo/registry \
    -v one-way-channel-certora-git:/opt/cargo/git \
    -e LOOP_ITER -e MAX_RULES \
    one-way-channel-certora:local python /work/certora/local/run_local.py /work <module> <rule> ...
  ```

- **Counterexamples and witnesses:** `python3 certora/local/cex.py <module> [<rule>] [--all] [--lines N] [--reports <dir>]`. It runs on the host or in the image.
  - Without `--reports`, it reads the latest report directory of the module. `cex.py --reports <dir>` reads a given run.
  - It labels each trace: counterexample, sanity failure, sanity witness or satisfy witness. Only a counterexample or a sanity failure shows a rule that did not pass.
  - When the run has a counterexample, it skips the sanity witnesses. `--all` shows them, and all trace lines in full.
  - It keeps the last 60 lines of each trace and prints the number of lines that it dropped. `--lines 0` removes the limit.

Modules: `invariant_rules`, `funding`, `withdrawal`, `closing`.

What the runner (`run_local.py`) checks:

- It stops with exit code 2 if a rule name is not in the build.
- It gives the prover the options of "Prover options". `MAX_RULES` sets `-maxConcurrentRules`.
- It reads only the report directory of its own run: `output.json` and the last `treeView/treeViewStatus_<N>.json`.
- An assertion rule passes only if all its nodes are `VERIFIED` and each `Assertions` node has a `rule_not_vacuous_tac` sanity node below it.
- A satisfy rule passes with a `VERIFIED` "Property satisfied" node.
- It prints one verdict line per rule, then `N of M rules verified`. The exit code is 0 only if all rules pass and the prover exits with 0.
- A line for a rule that did not pass starts with `NOT VERIFIED`, `NO SANITY RESULT`, `MISSING` or `UNRECOGNIZED RESULT SHAPE`.
