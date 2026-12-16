# Commentary: invariant_rules

- Each rule calls one contract entry point directly (`crate::Contract::<fn>`), with an `e: Env` over arbitrary instance storage. The rule name is the property title.
- Settings: `loop_iter` 3, `optimistic_loop` off, `rule_sanity` advanced, no token model. The bound of 3 covers the loop in `token::Client::transfer` that builds its 3-argument vector. With 2, every rule that reaches a transfer fails on the unwinding check.
- Token calls are not followed: `transfer`, `try_transfer` and `balance` return arbitrary values and change nothing. No rule asserts token balances or transfer arguments.
- `ed25519_verify` is a host call. The rules do not check signature validity (cryptography is out of scope on this backend).
- Base case assumption: no `WithdrawnAmount` entry before `__constructor`. The host runs the constructor once, on a new instance.
- `withdrawn_non_negative` is guarded by `initialized` (`DataKey::From` present). The component rules do not assume it: none of their properties needed it.
