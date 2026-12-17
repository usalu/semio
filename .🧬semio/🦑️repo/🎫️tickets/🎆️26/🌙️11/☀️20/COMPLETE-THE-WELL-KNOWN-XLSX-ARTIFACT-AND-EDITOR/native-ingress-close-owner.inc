    /// 🛑 Stops issuing new work and drains the already admitted receiving children.
    pub fn close_receiving(
        self: Pin<&mut Self>, request: &mut ArtifactReservedToolJobRequest<A>, depth: usize,
        native_fault: &mut Option<NativeReceivingEffectOutcome<ValueError>>,
        packet_fault: &mut Option<ActionPacketFailure>, cx: &mut StepContext<'_>,
    ) -> Result<NativeIngressClose, OriginalTurnFailure> {
        original(request, cx)?;
        if !cx.original_retirement_active() { return Err(invalid().into()); }

        // All context slots and the pinned bootstrap remain in the ingress allocation.
        let this = unsafe { self.get_unchecked_mut() };
        let Self {source,packet,status,failure,plan,bootstrap,bootstrap_admission,bootstrap_result,bootstrap_failure,round,receipt,receipt_close}=this;
        let mut bootstrap = unsafe { Pin::new_unchecked(bootstrap) };
        let mut context = context(request, source, packet, status, failure, depth, cx)?;
        if !bootstrap.as_ref().terminal_is_empty() || plan.is_some() {
            let mut context = BirthContext { ingress: context, plan, output: round.bootstrap_output()? };
            step_bootstrap(bootstrap.as_mut(), &mut context, bootstrap_admission, bootstrap_result, bootstrap_failure, receipt, cx)?;
            return Ok(NativeIngressClose::Pending);
        }
        if !bootstrap_admission.terminal_is_empty() {
            bootstrap_admission.retire_step(cx)?;
            return Ok(NativeIngressClose::Pending);
        }
        if bootstrap_failure.is_some() {
            if native_fault.is_some() { return Ok(NativeIngressClose::FaultsResident); }
            replace_slot(cx, 2 * size_of_val(bootstrap_failure), || *native_fault = bootstrap_failure.take())?;
            return Ok(NativeIngressClose::Pending);
        }
        if bootstrap_result.is_some() {
            replace_slot(cx, size_of_val(bootstrap_result), || *bootstrap_result = None)?;
            return Ok(NativeIngressClose::Pending);
        }
        if round.native_failure_demand()?.is_some() {
            if native_fault.is_some() { return Ok(NativeIngressClose::FaultsResident); }
            round.return_native_failure(&context, native_fault, cx)?;
            return Ok(NativeIngressClose::Pending);
        }
        if round.settlement_demand(&context)?.is_some() {
            round.settle(&mut context, cx)?;
            return Ok(NativeIngressClose::Pending);
        }
        if round.authority_is_resident() {
            if round.receive_is_pending() {
                round.recover(&mut context, cx)?;
            } else if let Some(_) = context.failure.as_ref() {
                if packet_fault.is_some() { return Ok(NativeIngressClose::FaultsResident); }
                replace_slot(cx, 2 * size_of_val(&*context.failure), || *packet_fault = context.failure.take())?;
            } else if context.status.is_some() {
                replace_slot(cx, size_of_val(&*context.status), || *context.status = None)?;
            } else {
                round.release_authority(&context, cx)?;
            }
            return Ok(NativeIngressClose::Pending);
        }
        if round.accepted().is_some() {
            round.close_accepted(&context, cx)?;
            return Ok(NativeIngressClose::Pending);
        }
        if let Some(proof) = round.refused() {
            if proof.failure().is_some() {
                if packet_fault.is_some() { return Ok(NativeIngressClose::FaultsResident); }
                round.return_failure(&context, packet_fault, cx)?;
            } else {
                round.close_failure(&context, cx)?;
            }
            return Ok(NativeIngressClose::Pending);
        }
        if receipt.is_some() || !receipt_close.is_empty() {
            retire_outcome(receipt, receipt_close, cx)?;
            return Ok(NativeIngressClose::Pending);
        }
        if !round.terminal_is_empty() { return Err(invalid().into()); }
        Ok(if native_fault.is_some() || packet_fault.is_some() { NativeIngressClose::FaultsResident }
        else { NativeIngressClose::ReceivingDrained })
    }

