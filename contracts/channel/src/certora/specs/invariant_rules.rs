//! The base cases and steps that prove `invariants`.

use crate::certora::soroban_nondet::*;
use crate::certora::specs::invariants::*;
use crate::{Contract, DataKey};
use cvlr::prelude::*;
use cvlr_soroban_derive::rule;
use soroban_sdk::Env;

/// Base case: `__constructor` runs once, at deploy, on an empty instance, so no
/// `WithdrawnAmount` entry exists before it.
#[rule]
pub fn withdrawn_non_negative_constructor(e: Env) {
    cvlr_assume!(!e.storage().instance().has(&DataKey::WithdrawnAmount));
    let amount = nondet_i128();
    let refund_waiting_period = nondet_u32();
    clog!(amount, refund_waiting_period);
    Contract::__constructor(&e, nondet_address(), nondet_address(), nondet_bytesn_32(), nondet_address(), amount, refund_waiting_period);
    let withdrawn = Contract::withdrawn(&e);
    clog!(withdrawn);
    cvlr_assert!(withdrawn_non_negative(&e));
}

macro_rules! preserves_withdrawn_non_negative {
    ($rule:ident, |$e:ident| $op:block) => {
        #[rule]
        pub fn $rule($e: Env) {
            cvlr_assume!(withdrawn_non_negative(&$e));
            $op;
            cvlr_assert!(withdrawn_non_negative(&$e));
        }
    };
}

preserves_withdrawn_non_negative!(withdrawn_non_negative_settle, |e| {
    let amount = nondet_i128();
    let before = Contract::withdrawn(&e);
    clog!(amount, before);
    Contract::settle(&e, amount, nondet_bytesn_64());
});

preserves_withdrawn_non_negative!(withdrawn_non_negative_close, |e| {
    let amount = nondet_i128();
    let before = Contract::withdrawn(&e);
    clog!(amount, before);
    Contract::close(&e, amount, nondet_bytesn_64());
});
