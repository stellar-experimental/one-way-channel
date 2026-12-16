//! Certora verification harness.
//!
//! Compiled only under the `certora` feature, which `lib.rs` gates this module on.

pub mod specs;
pub mod soroban_nondet;
pub mod soroban_token_model;
