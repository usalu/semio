#[derive(Default)]
pub struct Metrics { armed: bool, calls: [u64; 14], micros: [u64; 14], missing_clock: u64, outcome: Option<&'static str> }
pub struct Start { stage: usize, time: Option<u64> }
impl Metrics {
    pub fn start(&mut self, stage: usize, is_wand: bool, clock: fn() -> Option<u64>) -> Option<Start> {
        if !self.armed {
            if !is_wand || !semio_framework_job::runtime_diagnostics_enabled() { return None; }
            self.armed = true;
        }
        Some(Start { stage: stage.min(13), time: clock() })
    }
    pub fn finish(&mut self, start: Option<Start>, clock: fn() -> Option<u64>, outcome: Option<&'static str>, terminal: bool) {
        let Some(start) = start else { return };
        let end = clock();
        self.calls[start.stage] = self.calls[start.stage].saturating_add(1);
        match (start.time, end) {
            (Some(begin), Some(end)) if end >= begin => self.micros[start.stage] = self.micros[start.stage].saturating_add(end - begin),
            _ => self.missing_clock = self.missing_clock.saturating_add(1),
        }
        if let Some(outcome) = outcome { self.outcome = Some(outcome); }
        if terminal {
            eprintln!("WAND_STAGE_V2 outcome={} calls={:?} micros={:?} missing_clock={}", self.outcome.unwrap_or("closed-before-outcome"), self.calls, self.micros, self.missing_clock);
            self.armed = false;
        }
    }
}
