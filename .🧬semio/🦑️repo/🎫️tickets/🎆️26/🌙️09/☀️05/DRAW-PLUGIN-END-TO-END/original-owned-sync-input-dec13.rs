    /// 🧳 Runs one synchronous owned turn without dropping its input on refusal.
    pub fn execute_owned<R>(mut self, mut input: R, run: impl for<'turn> FnOnce(&mut R, &mut StepContext<'turn>, OriginalSourceTurnWitness<'turn>) -> Result<(), OriginalTurnFailure>) -> OriginalOwnedCallerReturn<(R, Result<(), OriginalTurnFailure>)> {
        let mut receiving_refusal = None;
        let status = if self.issued || !self.ready {
            Err(ValueError::invariant("owned original turn cannot issue its wallet twice").into())
        } else {
            self.issued = true;
            let wallet = self.wallet.take().expect("one sealed original wallet remains before its only issue");
            let budget = StepBudget { fuel: wallet.fuel, deadline_us: wallet.deadline, retained: wallet.grant };
            let source = self.source.as_ref().expect("paid original source remains owned through its context");
            match source.borrow_context_for_turn(&self.dispatch, budget, wallet.clock, &mut self.sequence, &mut self.recipient) {
                Err(error) => { self.wallet = Some(wallet); Err(error.into()) }
                Ok(mut cx) => {
                    cx.park_restore(wallet.state);
                    let bound = cx.bind_original_source_epoch(wallet.epoch).and_then(|()| wallet.clock_binding.map_or(Ok(()), |binding| cx.bind_original_clock_binding(binding)));
                    let identity = OriginalRetainedLoanIdentity::capture(&cx);
                    let cancel = cx.original_cancel_token() as *const _ as usize;
                    let result = match bound { Ok(()) => run(&mut input, &mut cx, self.dispatch.witness()), Err(error) => Err(error.into()) };
                    let matched = identity.matches(&cx) && cx.original_source_epoch() == Some(wallet.epoch) && cancel == cx.original_cancel_token() as *const _ as usize && cx.fuel_remaining() <= wallet.fuel;
                    self.work_units_spent = cx.original_work_units_spent(); self.receiving_valid = matched;
                    if !matched { receiving_refusal = Some(ValueError::invariant("owned producer replaced its actual issuing context")); }
                    let fuel = if matched { cx.fuel_remaining() } else { 0 };
                    self.wallet = Some(OwnedTurnWallet { fuel, state: cx.park_state(), ..wallet });
                    result
                }
            }
        };
        OriginalOwnedCallerReturn { turn: self, original: ManuallyDrop::new(Some(Ok((input, status)))), receiving_refusal: ManuallyDrop::new(receiving_refusal) }
    }

