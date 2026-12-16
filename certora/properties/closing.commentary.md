# Commentary: closing

- Each rule calls one contract entry point directly (`crate::Contract::<fn>`), with an `e: Env` over arbitrary instance storage. The rule name is the property title.
- Settings: `loop_iter` 3, `optimistic_loop` off, `rule_sanity` advanced, no token model. The bound of 3 covers the loop in `token::Client::transfer` that builds its 3-argument vector. With 2, every rule that reaches a transfer fails on the unwinding check.
- Token calls are not followed: `transfer`, `try_transfer` and `balance` return arbitrary values and change nothing. No rule asserts token balances or transfer arguments.
- `ed25519_verify` is a host call. The rules do not check signature validity (cryptography is out of scope on this backend).
- `close_start` and `refund` return `Result`. Each rule assumes `is_ok()` after the call, so it checks the invocations the host commits.
