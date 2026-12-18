//! An in-process model of the SEP-41 tokens this contract calls, for verification only.
//!
//! The Certora Soroban Prover does not follow a call into another contract: the call returns an
//! arbitrary value and changes nothing. Through the real client, two reads of one balance are two
//! unrelated numbers, so no rule about what a transfer did can be proven.
//!
//! Under the `certora` feature, `lib.rs` imports this module as `token` in place of
//! `soroban_sdk::token`. Thus the contract's token client is this module's `Client`. The tokens'
//! state lives in this contract's own persistent storage, under a key type of its own and keyed by
//! the token's address, so a contract holding several tokens keeps them apart.
//!
//! What a verdict then assumes: each token behaves like a standard SEP-41 token. A transfer moves
//! exactly `amount` from `from` to `to`, needs `from`'s authorization, and panics on a negative
//! amount or an insufficient balance. There is no fee on transfer, no hook, and no call back into
//! this contract. A `try_` function that changes state may also fail for no stated reason, and then
//! changes nothing: a real token can refuse for reasons the model does not track.
//!
//! A rule reads the model's state with `balance_of`, and may fix a balance before the call with
//! `set_balance`.

use cvlr::cvlr_assume;
use cvlr::nondet::nondet;
use cvlr_soroban::is_auth;
use soroban_sdk::{contracttype, Address, Env, Error, InvokeError, TryFromVal, Val};

/// The model's storage keys. A variant is stored as its name and fields, not its type's name, so
/// the names are chosen not to collide with the contract's own: `DataKey::Balance(a, b)` and a
/// `Balance(a, b)` here would be one entry.
#[contracttype]
enum CertoraTokenKey {
    /// (token, holder) -> i128
    CertoraBalance(Address, Address),
}

/// The balance `holder` has on `token`, as the model holds it.
///
/// Storage starts arbitrary, so an entry could hold anything. A SEP-41 balance is never negative,
/// and every write here keeps it so; the read assumes it.
pub fn balance_of(env: &Env, token: &Address, holder: &Address) -> i128 {
    let key = CertoraTokenKey::CertoraBalance(token.clone(), holder.clone());
    let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
    cvlr_assume!(balance >= 0);
    balance
}

/// Fixes `holder`'s balance on `token` outright, for a rule about a particular balance.
pub fn set_balance(env: &Env, token: &Address, holder: &Address, balance: i128) {
    let key = CertoraTokenKey::CertoraBalance(token.clone(), holder.clone());
    env.storage().persistent().set(&key, &balance);
}

// `move_balance` returns false, and changes nothing, where a real token would panic.

fn move_balance(env: &Env, token: &Address, from: &Address, to: &Address, amount: i128) -> bool {
    if amount < 0 {
        return false;
    }
    let from_balance = balance_of(env, token, from);
    if from_balance < amount {
        return false;
    }
    if balance_of(env, token, to).checked_add(amount).is_none() {
        return false;
    }
    set_balance(env, token, from, from_balance - amount);
    // Read again after the write, so a transfer to oneself leaves the balance as it was. No
    // overflow: this read is at most the one checked above.
    let to_balance = balance_of(env, token, to);
    set_balance(env, token, to, to_balance + amount);
    true
}

/// What a client's `try_` function returns, spelled as the SDK's generated clients spell it.
pub type Attempt<T> = Result<Result<T, <T as TryFromVal<Env, Val>>::Error>, Result<Error, InvokeError>>;

fn succeeded<T: TryFromVal<Env, Val>>(value: T) -> Attempt<T> {
    Ok(Ok(value))
}

fn failed<T: TryFromVal<Env, Val>>() -> Attempt<T> {
    Err(Err(InvokeError::Abort))
}

fn outcome(ok: bool) -> Attempt<()> {
    if ok {
        succeeded(())
    } else {
        failed()
    }
}

/// What a transfer's `to` may be: an `Address`, and from soroban-sdk 23 a `MuxedAddress`.
pub trait Recipient {
    fn recipient(self) -> Address;
}

impl Recipient for Address {
    fn recipient(self) -> Address {
        self
    }
}

impl Recipient for &Address {
    fn recipient(self) -> Address {
        self.clone()
    }
}

/// The client the contract calls a token through. It has the functions of the SDK's `TokenClient`
/// that the contract calls.
pub struct Client<'a> {
    pub env: Env,
    pub address: Address,
    _phantom: core::marker::PhantomData<&'a ()>,
}

impl<'a> Client<'a> {
    pub fn new(env: &Env, address: &Address) -> Self {
        Self {
            env: env.clone(),
            address: address.clone(),
            _phantom: core::marker::PhantomData,
        }
    }

    /// Whether a `try_` call that changes state, authorized by `signer`, goes ahead.
    fn admitted(&self, signer: &Address) -> bool {
        !nondet::<bool>() && is_auth(signer.clone())
    }

    // SEP-41

    pub fn balance(&self, id: &Address) -> i128 {
        balance_of(&self.env, &self.address, id)
    }

    pub fn transfer(&self, from: &Address, to: impl Recipient, amount: &i128) {
        from.require_auth();
        if !move_balance(&self.env, &self.address, from, &to.recipient(), *amount) {
            panic!("token transfer failed");
        }
    }

    pub fn try_transfer(&self, from: &Address, to: impl Recipient, amount: &i128) -> Attempt<()> {
        outcome(self.admitted(from) && move_balance(&self.env, &self.address, from, &to.recipient(), *amount))
    }
}

// From soroban-sdk 23 a transfer's `to` is a `MuxedAddress`; the token moves the balance of the
// address it wraps.
use soroban_sdk::MuxedAddress;

impl Recipient for MuxedAddress {
    fn recipient(self) -> Address {
        self.address()
    }
}

impl Recipient for &MuxedAddress {
    fn recipient(self) -> Address {
        self.address()
    }
}
