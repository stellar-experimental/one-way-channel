//! The rules for the `withdrawal` component.

use crate::certora::soroban_nondet::*;
use crate::certora::soroban_token_model::balance_of;
use crate::certora::specs::configuration::Configuration;
use crate::Contract;
use cvlr::prelude::*;
use cvlr_soroban::is_auth;
use cvlr_soroban_derive::rule;
use soroban_sdk::Env;

/// settle succeeds only when the stored recipient authorized the call.
#[rule]
pub fn settle_requires_recipient_auth(e: Env, amount: i128) {
    let authorized = is_auth(Contract::to(&e));
    clog!(amount, authorized);
    Contract::settle(&e, amount, nondet_bytesn_64());
    cvlr_assert!(authorized);
}

/// close succeeds only when the stored recipient authorized the call.
#[rule]
pub fn close_requires_recipient_auth(e: Env, amount: i128) {
    let authorized = is_auth(Contract::to(&e));
    clog!(amount, authorized);
    Contract::close(&e, amount, nondet_bytesn_64());
    cvlr_assert!(authorized);
}

/// settle succeeds only with a non-negative commitment amount.
#[rule]
pub fn settle_rejects_negative_amount(e: Env, amount: i128) {
    clog!(amount);
    Contract::settle(&e, amount, nondet_bytesn_64());
    cvlr_assert!(amount >= 0);
}

/// close succeeds only with a non-negative commitment amount.
#[rule]
pub fn close_rejects_negative_amount(e: Env, amount: i128) {
    clog!(amount);
    Contract::close(&e, amount, nondet_bytesn_64());
    cvlr_assert!(amount >= 0);
}

/// After settle with amount A, withdrawn is max(withdrawn before, A).
#[rule]
pub fn settle_records_cumulative_withdrawal(e: Env, amount: i128) {
    let before = Contract::withdrawn(&e);
    clog!(amount, before);
    Contract::settle(&e, amount, nondet_bytesn_64());
    let after = Contract::withdrawn(&e);
    clog!(after);
    cvlr_assert!(after == if amount > before { amount } else { before });
}

/// After close with amount A, withdrawn is max(withdrawn before, A).
#[rule]
pub fn close_records_cumulative_withdrawal(e: Env, amount: i128) {
    let before = Contract::withdrawn(&e);
    clog!(amount, before);
    Contract::close(&e, amount, nondet_bytesn_64());
    let after = Contract::withdrawn(&e);
    clog!(after);
    cvlr_assert!(after == if amount > before { amount } else { before });
}

/// settle leaves the close-effective ledger unchanged.
#[rule]
pub fn settle_preserves_close_state(e: Env, amount: i128) {
    let close_before = Contract::close_effective_at_ledger(&e);
    clog!(amount, close_before);
    Contract::settle(&e, amount, nondet_bytesn_64());
    let close_after = Contract::close_effective_at_ledger(&e);
    clog!(close_after);
    cvlr_assert!(close_after == close_before);
}

/// After close, the close-effective ledger has a value, and this value is not more than the current
/// sequence. If no close was effective before the call, the value is equal to the current sequence.
#[rule]
pub fn close_makes_close_effective_now(e: Env, amount: i128) {
    let sequence = e.ledger().sequence();
    let close_before = Contract::close_effective_at_ledger(&e);
    let already_effective = close_before.is_some_and(|l| l <= sequence);
    clog!(amount, sequence, close_before, already_effective);
    Contract::close(&e, amount, nondet_bytesn_64());
    let close_after = Contract::close_effective_at_ledger(&e);
    clog!(close_after);
    cvlr_assert!(close_after.is_some_and(|l| l <= sequence));
    cvlr_assert!(already_effective || close_after == Some(sequence));
}

/// close leaves an already-effective close ledger unchanged.
#[rule]
pub fn close_keeps_an_effective_close(e: Env, amount: i128) {
    let sequence = e.ledger().sequence();
    let close_before = Contract::close_effective_at_ledger(&e);
    clog!(amount, sequence, close_before);
    cvlr_assume!(close_before.is_some_and(|l| l <= sequence));
    Contract::close(&e, amount, nondet_bytesn_64());
    let close_after = Contract::close_effective_at_ledger(&e);
    clog!(close_after);
    cvlr_assert!(close_after == close_before);
}

/// settle moves exactly max(0, amount - withdrawn before) of the channel's token from the channel
/// to the recipient. Assumes a standard SEP-41 token (the token model) and a recipient that is not
/// the channel itself.
#[rule]
pub fn settle_pays_the_difference(e: Env, amount: i128) {
    let token = Contract::token(&e);
    let to = Contract::to(&e);
    let channel = e.current_contract_address();
    cvlr_assume!(to != channel);
    let withdrawn_before = Contract::withdrawn(&e);
    let to_before = balance_of(&e, &token, &to);
    let channel_before = balance_of(&e, &token, &channel);
    clog!(amount, withdrawn_before, to_before, channel_before);
    Contract::settle(&e, amount, nondet_bytesn_64());
    let payout = if amount > withdrawn_before { amount - withdrawn_before } else { 0 };
    let to_after = balance_of(&e, &token, &to);
    let channel_after = balance_of(&e, &token, &channel);
    clog!(payout, to_after, channel_after);
    cvlr_assert!(to_after == to_before + payout);
    cvlr_assert!(channel_after == channel_before - payout);
}

/// close moves exactly max(0, amount - withdrawn before) of the channel's token to the recipient.
/// Assumes a standard SEP-41 token (the token model) and that the funder, the recipient and the
/// channel are three different addresses.
#[rule]
pub fn close_pays_the_difference(e: Env, amount: i128) {
    let token = Contract::token(&e);
    let from = Contract::from(&e);
    let to = Contract::to(&e);
    let channel = e.current_contract_address();
    cvlr_assume!(from != to && from != channel && to != channel);
    let withdrawn_before = Contract::withdrawn(&e);
    let to_before = balance_of(&e, &token, &to);
    clog!(amount, withdrawn_before, to_before);
    Contract::close(&e, amount, nondet_bytesn_64());
    let payout = if amount > withdrawn_before { amount - withdrawn_before } else { 0 };
    let to_after = balance_of(&e, &token, &to);
    clog!(payout, to_after);
    cvlr_assert!(to_after == to_before + payout);
}

/// After close, the channel holds nothing (the refund moved the remaining balance out) or the balance
/// that stayed after the payout (the token refused the refund, or the funder is the channel). The
/// rule assumes a standard SEP-41 token (the token model). It also assumes that the recipient is not
/// the channel.
#[rule]
pub fn close_leaves_the_channel_empty_or_unrefunded(e: Env, amount: i128) {
    let token = Contract::token(&e);
    let to = Contract::to(&e);
    let channel = e.current_contract_address();
    cvlr_assume!(to != channel);
    let withdrawn_before = Contract::withdrawn(&e);
    let channel_before = balance_of(&e, &token, &channel);
    clog!(amount, withdrawn_before, channel_before);
    Contract::close(&e, amount, nondet_bytesn_64());
    let payout = if amount > withdrawn_before { amount - withdrawn_before } else { 0 };
    let channel_after = balance_of(&e, &token, &channel);
    clog!(payout, channel_after);
    cvlr_assert!(channel_after == 0 || channel_after == channel_before - payout);
}

/// close gives the funder exactly what left the channel beyond the payout: the whole remainder when
/// the refund goes through, nothing when the token refuses it. Assumes a standard SEP-41 token (the
/// token model) and three different addresses for funder, recipient and channel.
#[rule]
pub fn close_refunds_the_rest_to_funder(e: Env, amount: i128) {
    let token = Contract::token(&e);
    let from = Contract::from(&e);
    let to = Contract::to(&e);
    let channel = e.current_contract_address();
    cvlr_assume!(from != to && from != channel && to != channel);
    let withdrawn_before = Contract::withdrawn(&e);
    let from_before = balance_of(&e, &token, &from);
    let channel_before = balance_of(&e, &token, &channel);
    clog!(amount, withdrawn_before, from_before, channel_before);
    Contract::close(&e, amount, nondet_bytesn_64());
    let payout = if amount > withdrawn_before { amount - withdrawn_before } else { 0 };
    let from_after = balance_of(&e, &token, &from);
    let channel_after = balance_of(&e, &token, &channel);
    clog!(payout, from_after, channel_after);
    cvlr_assert!(from_after - from_before == channel_before - payout - channel_after);
}

/// settle does not change the token, funder, recipient, commitment key or refund waiting period that
/// the channel keeps in storage.
#[rule]
pub fn settle_keeps_configuration(e: Env, amount: i128) {
    let before = Configuration::read(&e);
    clog!(amount, before.refund_waiting_period);
    Contract::settle(&e, amount, nondet_bytesn_64());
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

/// close does not change the token, funder, recipient, commitment key or refund waiting period that
/// the channel keeps in storage.
#[rule]
pub fn close_keeps_configuration(e: Env, amount: i128) {
    let before = Configuration::read(&e);
    clog!(amount, before.refund_waiting_period);
    Contract::close(&e, amount, nondet_bytesn_64());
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

/// Witness: close can refund. The prover must find an execution of close that completes. In this
/// execution, the channel held more than the payout before the call and holds nothing after it.
/// Thus, the automatic refund moved the remainder out. The rule assumes a standard SEP-41 token (the
/// token model), three different addresses for funder, recipient and channel, and a withdrawn
/// amount that is not negative (the invariant).
#[rule]
pub fn close_can_refund_the_remainder(e: Env, amount: i128) {
    let token = Contract::token(&e);
    let from = Contract::from(&e);
    let to = Contract::to(&e);
    let channel = e.current_contract_address();
    cvlr_assume!(from != to && from != channel && to != channel);
    let withdrawn_before = Contract::withdrawn(&e);
    cvlr_assume!(withdrawn_before >= 0);
    let channel_before = balance_of(&e, &token, &channel);
    clog!(amount, withdrawn_before, channel_before);
    Contract::close(&e, amount, nondet_bytesn_64());
    let payout = if amount > withdrawn_before { amount - withdrawn_before } else { 0 };
    let channel_after = balance_of(&e, &token, &channel);
    clog!(payout, channel_after);
    cvlr_satisfy!(channel_before > payout && channel_after == 0);
}

/// Witness: close pays the recipient and completes when the token refuses the refund. The prover
/// must find an execution of close that completes with a positive payout and a positive balance in
/// the channel. The channel keeps a balance only if the refund did not go through. Thus, a refused
/// refund does not stop close or the payout in this execution. The rule assumes a standard SEP-41 token (the token
/// model), three different addresses for funder, recipient and channel, and a withdrawn amount that
/// is not negative (the invariant).
#[rule]
pub fn close_returns_when_the_refund_is_refused(e: Env, amount: i128) {
    let token = Contract::token(&e);
    let from = Contract::from(&e);
    let to = Contract::to(&e);
    let channel = e.current_contract_address();
    cvlr_assume!(from != to && from != channel && to != channel);
    let withdrawn_before = Contract::withdrawn(&e);
    cvlr_assume!(withdrawn_before >= 0);
    let channel_before = balance_of(&e, &token, &channel);
    clog!(amount, withdrawn_before, channel_before);
    Contract::close(&e, amount, nondet_bytesn_64());
    let payout = if amount > withdrawn_before { amount - withdrawn_before } else { 0 };
    let channel_after = balance_of(&e, &token, &channel);
    clog!(payout, channel_after);
    cvlr_satisfy!(payout > 0 && channel_after > 0);
}
