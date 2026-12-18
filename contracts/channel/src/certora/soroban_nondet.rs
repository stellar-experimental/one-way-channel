//! Arbitrary values of the Soroban SDK's types.
//!
//! A rule calls these functions directly. They are functions rather than `Nondet` implementations
//! because neither the trait nor the SDK types are local to this crate.
//!
//! Every scalar comes from `nondet::<T>()`. Not `cvlr_nondet_small_i128` / `_u128`: the prover does
//! not model those, so what they return is neither arbitrary nor fresh, and a Soroban amount is an
//! `i128`.

// Each rule module uses only some of these functions.
#![allow(dead_code)]

use cvlr::nondet::nondet;
use soroban_sdk::{Address, BytesN, Env, TryFromVal, Val};

pub fn nondet_address() -> Address {
    let v: u64 = nondet();
    // 77 is the address object's tag.
    let val = Val::from_payload((v << 8) | 77);
    Address::try_from_val(&Env::default(), &val).unwrap()
}

#[link(wasm_import_module = "env")]
#[allow(improper_ctypes)]
extern "C" {
    fn CVT_nondet_bytes_n_32() -> BytesN<32>;
    fn CVT_nondet_bytes_n_64() -> BytesN<64>;
}

pub fn nondet_bytesn_32() -> BytesN<32> {
    unsafe { CVT_nondet_bytes_n_32() }
}

pub fn nondet_bytesn_64() -> BytesN<64> {
    unsafe { CVT_nondet_bytes_n_64() }
}

pub fn nondet_u32() -> u32 {
    nondet()
}

pub fn nondet_i128() -> i128 {
    nondet()
}
