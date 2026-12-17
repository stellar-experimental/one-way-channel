This round judged the earlier rule set, before the token model.

# Judge round 1: invariant_rules

Mode: sequential (self-review from the files, fresh pass). Verdict: **ACCEPT**.

1. Code under test: `Contract::__constructor`, `Contract::settle`, `Contract::close`. No harness reimplementation. No issue.
2. Over-assumption: the base case assumes no `WithdrawnAmount` entry before `__constructor`. The host runs the constructor once, on a new instance, so this holds. The steps assume only the invariant. No issue.
3. Authorization: not an access-control batch. No issue.
4. Assert-false spelling: not used. No issue.
5. Assertion vs property: asserts `withdrawn_non_negative` after each writer. Matches. No issue.
6. Coverage: every writer of `WithdrawnAmount` (settle, close) has a step, plus the constructor base case. No issue.
7. Loops: `loop_iter` 3 is the SDK's 3-argument loop in `token::Client::transfer`. `optimistic_loop` is off. No issue.
8. Satisfy rules: none. No issue.
9. `clog!`: amount, withdrawn before and after are logged. No issue.
10. Expected failures: none. No issue.
11. Granularity: one assertion per rule. No issue.

Prover: all three rules VERIFIED, sanity VERIFIED.
