//! The rules. One module per unit, each gated on its own cargo feature, so a
//! build selects exactly one unit's rules.
//! The ungated modules are compiled with every unit.

#[cfg(feature = "certora_unit_closing")]
pub mod closing;
pub mod configuration;
#[cfg(feature = "certora_unit_funding")]
pub mod funding;
#[cfg(feature = "certora_unit_invariant_rules")]
pub mod invariant_rules;
pub mod invariants;
#[cfg(feature = "certora_unit_withdrawal")]
pub mod withdrawal;
