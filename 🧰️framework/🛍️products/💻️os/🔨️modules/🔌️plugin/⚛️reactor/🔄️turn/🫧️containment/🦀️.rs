//! 🫧️ A phase of a turn that cannot be carried out is reported to its program and the turn goes on. Only a broken custody invariant stops the actor.
use super::*;

/// 🔐️ The code of a fault that says the reactor lost track of an owner.
pub const REACTOR_CUSTODY_CODE: &str = "plugin.reactor-close-authority";

thread_local! {
    /// 🔁️ The last reported refusal, so a phase that refuses again on a turn nobody caused stays silent.
    static LAST_TURN_REFUSAL: RefCell<Option<(u32, String, String)>> = const { RefCell::new(None) };
}

/// 🧑️ A turn a person caused reports its refusal even when it repeats the last one.
pub(super) fn admit_turn_refusals(person_caused: bool) {
    if person_caused { LAST_TURN_REFUSAL.with(|last| *last.borrow_mut() = None) }
}

/// ⚖️ The fault of a failure its phase can carry alone; `None` stops the actor.
pub(super) fn turn_phase_fault(failure: &semio_framework_job::OriginalTurnFailure) -> Option<semio_framework::Fault> {
    semio_framework_job::contained_fault(failure).filter(|fault| fault.code.0 != REACTOR_CUSTODY_CODE)
}

/// 🫧️ Answers the value of a phase, or reports its refusal to `instance` and answers `None`.
pub(super) fn contain_turn_phase<T, E: Into<semio_framework_job::OriginalTurnFailure>>(outcome: Result<T, E>, instance: u32, effects: &mut Vec<Effect>) -> Result<Option<T>, semio_framework_job::OriginalTurnFailure> {
    let failure = match outcome { Ok(value) => return Ok(Some(value)), Err(error) => error.into() };
    let Some(fault) = turn_phase_fault(&failure) else { return Err(failure) };
    let refusal = (instance, fault.code.0.clone(), fault.message.clone());
    LAST_TURN_REFUSAL.with(|last| {
        let mut last = last.borrow_mut();
        if last.as_ref() != Some(&refusal) {
            effects.push(shell_fault_effect(instance, &fault));
            *last = Some(refusal);
        }
    });
    Ok(None)
}

/// 🎯️ The program a refusal is reported to when its phase names none: the first live one.
pub(super) fn first_live_instance<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>) -> u32 {
    let Ok(mut lifetimes) = runtime.guest_lifetimes.try_borrow_mut() else { return 0 };
    for index in 0..lifetimes.slots.values.len() {
        if let Some(slot) = lifetimes.slots.get_mut(index) {
            if slot.cell.is_live() { return slot.cell.lifetime().instance_id }
        }
    }
    0
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
