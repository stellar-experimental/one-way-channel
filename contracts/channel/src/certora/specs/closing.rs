//! The rules for the `closing` component.
//!
//! `close_start` and `refund` return `Result`. Called directly, an `Err` is a returned value, not
//! a failed invocation, so each rule assumes `is_ok()` after the call: it then checks exactly the
//! invocations the host would commit.

use crate::certora::soroban_token_model::balance_of;
use crate::certora::specs::configuration::Configuration;
use crate::Contract;
use cvlr::prelude::*;
use cvlr_soroban::is_auth;
use cvlr_soroban_derive::rule;
use soroban_sdk::Env;

/// close_start succeeds only when the stored funder authorized the call.
#[rule]
pub fn close_start_requires_funder_auth(e: Env) {
    let authorized = is_auth(Contract::from(&e));
    clog!(authorized);
    let ok = Contract::close_start(&e).is_ok();
    cvlr_assume!(ok);
    cvlr_assert!(authorized);
}

/// refund succeeds only when the stored funder authorized the call.
#[rule]
pub fn refund_requires_funder_auth(e: Env) {
    let authorized = is_auth(Contract::from(&e));
    clog!(authorized);
    let ok = Contract::refund(&e).is_ok();
    cvlr_assume!(ok);
    cvlr_assert!(authorized);
}

/// refund succeeds only once a close-effective ledger is recorded and reached.
#[rule]
pub fn refund_only_after_close_is_effective(e: Env) {
    let sequence = e.ledger().sequence();
    let close_before = Contract::close_effective_at_ledger(&e);
    clog!(sequence, close_before);
    let ok = Contract::refund(&e).is_ok();
    cvlr_assume!(ok);
    cvlr_assert!(close_before.is_some_and(|l| sequence >= l));
}

/// After close_start, the close-effective ledger is sequence + refund_waiting_period (saturating).
#[rule]
pub fn close_start_gives_full_waiting_period(e: Env) {
    let sequence = e.ledger().sequence();
    let refund_waiting_period = Contract::refund_waiting_period(&e);
    clog!(sequence, refund_waiting_period);
    let ok = Contract::close_start(&e).is_ok();
    cvlr_assume!(ok);
    let close_after = Contract::close_effective_at_ledger(&e);
    clog!(close_after);
    cvlr_assert!(close_after == Some(sequence.saturating_add(refund_waiting_period)));
}

/// close_start succeeds only while no close is effective yet.
#[rule]
pub fn close_start_cannot_reopen_effective_close(e: Env) {
    let sequence = e.ledger().sequence();
    let close_before = Contract::close_effective_at_ledger(&e);
    clog!(sequence, close_before);
    let ok = Contract::close_start(&e).is_ok();
    cvlr_assume!(ok);
    cvlr_assert!(close_before.is_none_or(|l| sequence < l));
}

/// refund leaves the withdrawn amount and the close-effective ledger unchanged.
#[rule]
pub fn refund_preserves_withdrawal_record(e: Env) {
    let withdrawn_before = Contract::withdrawn(&e);
    let close_before = Contract::close_effective_at_ledger(&e);
    clog!(withdrawn_before, close_before);
    let ok = Contract::refund(&e).is_ok();
    cvlr_assume!(ok);
    let withdrawn_after = Contract::withdrawn(&e);
    let close_after = Contract::close_effective_at_ledger(&e);
    clog!(withdrawn_after, close_after);
    cvlr_assert!(withdrawn_after == withdrawn_before);
    cvlr_assert!(close_after == close_before);
}

/// A successful refund moves the channel's whole balance of its token to the funder.
/// Assumes a standard SEP-41 token (the token model) and a funder that is not the channel itself.
#[rule]
pub fn refund_sends_whole_balance_to_funder(e: Env) {
    let token = Contract::token(&e);
    let from = Contract::from(&e);
    let channel = e.current_contract_address();
    cvlr_assume!(from != channel);
    let from_before = balance_of(&e, &token, &from);
    let channel_before = balance_of(&e, &token, &channel);
    clog!(from_before, channel_before);
    let ok = Contract::refund(&e).is_ok();
    cvlr_assume!(ok);
    let from_after = balance_of(&e, &token, &from);
    let channel_after = balance_of(&e, &token, &channel);
    clog!(from_after, channel_after);
    cvlr_assert!(channel_after == 0);
    cvlr_assert!(from_after == from_before + channel_before);
}

/// close_start does not change the withdrawn amount and does not move the channel's token. The
/// balances of the channel, the funder and the recipient stay the same. The rule reads the token,
/// funder and recipient from storage before the call, thus it applies to a configured channel.
#[rule]
pub fn close_start_preserves_withdrawn_and_balances(e: Env) {
    let token = Contract::token(&e);
    let from = Contract::from(&e);
    let to = Contract::to(&e);
    let channel = e.current_contract_address();
    let withdrawn_before = Contract::withdrawn(&e);
    let channel_before = balance_of(&e, &token, &channel);
    let from_before = balance_of(&e, &token, &from);
    let to_before = balance_of(&e, &token, &to);
    clog!(withdrawn_before, channel_before, from_before, to_before);
    let ok = Contract::close_start(&e).is_ok();
    cvlr_assume!(ok);
    let withdrawn_after = Contract::withdrawn(&e);
    let channel_after = balance_of(&e, &token, &channel);
    let from_after = balance_of(&e, &token, &from);
    let to_after = balance_of(&e, &token, &to);
    clog!(withdrawn_after, channel_after, from_after, to_after);
    cvlr_assert!(withdrawn_after == withdrawn_before);
    cvlr_assert!(channel_after == channel_before);
    cvlr_assert!(from_after == from_before);
    cvlr_assert!(to_after == to_before);
}

/// close_start does not change the token, funder, recipient, commitment key or refund waiting period that
/// the channel keeps in storage.
#[rule]
pub fn close_start_keeps_configuration(e: Env) {
    let before = Configuration::read(&e);
    clog!(before.refund_waiting_period);
    let ok = Contract::close_start(&e).is_ok();
    cvlr_assume!(ok);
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

/// refund does not change the token, funder, recipient, commitment key or refund waiting period that
/// the channel keeps in storage.
#[rule]
pub fn refund_keeps_configuration(e: Env) {
    let before = Configuration::read(&e);
    clog!(before.refund_waiting_period);
    let ok = Contract::refund(&e).is_ok();
    cvlr_assume!(ok);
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
