use semio_framework::ViewModel;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::RetainedCloneProgress;

/// 🚦️ One bounded roster preflight outcome; cancellation does not mutate the source view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneRefreshRosterStep { Pending, Valid, Invalid, Cancelled }

/// 🧷️ Cursor over one caller-owned immutable view and the same original request strings.
#[derive(Default)]
pub struct PaneRefreshRosterCursor {
    source: usize,
    window_ptr: usize,
    window_len: usize,
    kind_ptr: usize,
    kind_len: usize,
    phase: u8,
    row: usize,
    byte: usize,
    found: Option<usize>,
}

impl PaneRefreshRosterCursor {
    /// 🪟️ Validates the selected window and exactly one matching roster kind one byte per funded turn.
    pub fn step(&mut self, view: &ViewModel, window: &str, kind: &str, cx: &mut StepContext<'_>) -> Result<PaneRefreshRosterStep, OriginalTurnFailure> {
        use PaneRefreshRosterStep::{Cancelled, Invalid, Pending, Valid};
        if cx.is_cancelled() { return Ok(Cancelled); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() < 1 || !progress.fits(cx.retained_grant()) { return Ok(Pending); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        if self.phase == 0 {
            if window.is_empty() || window.len() > 512 || kind.is_empty() || kind.len() > 512 { self.phase = 5; return Ok(Invalid); }
            self.source = view as *const _ as usize; self.window_ptr = window.as_ptr() as usize; self.window_len = window.len(); self.kind_ptr = kind.as_ptr() as usize; self.kind_len = kind.len(); self.phase = 1;
            return Ok(Pending);
        }
        if self.source != view as *const _ as usize || self.window_ptr != window.as_ptr() as usize || self.window_len != window.len() || self.kind_ptr != kind.as_ptr() as usize || self.kind_len != kind.len() { self.phase = 5; return Ok(Invalid); }
        match self.phase {
            1 => {
                let Some(selected) = view.window_id.as_deref() else { self.phase = 5; return Ok(Invalid) };
                if selected.len() != window.len() { self.phase = 5; return Ok(Invalid); }
                if self.byte < window.len() { if selected.as_bytes()[self.byte] != window.as_bytes()[self.byte] { self.phase = 5; return Ok(Invalid); } self.byte += 1; return Ok(Pending); }
                self.byte = 0; self.phase = 2; Ok(Pending)
            }
            2 => {
                let Some(row) = view.window_instances.get(self.row) else { if self.found.is_none() { self.phase = 5; return Ok(Invalid); } self.byte = 0; self.phase = 3; return Ok(Pending) };
                if row.id.len() != window.len() { self.row += 1; self.byte = 0; return Ok(Pending); }
                if self.byte < window.len() { if row.id.as_bytes()[self.byte] != window.as_bytes()[self.byte] { self.row += 1; self.byte = 0; } else { self.byte += 1; } return Ok(Pending); }
                if self.found.replace(self.row).is_some() { self.phase = 5; return Ok(Invalid); }
                self.row += 1; self.byte = 0; Ok(Pending)
            }
            3 => {
                let Some(row) = self.found.and_then(|index| view.window_instances.get(index)) else { self.phase = 5; return Ok(Invalid) };
                if row.window_kind_id.len() != kind.len() { self.phase = 5; return Ok(Invalid); }
                if self.byte < kind.len() { if row.window_kind_id.as_bytes()[self.byte] != kind.as_bytes()[self.byte] { self.phase = 5; return Ok(Invalid); } self.byte += 1; return Ok(Pending); }
                self.phase = 4; Ok(Valid)
            }
            4 => Ok(Valid),
            _ => Ok(Invalid),
        }
    }
}
