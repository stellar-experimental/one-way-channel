# Commentary: closing

- Each rule calls one contract entry point directly (`crate::Contract::<fn>`), with an `e: Env` over arbitrary instance storage. The rule name is the property title.
- Settings: `loop_iter` 3, `optimistic_loop` off, `rule_sanity` advanced. With `optimistic_loop` off, a bound that is too low causes a violated unwinding assertion, not a weaker pass.
- For each rule, the `certora` feature replaces the token client with the token model (`soroban_token_model.rs`). `transfer`, `try_transfer` and `balance` move and read balances in the storage of the channel. The rules read these balances with `balance_of`. Each verdict assumes a standard SEP-41 token (accurate transfers, no fee, no hook, no call back into the channel). `try_transfer` can also refuse a transfer for no given reason, and then it changes nothing.
- `ed25519_verify` is a host call that the prover does not model. The call completes and examines nothing. Thus, no rule can see the signature check.
- `close_start` and `refund` return `Result`. Each rule assumes `is_ok()` after the call, so it checks the invocations the host commits.
