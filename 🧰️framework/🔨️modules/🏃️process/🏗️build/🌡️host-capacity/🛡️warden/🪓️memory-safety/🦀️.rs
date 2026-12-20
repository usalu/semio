//! 🪓️ Composes the final Warden decision from the existing policy verdict and prior tick facts.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level { Calm, Guard, Danger }

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionKind { Suspend, Resume, Cancel, Report }

#[derive(Clone)]
pub struct Action<'a> {
    pub kind: ActionKind,
    pub id: &'a str,
    pub reason: &'a str,
    pub cap_megabytes: Option<u64>,
}

#[derive(Clone)]
pub struct Limits {
    pub guard: u64,
    pub danger: u64,
    pub resume: u64,
    pub swap_room: Option<u64>,
    pub headroom: Option<u64>,
    pub headroom_guard: u64,
    pub headroom_danger: u64,
}

pub struct Decision<'a> {
    pub level: Level,
    pub hold: bool,
    pub trigger: Option<&'a str>,
    pub calm_ticks: u64,
    pub swap_milliseconds: u64,
    pub limits: Limits,
    pub actions: Vec<Action<'a>>,
}

pub enum SafetyDepth { Calm, Guard, Danger }

pub struct Safety<'a> {
    pub depth: SafetyDepth,
    pub trigger: Option<&'a str>,
    pub terminate: Vec<(&'a str, &'a str)>,
    pub suspend: Vec<&'a str>,
    pub in_flight_megabytes: u64,
    pub suspend_blocked: bool,
    pub resume_blocked: bool,
    pub under_service_minimum_megabytes: u64,
}

pub struct Subject<'a> {
    pub id: &'a str,
    pub megabytes: u64,
    pub nonresident_megabytes: Option<u64>,
    pub stopped_footprint_megabytes: Option<u64>,
    pub interactive_service: bool,
    pub service: bool,
    pub under_service: bool,
}

impl Subject<'_> {
    fn sheltered(&self, minimum: u64) -> bool {
        let footprint = self.megabytes.max(self.nonresident_megabytes.unwrap_or(0))
            .max(self.stopped_footprint_megabytes.unwrap_or(0));
        self.interactive_service || self.service && !(self.under_service && footprint >= minimum)
    }
}

pub struct Previous {
    pub level: Level,
    pub calm_ticks: u64,
    pub swap_milliseconds: u64,
    pub calm_milliseconds: u64,
}

pub struct Tick<'a> {
    pub decision: Decision<'a>,
    pub terminated: Vec<(&'a str, &'a str)>,
    pub previous: Previous,
}

/// 🚦️ Applies the composed guard verdict and carries forward only the incumbent's next-tick fields.
pub fn final_tick<'a>(
    mut decision: Decision<'a>, safety: &Safety<'a>, subjects: &[Subject<'a>],
    prior_calm_milliseconds: u64, interval_milliseconds: u64,
) -> Tick<'a> {
    let mut terminated = Vec::<(&str, &str)>::new();
    if !matches!(safety.depth, SafetyDepth::Calm) {
        let danger = matches!(safety.depth, SafetyDepth::Danger);
        for &(id, trigger) in &safety.terminate {
            if let Some(entry) = terminated.iter_mut().find(|entry| entry.0 == id) {
                entry.1 = trigger;
            } else {
                terminated.push((id, trigger));
            }
        }
        let replacing = danger && (!safety.terminate.is_empty() || safety.in_flight_megabytes > 0);
        decision.actions.retain(|action| {
            !terminated.iter().any(|entry| entry.0 == action.id)
                && !safety.suspend.contains(&action.id)
                && !(replacing && action.kind == ActionKind::Cancel && action.reason == "danger")
                && !(safety.suspend_blocked && action.kind == ActionKind::Suspend)
                && !(safety.resume_blocked && action.kind == ActionKind::Resume
                    && !subjects.iter().any(|subject| subject.id == action.id
                        && subject.sheltered(safety.under_service_minimum_megabytes)))
        });
        decision.actions.extend(safety.suspend.iter().map(|&id| Action {
            kind: ActionKind::Suspend, id, reason: "danger", cap_megabytes: None,
        }));
        decision.actions.extend(safety.terminate.iter().map(|&(id, trigger)| Action {
            kind: ActionKind::Cancel, id, reason: if trigger == "grant" { "guard" } else { "danger" },
            cap_megabytes: None,
        }));
        let calm = decision.level == Level::Calm;
        if danger || calm || safety.trigger == Some("grant") {
            decision.trigger = safety.trigger;
        }
        if danger || calm {
            decision.level = if danger { Level::Danger } else { Level::Guard };
        }
        decision.hold = true;
    }
    let previous = Previous {
        level: decision.level,
        calm_ticks: decision.calm_ticks,
        swap_milliseconds: decision.swap_milliseconds,
        calm_milliseconds: if decision.calm_ticks == 0 { 0 } else { prior_calm_milliseconds + interval_milliseconds },
    };
    Tick { decision, terminated, previous }
}
