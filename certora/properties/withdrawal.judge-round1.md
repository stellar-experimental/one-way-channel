This round judged the earlier rule set, before the token model.

# Judge round 1: withdrawal

Mode: sequential (self-review from the files, fresh pass). Verdict: **ACCEPT after one change to the property text**.

1. Code under test: `Contract::settle` and `Contract::close`. No issue.
2. Over-assumption: `close_keeps_an_effective_close` assumes the close is already effective. That is the property's own precondition. No issue.
3. Authorization: asserted with `is_auth(Contract::to(&e))`. Removing `to.require_auth()` from `settle` made `settle_requires_recipient_auth` fail (mutation check). No issue.
4. Assert-false spelling: not used. No issue.
5. Assertion vs property: **finding, fixed.** The first text of `settle_records_cumulative_withdrawal` and `close_records_cumulative_withdrawal` said "an old commitment cannot pay out twice". The rules check the recorded `withdrawn` amount, not the token transfer. The property text now states what the rules check, and the report lists the transfer amount as a gap that needs the token model. Recording `payout` instead of `amount` made `settle_records_cumulative_withdrawal` fail (mutation check).
6. Coverage: all nine properties have a rule. The commitment signature check (`ed25519_verify` against the stored key) has no property: `reference/properties.md` excludes cryptography. This is recorded in the report.
7. Loops: `loop_iter` 3, no `optimistic_loop`. No issue.
8. Satisfy rules: none. No issue.
9. `clog!`: amount, before and after values, sequence and the close ledger are logged. No issue.
10. Expected failures: none. No issue.
11. Granularity: one assertion per rule. No issue.

Prover: all nine rules VERIFIED, sanity VERIFIED.
