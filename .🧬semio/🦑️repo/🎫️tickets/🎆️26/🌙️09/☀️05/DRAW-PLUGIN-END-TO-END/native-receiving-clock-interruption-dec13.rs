    /// ⏱️ Keeps a clock-only interruption resumable under the next original receiving loan.
    pub fn with_resumable_native_receiving_work(
        &mut self,
        out: &mut Option<OriginalNativeReceivingOutcome>,
        floor: RetirementDemand,
        operation: impl FnOnce(
            &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
            RetainedCloneGrant,
            u64,
        ) -> Result<(), ValueError>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.receiving_floor_exceeds_turn(floor) { return Ok(false); }
        self.receiving.open(self.retained_grant())?;
        let witness = NativeReadinessWitness::default();
        let mut operation = Some(operation);
        let entered = self.original_receiving_outcome_exact(
            out,
            self.covering_receiving_quote(floor),
            Self::floor_grant(floor),
            semio_framework_job_receiving::OriginalReceivingOperation::ReceiveWithWork(
                &mut |native, grant, units| operation.take().unwrap()(native, grant, units),
            ),
            false,
            Some(&witness),
            None,
        )?;
        let empty_cancellation = out.as_ref().is_some_and(|scope| {
            scope.source_refusal.is_none() && scope.call.as_ref().is_err_and(|failure| {
                failure.output.is_none() && failure.context.is_none() && failure.receipt_refusal.is_none()
                    && failure.operation.as_ref().is_some_and(|error| {
                        error.kind == ValueRefusalKind::Canceled && error.scope().is_none()
                            && error.retained_progress() == RetainedCloneProgress::default()
                            && matches!(&error.message, std::borrow::Cow::Borrowed(_))
                    })
            })
        });
        if witness.interruption() == Some(NativeReadinessInterruption::Deadline)
            && !self.is_cancelled() && empty_cancellation
        {
            *out = None;
            return Ok(false);
        }
        Ok(entered)
    }

