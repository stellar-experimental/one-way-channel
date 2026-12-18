//! The rules for the `funding` component.

use crate::certora::soroban_nondet::*;
use crate::certora::soroban_token_model::balance_of;
use crate::certora::specs::configuration::Configuration;
use crate::{Contract, DataKey};
use cvlr::prelude::*;
use cvlr_soroban::is_auth;
use cvlr_soroban_derive::rule;
use soroban_sdk::{BytesN, Env};

/// top_up succeeds only when the stored funder authorized the call.
#[rule]
pub fn top_up_requires_funder_auth(e: Env, amount: i128) {
    let authorized = is_auth(Contract::from(&e));
    clog!(amount, authorized);
    Contract::top_up(&e, amount);
    cvlr_assert!(authorized);
}

/// top_up succeeds only with a non-negative amount.
#[rule]
pub fn top_up_rejects_negative_amount(e: Env, amount: i128) {
    clog!(amount);
    Contract::top_up(&e, amount);
    cvlr_assert!(amount >= 0);
}

/// top_up leaves the withdrawn amount and the close-effective ledger unchanged.
#[rule]
pub fn top_up_preserves_channel_state(e: Env, amount: i128) {
    let withdrawn_before = Contract::withdrawn(&e);
    let close_before = Contract::close_effective_at_ledger(&e);
    clog!(amount, withdrawn_before, close_before);
    Contract::top_up(&e, amount);
    let withdrawn_after = Contract::withdrawn(&e);
    let close_after = Contract::close_effective_at_ledger(&e);
    clog!(withdrawn_after, close_after);
    cvlr_assert!(withdrawn_after == withdrawn_before);
    cvlr_assert!(close_after == close_before);
}

/// __constructor succeeds only when the `from` argument authorized the call, for every amount.
#[rule]
pub fn constructor_requires_funder_auth(e: Env, amount: i128, refund_waiting_period: u32) {
    let from = nondet_address();
    let authorized = is_auth(from.clone());
    clog!(amount, refund_waiting_period, authorized);
    Contract::__constructor(&e, nondet_address(), from, nondet_bytesn_32(), nondet_address(), amount, refund_waiting_period);
    cvlr_assert!(authorized);
}

/// After __constructor, the getters and the commitment key return the constructor's arguments.
#[rule]
pub fn constructor_stores_configuration(e: Env, amount: i128, refund_waiting_period: u32) {
    let token = nondet_address();
    let from = nondet_address();
    let commitment_key = nondet_bytesn_32();
    let to = nondet_address();
    clog!(amount, refund_waiting_period);
    Contract::__constructor(&e, token.clone(), from.clone(), commitment_key.clone(), to.clone(), amount, refund_waiting_period);
    let stored_key: BytesN<32> = e.storage().instance().get(&DataKey::CommitmentKey).unwrap();
    let token_ok = Contract::token(&e) == token;
    let from_ok = Contract::from(&e) == from;
    let to_ok = Contract::to(&e) == to;
    let key_ok = stored_key == commitment_key;
    let stored_period = Contract::refund_waiting_period(&e);
    clog!(token_ok, from_ok, to_ok, key_ok, stored_period);
    cvlr_assert!(token_ok);
    cvlr_assert!(from_ok);
    cvlr_assert!(to_ok);
    cvlr_assert!(key_ok);
    cvlr_assert!(stored_period == refund_waiting_period);
}

/// __constructor succeeds only with a non-negative initial deposit.
#[rule]
pub fn constructor_rejects_negative_amount(e: Env, amount: i128, refund_waiting_period: u32) {
    clog!(amount, refund_waiting_period);
    Contract::__constructor(&e, nondet_address(), nondet_address(), nondet_bytesn_32(), nondet_address(), amount, refund_waiting_period);
    cvlr_assert!(amount >= 0);
}

/// top_up moves exactly `amount` of the channel's token from the funder to the channel.
/// Assumes a standard SEP-41 token (the token model) and a funder that is not the channel itself.
#[rule]
pub fn top_up_moves_amount_from_funder(e: Env, amount: i128) {
    let token = Contract::token(&e);
    let from = Contract::from(&e);
    let channel = e.current_contract_address();
    cvlr_assume!(from != channel);
    let from_before = balance_of(&e, &token, &from);
    let channel_before = balance_of(&e, &token, &channel);
    clog!(amount, from_before, channel_before);
    Contract::top_up(&e, amount);
    let from_after = balance_of(&e, &token, &from);
    let channel_after = balance_of(&e, &token, &channel);
    clog!(from_after, channel_after);
    cvlr_assert!(from_after == from_before - amount);
    cvlr_assert!(channel_after == channel_before + amount);
}

/// __constructor moves exactly `amount` of `token` from `from` to the channel.
/// Assumes a standard SEP-41 token (the token model) and a funder that is not the channel itself.
#[rule]
pub fn constructor_moves_amount_from_funder(e: Env, amount: i128, refund_waiting_period: u32) {
    let token = nondet_address();
    let from = nondet_address();
    let channel = e.current_contract_address();
    cvlr_assume!(from != channel);
    let from_before = balance_of(&e, &token, &from);
    let channel_before = balance_of(&e, &token, &channel);
    clog!(amount, refund_waiting_period, from_before, channel_before);
    Contract::__constructor(&e, token.clone(), from.clone(), nondet_bytesn_32(), nondet_address(), amount, refund_waiting_period);
    let from_after = balance_of(&e, &token, &from);
    let channel_after = balance_of(&e, &token, &channel);
    clog!(from_after, channel_after);
    cvlr_assert!(from_after == from_before - amount);
    cvlr_assert!(channel_after == channel_before + amount);
}

/// top_up does not change the token, funder, recipient, commitment key or refund waiting period that
/// the channel keeps in storage.
#[rule]
pub fn top_up_keeps_configuration(e: Env, amount: i128) {
    let before = Configuration::read(&e);
    clog!(amount, before.refund_waiting_period);
    Contract::top_up(&e, amount);
    let after = Configuration::read(&e);
    let token_kept = after.token == before.token;
    let from_kept = after.from == before.from;
    let to_kept = after.to == before.to;
    let key_kept = after.commitment_key == before.commitment_key;
    clog!(token_kept, from_kept, to_kept, key_kept, after.refund_waiting_period);
    cvlr_assert!(token_kept);
    cvlr_assert!(from_kept);
    cvlr_assert!(to_kept);
    cvlr_assert!(key_kept);
    cvlr_assert!(after.refund_waiting_period == before.refund_waiting_period);
}

/// After __constructor on a new instance, the withdrawn amount is 0 and the channel has no record
/// of a close. `__constructor` runs one time, at deploy, on an empty instance. Thus, the two
/// entries do not exist before the call.
#[rule]
pub fn constructor_starts_with_nothing_withdrawn_and_no_close(e: Env, amount: i128, refund_waiting_period: u32) {
    cvlr_assume!(!e.storage().instance().has(&DataKey::WithdrawnAmount));
    cvlr_assume!(!e.storage().instance().has(&DataKey::CloseEffectiveAtLedger));
    clog!(amount, refund_waiting_period);
    Contract::__constructor(&e, nondet_address(), nondet_address(), nondet_bytesn_32(), nondet_address(), amount, refund_waiting_period);
    let withdrawn = Contract::withdrawn(&e);
    let close_after = Contract::close_effective_at_ledger(&e);
    clog!(withdrawn, close_after);
    cvlr_assert!(withdrawn == 0);
    cvlr_assert!(close_after.is_none());
}
