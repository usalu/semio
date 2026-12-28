//! 🚚️ What happens to a program instance the shell has switched away from, until it is closed; twin of `🟦️.ts`.

pub const CANCEL_BOUND_MS: u64 = 270_000;
pub const COMMIT_BOUND_MS: u64 = 30_000;
pub const DRAIN_BOUND_MS: u64 = 30_000;
pub const WAIT_BOUND_MS: u64 = 600_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Cancelling, Committing, Waiting, Draining, Failed, Closing }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outgoing {
    pub key: String,
    pub phase: Phase,
    pub since: u64,
    pub queued: u64,
}

#[derive(Clone, Debug)]
pub enum Event {
    SwitchAway { key: String, at: u64 },
    Answered { key: String, at: u64, committing: u64 },
    Idle { key: String, at: u64 },
    Persisted { key: String, at: u64 },
    PersistFailed { key: String, at: u64 },
    SwitchBack { key: String },
    Retry { key: String, at: u64 },
    Discard { key: String, at: u64 },
    Destroyed { key: String },
    Tick { at: u64 },
    LockFree { at: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect { RetireOperations, Persist, Destroy, Reuse, ReopenAfterClose, TellFailure, TellStillWaiting, TellStillRunning }

fn bound(phase: Phase) -> Option<u64> {
    match phase { Phase::Cancelling => Some(CANCEL_BOUND_MS), Phase::Committing => Some(COMMIT_BOUND_MS), Phase::Draining => Some(DRAIN_BOUND_MS), _ => None }
}

/// ⚙️ One event; instances that are not named stay as they are.
pub fn step(state: &mut Vec<Outgoing>, event: Event) -> Vec<(Effect, String)> {
    let key = match &event {
        Event::Tick { at } => {
            let mut effects = Vec::new();
            for entry in state.iter_mut().filter(|entry| bound(entry.phase).is_some_and(|bound| at.saturating_sub(entry.since) >= bound)) {
                let said = if entry.phase == Phase::Draining { Effect::TellFailure } else { Effect::TellStillRunning };
                (entry.phase, entry.since) = (Phase::Failed, *at);
                effects.push((said, entry.key.clone()));
            }
            for entry in state.iter_mut().filter(|entry| entry.phase == Phase::Waiting && at.saturating_sub(entry.queued) >= WAIT_BOUND_MS) {
                (entry.phase, entry.since) = (Phase::Failed, *at);
                effects.push((Effect::TellStillWaiting, entry.key.clone()));
            }
            return effects;
        }
        Event::LockFree { at } => {
            if state.iter().any(|entry| entry.phase == Phase::Draining) { return Vec::new(); }
            let Some(next) = state.iter_mut().find(|entry| entry.phase == Phase::Waiting) else { return Vec::new() };
            (next.phase, next.since) = (Phase::Draining, *at);
            return vec![(Effect::Persist, next.key.clone())];
        }
        Event::SwitchAway { key, .. } | Event::Answered { key, .. } | Event::Idle { key, .. } | Event::Persisted { key, .. } | Event::PersistFailed { key, .. } | Event::SwitchBack { key } | Event::Retry { key, .. } | Event::Discard { key, .. } | Event::Destroyed { key } => key.clone(),
    };
    let found = state.iter().position(|entry| entry.key == key);
    let one = |effect: Effect| vec![(effect, key.clone())];
    if let Event::SwitchAway { at, .. } = event {
        if found.is_some() { return Vec::new(); }
        state.push(Outgoing { key: key.clone(), phase: Phase::Cancelling, since: at, queued: at });
        return one(Effect::RetireOperations);
    }
    let Some(index) = found else { return Vec::new() };
    let phase = state[index].phase;
    let mut to = |next: Phase, at: u64| {
        (state[index].phase, state[index].since) = (next, at);
        if next == Phase::Waiting { state[index].queued = at; }
    };
    match event {
        Event::Answered { at, committing, .. } if phase == Phase::Cancelling && committing > 0 => { to(Phase::Committing, at); Vec::new() }
        Event::Idle { at, .. } if matches!(phase, Phase::Cancelling | Phase::Committing) => { to(Phase::Waiting, at); Vec::new() }
        Event::Persisted { at, .. } if phase == Phase::Draining => { to(Phase::Closing, at); one(Effect::Destroy) }
        Event::PersistFailed { at, .. } if phase == Phase::Draining => { to(Phase::Failed, at); one(Effect::TellFailure) }
        Event::Retry { at, .. } if phase == Phase::Failed => { to(Phase::Cancelling, at); Vec::new() }
        Event::Discard { at, .. } if phase == Phase::Failed => { to(Phase::Closing, at); one(Effect::Destroy) }
        Event::SwitchBack { .. } if phase == Phase::Closing => one(Effect::ReopenAfterClose),
        Event::SwitchBack { .. } => { state.remove(index); one(Effect::Reuse) }
        Event::Destroyed { .. } if phase == Phase::Closing => { state.remove(index); Vec::new() }
        _ => Vec::new(),
    }
}

/// 🔒️ Whether leaving the page would lose something.
pub fn unsaved(state: &[Outgoing]) -> bool {
    state.iter().any(|entry| entry.phase != Phase::Closing)
}

/// ✂️ Whether leaving cancels an operation: only a long job the app declares abandonable, never while a command is being repeated; in doubt it counts as finished by the person.
pub fn cancelled_on_leaving(abandonable: bool, repeating: bool) -> bool {
    abandonable && !repeating
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstSaveStep { Wait, Run, Stay }

/// 💾️ The save before the switch: it waits for the person's running transfer and never fails because of it; Cancel stays in the old document.
pub fn first_save_step(busy: bool, cancelled: bool) -> FirstSaveStep {
    if cancelled { FirstSaveStep::Stay } else if busy { FirstSaveStep::Wait } else { FirstSaveStep::Run }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
