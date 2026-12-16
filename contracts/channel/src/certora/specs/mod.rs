//! The rules. One module per unit, each gated on its own cargo feature, so a
//! build selects exactly one unit's rules.
//! The ungated modules are compiled with every unit.

pub mod configuration;
pub mod invariants;
#[cfg(feature = "certora_unit_closing")]
pub mod closing;
#[cfg(feature = "certora_unit_funding")]
pub mod funding;
#[cfg(feature = "certora_unit_invariant_rules")]
pub mod invariant_rules;
#[cfg(feature = "certora_unit_views")]
pub mod views;
#[cfg(feature = "certora_unit_withdrawal")]
pub mod withdrawal;
