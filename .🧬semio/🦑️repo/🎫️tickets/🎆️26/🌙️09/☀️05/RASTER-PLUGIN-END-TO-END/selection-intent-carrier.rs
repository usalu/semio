/// 🧷️ A private selection intent belongs to one exact original caller and typed operation.
pub struct SelectionIntentCapture {
    source: semio_framework_job::OriginalSourceBinding,
    operation: semio_framework_job::OperationId,
    generation: semio_framework_job::Generation,
    witness: Option<SelectionIntentWitness>,
}

impl SelectionIntentCapture {
    /// 📸️ Captures only from the active original caller and a live interaction owner.
    pub fn capture(intents:&SelectionIntentAuthority, source:semio_framework_job::OriginalSourceBinding, operation:semio_framework_job::OperationId, generation:semio_framework_job::Generation, cx:&semio_framework_job::StepContext<'_>)->Option<Self> {
        if !source.matches(cx) { return None }
        Some(Self { source, operation, generation, witness:Some(intents.capture()?) })
    }

    /// 🛂️ Takes the witness once only while caller, typed operation and live selection owner still match.
    pub fn take_current(&mut self, intents:&SelectionIntentAuthority, operation:semio_framework_job::OperationId, generation:semio_framework_job::Generation, cx:&semio_framework_job::StepContext<'_>)->Option<SelectionIntentWitness> {
        if !self.source.matches(cx) || self.operation!=operation || self.generation!=generation { return None }
        let witness=self.witness?;
        if !intents.is_current(witness) { return None }
        self.witness.take()
    }

    /// 🧹️ Drops the retained private witness without producing an authorization.
    pub fn clear(&mut self) { self.witness=None; }
}
