//! Structural invariants, assumed by every component's rules.

use crate::{Contract, DataKey};
use soroban_sdk::Env;

/// Whether `__constructor` has run. `__constructor` is the only writer of `DataKey::From`.
pub fn initialized(e: &Env) -> bool {
    e.storage().instance().has(&DataKey::From)
}

/// The withdrawn amount of an initialized channel is never negative.
///
/// Writers of `DataKey::WithdrawnAmount`: `settle` and `close`, which store the commitment
/// `amount` after rejecting a negative one. `__constructor` creates the channel without writing it.
pub fn withdrawn_non_negative(e: &Env) -> bool {
    !initialized(e) || Contract::withdrawn(e) >= 0
}
