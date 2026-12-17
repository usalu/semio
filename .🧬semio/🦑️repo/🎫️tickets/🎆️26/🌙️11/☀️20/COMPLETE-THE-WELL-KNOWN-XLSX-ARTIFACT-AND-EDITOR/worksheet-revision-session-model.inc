mod control {
    use super::*;
    use std::sync::Mutex;
    type Control = Arc<Mutex<RevisionPollTurn>>;
    pub struct ControlBirth { pending: Option<Control> }
    impl ControlBirth {
        pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 1, ..Default::default() } }
        pub fn receive_borrowed(_: WorksheetReadView<'_>, output: &mut Option<Self>, _: &mut StepContext<'_>) -> Result<bool, ValueError> {
            *output = Some(Self { pending: None });
            Ok(true)
        }
        pub fn demand(&self) -> Result<(RetirementDemand, u64), ValueError> { Ok((Self::birth_demand(), 1)) }
        pub fn step_borrowed(&mut self, _: WorksheetReadView<'_>, _: &mut StepContext<'_>) -> Result<bool, ValueError> {
            self.pending = Some(Arc::new(Mutex::new(RevisionPollTurn::default())));
            Ok(true)
        }
        pub fn recovery_demand(&self) -> RetirementDemand { RetirementDemand::default() }
        pub fn output_demand() -> RetirementDemand { Self::birth_demand() }
        pub fn is_published(&self) -> bool { self.pending.is_some() }
        pub fn is_empty(&self) -> bool { self.pending.is_none() }
        pub fn take_output_borrowed(&mut self, _: WorksheetReadView<'_>, _: &mut StepContext<'_>, output: &mut Option<Control>) -> Result<bool, ValueError> {
            *output = self.pending.take();
            Ok(output.is_some())
        }
        pub fn take_output_for_close_borrowed(&mut self, read: WorksheetReadView<'_>, cx: &mut StepContext<'_>, output: &mut Option<Control>) -> Result<bool, ValueError> {
            self.take_output_borrowed(read, cx, output)
        }
        pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> { Ok(Self::birth_demand()) }
        pub fn close_step(&mut self, _: &mut StepContext<'_>) -> Result<bool, ValueError> { self.pending.take(); Ok(true) }
    }
    pub fn clone_control_demand() -> RetirementDemand { ControlBirth::birth_demand() }
    pub fn clone_control_borrowed(_: &ControlBirth, _: WorksheetReadView<'_>, source: &Control, output: &mut Option<Control>, _: &mut StepContext<'_>) -> Result<bool, ValueError> {
        *output = Some(Arc::clone(source));
        Ok(true)
    }
    pub struct ControlClose { first: Option<Control>, last: Option<Control> }
    impl ControlClose {
        pub fn receive_demand() -> RetirementDemand { ControlBirth::birth_demand() }
        pub fn receive_borrowed(
            _: &mut ControlBirth, _: WorksheetReadView<'_>, first: &mut Option<Control>, last: &mut Option<Control>,
            output: &mut Option<Self>, _: &mut StepContext<'_>,
        ) -> Result<bool, ValueError> {
            *output = Some(Self { first: first.take(), last: last.take() });
            Ok(true)
        }
        pub fn demand(&self) -> RetirementDemand { Self::receive_demand() }
        pub fn is_empty(&self) -> bool { self.first.is_none() && self.last.is_none() }
        pub fn step(&mut self, _: &mut StepContext<'_>) -> Result<bool, ValueError> {
            if self.first.take().is_none() { self.last.take(); }
            Ok(self.is_empty())
        }
    }
}
#[path = "session.rs"]
mod session;
