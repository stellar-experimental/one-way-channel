//! The channel configuration in storage. The configuration rules read it before and after a call.

use crate::DataKey;
use soroban_sdk::{Address, BytesN, Env};

/// The entries that `__constructor` writes. No other entry point must change them. This type reads
/// each entry as an `Option`. Thus, if a call removes an entry, the rule sees a change, not a
/// failed read after the call.
pub struct Configuration {
    pub token: Option<Address>,
    pub from: Option<Address>,
    pub to: Option<Address>,
    pub commitment_key: Option<BytesN<32>>,
    pub refund_waiting_period: Option<u32>,
}

impl Configuration {
    pub fn read(e: &Env) -> Self {
        let storage = e.storage().instance();
        Configuration {
            token: storage.get(&DataKey::Token),
            from: storage.get(&DataKey::From),
            to: storage.get(&DataKey::To),
            commitment_key: storage.get(&DataKey::CommitmentKey),
            refund_waiting_period: storage.get(&DataKey::RefundWaitingPeriod),
        }
    }
}
