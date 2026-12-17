use std::cell::RefCell;
use std::time::Instant;

#[derive(Default)]
struct Totals { owner: usize, calls: [u64; 14], nanos: [u128; 14], conflict: bool }
thread_local! { static TOTALS: RefCell<Totals> = RefCell::new(Totals::default()); }

pub struct Span { stage: usize, start: Option<Instant>, terminal: bool }
impl Span {
    pub fn begin(owner: usize, stage: usize, wand: bool) -> Self {
        let active = TOTALS.with(|cell| {
            let mut state = cell.borrow_mut();
            if state.owner == 0 && wand { state.owner = owner; }
            if state.owner != 0 && state.owner != owner && wand { state.conflict = true; }
            state.owner == owner && owner != 0
        });
        Self { stage: stage.min(13), start: active.then(Instant::now), terminal: false }
    }
    pub fn finish(&mut self) { self.terminal = true; }
}
impl Drop for Span {
    fn drop(&mut self) {
        let Some(start) = self.start else { return };
        let elapsed = start.elapsed().as_nanos();
        TOTALS.with(|cell| {
            let mut state = cell.borrow_mut();
            state.calls[self.stage] = state.calls[self.stage].saturating_add(1);
            state.nanos[self.stage] = state.nanos[self.stage].saturating_add(elapsed);
            if self.terminal {
                eprintln!("WAND_STAGE_V1 conflict={} calls={:?} nanos={:?}", state.conflict, state.calls, state.nanos);
                *state = Totals::default();
            }
        });
    }
}
