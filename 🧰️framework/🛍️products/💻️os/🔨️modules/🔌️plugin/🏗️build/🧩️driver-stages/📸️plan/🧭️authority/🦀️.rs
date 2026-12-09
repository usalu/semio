//! 🧭️ The authority a retained component build is restricted to.

use crate::Refusal;

/// 🛂️ What a component build claims: whether it is retained, whether it retains an emitter, its mode and facet, and whether the emitter is held or pinned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetainedBuild { pub retained: bool, pub emitter: bool, pub mode: String, pub facet: String, pub emitter_held: bool, pub emitter_pin: bool }

/// 🛂️ Restricts retained component production to its issued release model and emitter pair.
pub fn require_retained_component_build(input: &RetainedBuild) -> Result<(), Refusal> {
    if input.retained && (input.mode != "release" || input.facet != "model" || !input.emitter || input.emitter_held || input.emitter_pin) { return Err(Refusal::plain("Retained release model and emitter required", "Gehaltenes Release-Modell und gehaltener Emitter erforderlich")); }
    if input.emitter && !input.retained { return Err(Refusal::plain("Retained component claim required for emitter", "Gehaltener Komponentenanspruch für den Emitter erforderlich")); }
    Ok(())
}
