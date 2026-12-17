//! 🧱️ Builds a small versioned geometry record under original construction authority.
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step, receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::{RetainedCloneClose, retained_clone_grant_admits}};
use semio_framework_value_control_contract::allocation::backing::allocate_exact_vector;
use std::fmt::Write;

const TEXT_CAPACITY: usize = 512;
const FRAGMENT_WORK: u64 = 64;

struct Fragment { bytes: [u8; 64], len: usize }

impl Write for Fragment {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        let end = self.len.checked_add(value.len()).ok_or(std::fmt::Error)?;
        self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?.copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// 🏷️ The values are copied scalars; the string remains retained until transfer or paid close.
pub struct ClipboardGeometryText {
    width: u32,
    height: u32,
    origin: [u32; 2],
    transform: [f64; 6],
    text: Option<String>,
    retirement: RetainedCloneClose,
    phase: u8,
    taken: bool,
    closing: bool,
}

impl ClipboardGeometryText {
    pub fn new(width: u32, height: u32, origin: [u32; 2], transform: [f64; 6]) -> Result<Self, ValueError> {
        if width == 0 || height == 0 || transform.iter().any(|value| !value.is_finite()) {
            return Err(ValueError::invariant("clipboard geometry is invalid"));
        }
        Ok(Self { width, height, origin, transform, text: None, retirement: RetainedCloneClose::default(), phase: 0, taken: false, closing: false })
    }

    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.taken || self.closing { return Err(ValueError::invariant("clipboard geometry text is closed").into()); }
        self.drive(cx)
    }

    fn drive(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.text.is_none() {
            if let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| self.allocate(effect))? {
                receive_original_retained_work(cx, RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result, work })?;
            }
            return Ok(false);
        }
        if self.phase == 11 { return Ok(true); }
        if cx.should_yield() || cx.fuel_remaining() < FRAGMENT_WORK + 1 { return Ok(false); }
        let fragment = self.fragment()?;
        if !cx.charge_retained_item(fragment.len, 0, 0)? { return Ok(false); }
        cx.consume_fuel(FRAGMENT_WORK);
        let text = self.text.as_mut().expect("clipboard geometry allocation was admitted");
        if text.len() + fragment.len > TEXT_CAPACITY { return Err(ValueError::invariant("clipboard geometry exceeds its bound").into()); }
        text.push_str(std::str::from_utf8(&fragment.bytes[..fragment.len]).expect("geometry formatter writes UTF-8"));
        self.phase += 1;
        Ok(self.phase == 11)
    }

    fn allocate(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.text.is_some() { return Err(ValueError::invariant("clipboard geometry allocation already exists")); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<String>>(), capacity_bytes: TEXT_CAPACITY, depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if effect.actual().is_some() { return Err(ValueError::invariant("clipboard geometry allocation marker is occupied")); }
        *effect.actual() = Some(0);
        let bytes = allocate_exact_vector::<u8>(TEXT_CAPACITY)?;
        *effect.actual() = Some(bytes.capacity());
        self.text = Some(String::from_utf8(bytes).expect("empty geometry backing is UTF-8"));
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: TEXT_CAPACITY, ..Default::default() }))
    }

    fn fragment(&self) -> Result<Fragment, ValueError> {
        let mut fragment = Fragment { bytes: [0; 64], len: 0 };
        match self.phase {
            0 => write!(&mut fragment, "{{\"version\":1,\"width\":{}", self.width),
            1 => write!(&mut fragment, ",\"height\":{}", self.height),
            2 => write!(&mut fragment, ",\"origin\":[{}", self.origin[0]),
            3 => write!(&mut fragment, ",{}],\"transform\":[", self.origin[1]),
            4..=9 => write!(&mut fragment, "{}{:.17e}", if self.phase == 4 { "" } else { "," }, self.transform[(self.phase - 4) as usize]),
            10 => write!(&mut fragment, "]}}"),
            _ => return Err(ValueError::invariant("clipboard geometry phase is invalid")),
        }.map_err(|_| ValueError::invariant("clipboard geometry fragment exceeds its bound"))?;
        Ok(fragment)
    }

    pub fn take(&mut self, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("clipboard geometry destination is occupied").into()); }
        if !self.advance(cx)? { return Ok(false); }
        let bytes = std::mem::size_of::<Option<String>>() + std::mem::size_of::<bool>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        *output = self.text.take();
        self.taken = true;
        Ok(true)
    }

    pub fn begin_close(&mut self) { self.closing = true; }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<String>(self.text.is_some(), &None, body)
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.text, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else {
                self.retirement.step_granted(body, effect)
            }
        })?;
        Ok(if self.terminal_is_empty() { step } else { match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step } })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.text.is_none() && self.retirement.is_empty()
    }
}

impl Drop for ClipboardGeometryText {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "clipboard geometry requires funded retirement");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pixels::{BlockingTurns, EffectTurns};
    use semio_framework_value::RetainedCloneGrant;

    #[test]
    fn geometry_birth_is_single_and_respects_grant() {
        let mut geometry = ClipboardGeometryText::new(7, 5, [0, 0], [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]).unwrap();
        let mut turns = BlockingTurns::new(254);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: TEXT_CAPACITY, maximum_release_bytes: TEXT_CAPACITY, maximum_depth: 1 };
        let denied = turns.turn(RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant }, |effect| geometry.allocate(effect)).unwrap().unwrap();
        assert_eq!(denied.progress(), RetainedCloneProgress::default());
        assert!(geometry.text.is_none());
        let step = turns.turn(grant, |effect| geometry.allocate(effect)).unwrap().unwrap();
        assert!(matches!(step, RetainedCloneStep::Complete(_)));
        assert_eq!(step.progress().retained_capacity_bytes, TEXT_CAPACITY);
        assert_eq!(geometry.text.as_ref().unwrap().capacity(), TEXT_CAPACITY);
        assert!(turns.turn(grant, |effect| geometry.allocate(effect)).unwrap().is_err());
        drop(geometry.text.take());
        geometry.begin_close();
    }

    #[test]
    fn bounded_fragments_preserve_extreme_geometry() {
        let values = [f64::MAX, f64::MIN, f64::MIN_POSITIVE, -0.0, 1.25, -42.0];
        let mut geometry = ClipboardGeometryText::new(u32::MAX, 7, [3, u32::MAX], values).unwrap();
        let mut output = String::new();
        for phase in 0..11 {
            geometry.phase = phase;
            let fragment = geometry.fragment().unwrap();
            assert!(fragment.len <= 64);
            output.push_str(std::str::from_utf8(&fragment.bytes[..fragment.len]).unwrap());
        }
        assert!(output.len() <= TEXT_CAPACITY);
        assert_eq!(output, format!("{{\"version\":1,\"width\":{},\"height\":7,\"origin\":[3,{}],\"transform\":[{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e}]}}", u32::MAX, u32::MAX, values[0], values[1], values[2], values[3], values[4], values[5]));
        geometry.begin_close();
    }
}
