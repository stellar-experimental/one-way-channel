//! Structural invariants. The `invariant_rules` module examines the constructor and the entry
//! points that write each entry. The component rules show that the other entry points do not change
//! these entries. No assertion rule of a component assumes the invariants. The two witness rules of
//! `close` assume `withdrawn_non_negative`, to start from a reachable state.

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
