#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublishedAckVerdict { Pending, Obsolete, Advanced }

// Insert the enum at module scope; replace mark_published_ack inside impl PatchTracker with:
    pub fn mark_published_ack(&self, ack: &SurfaceReconcilePublishedAck) -> Result<bool, &'static str> {
        Ok(self.classify_published_ack(ack)? != PublishedAckVerdict::Pending)
    }

    pub fn classify_published_ack(&self, ack: &SurfaceReconcilePublishedAck) -> Result<PublishedAckVerdict, &'static str> {
        let generation = ack.generation();
        let revision = ack.revision().0;
        let Some(surface) = ack.surface().map(|surface| surface.0.as_str()) else { return Ok(PublishedAckVerdict::Pending) };
        let mut state = self.state.try_borrow_mut().map_err(|_| "published ACK target is busy")?;
        let Some(slot) = state.slots.iter_mut().flatten().find(|slot| slot.surface.0.as_str() == surface) else { return Ok(PublishedAckVerdict::Pending) };
        if slot.generation != generation {
            return Ok(if generation != 0 && slot.generation > generation { PublishedAckVerdict::Obsolete } else { PublishedAckVerdict::Pending });
        }
        let current = slot.reconciler.as_ref().map_or_else(
            || slot.producer.as_ref().and_then(|producer| producer.reconciler.as_ref()).map_or_else(|| slot.job.as_ref().map_or(ui_contract::UiRevision::default(), SurfaceReconcileJob::base_revision), SurfaceReconciler::revision),
            SurfaceReconciler::revision,
        );
        if slot.reconciler.as_ref().is_some_and(|reconciler|!reconciler.native_resource_loans_terminal_is_empty()){return Ok(PublishedAckVerdict::Pending)}
        if revision == current.0 && revision > slot.acknowledged_revision.0 {
            slot.acknowledged_revision = ui_contract::UiRevision(revision);
            return Ok(PublishedAckVerdict::Advanced);
        }
        Ok(PublishedAckVerdict::Pending)
    }

