    /// 📏 Quotes paid retirement of the current decoder receipt and its complete nested faults.
    pub fn decoder_close_demand(self: Pin<&Self>, body: usize) -> Result<RetirementDemand, ValueError> {
        let this = self.get_ref();
        this.receipt_close.next_owner_demands::<NativePasteDecoderReceipt>(this.receipt.is_some(), &None, body)
    }

    /// ♻ Drains the complete decoder outcome on the original paste retirement turn.
    pub fn close_decoder_receipt(
        self: Pin<&mut Self>, request: &ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        original(request, cx)?;
        if !cx.original_retirement_active() { return Err(invalid().into()); }
        // Retirement lends the pinned receipt slots while the original request remains resident.
        let this = unsafe { self.get_unchecked_mut() };
        retire_outcome(&mut this.receipt, &mut this.receipt_close, cx)
    }

