//! 🔁️ Exchange turns of the plugin artifact channel: child dependencies, the sequenced exchange, one command turn, reply frame admission and the response wait. See [`super`].

use super::*;

fn retain_unadmitted<T>(events: &mut Vec<T>, admitted: bool) {
    if admitted && !events.is_empty() { events.remove(0); }
}

#[cfg(test)]
mod offered_input_tests {
    use super::retain_unadmitted;
    #[test]
    fn offered_events_are_retained_across_continuations_until_admitted() {
        let mut events = vec![11, 12];
        retain_unadmitted(&mut events, false);
        assert_eq!(events, vec![11, 12]);
        events.push(13);
        retain_unadmitted(&mut events, false);
        assert_eq!(events, vec![11, 12, 13]);
        retain_unadmitted(&mut events, true);
        assert_eq!(events, vec![12, 13]);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "projection-gis.rs"]
mod projection_gis_tests;

//#region 🔖️ArtifactChannel
#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 🔢️ The next command sequence — the one number the kernel envelope and the command itself share.
    pub(super) fn take_seq(&mut self) -> u64 {
        let seq = self.next_seq;
        self.next_seq += 1;
        seq
    }

    /// 🪆️ The inference dependencies a composed artifact's readers compose on read (design §20.15): one
    /// `child:<slot>/<childId>` → HEAD snapshot pack per owned member, read with `ReadChildHeads` from the guest that holds the document.
    pub(crate) fn read_child_heads(&mut self, instance: u32, scope: &ActivationScope) -> Result<Vec<(String, Vec<u8>)>, Fault> {
        let seq = self.take_seq();
        match self.exchange_sequenced_scoped(instance, &store::AppCommand::ReadChildHeads { seq }, seq, scope)? {
            store::AppFrame::ChildHeads { entries, .. } => Ok(child_head_dependencies(entries)),
            store::AppFrame::Error { fault, .. } => Err(decode_guest_fault(&fault)),
            other => Err(Self::not_wired("ReadChildHeads", format!("the guest answered seq {seq} with {}", app_frame_tag(&other)))),
        }
    }

    /// 🔁️ [`Self::exchange_one_real`] for a command already stamped with `seq` — the archive load's
    /// `store::DocumentArchiveLoadHost` stamps its own, because its operation IS its admission's sequence.
    pub(super) fn exchange_sequenced(&mut self, instance: u32, real_command: &store::AppCommand, seq: u64) -> Result<store::AppFrame, Fault> {
        self.exchange_sequenced_scoped(instance, real_command, seq, &ActivationScope::detached())
    }

    pub(super) fn exchange_sequenced_scoped(&mut self, instance: u32, real_command: &store::AppCommand, seq: u64, scope: &ActivationScope) -> Result<store::AppFrame, Fault> {
        scope.checkpoint()?;
        let deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
        loop {
            let turn = self.exchange_one_turn(instance, real_command, seq, scope);
            if std::env::var_os("SEMIO_LOAD_TRACE").is_some() { eprintln!("[load-trace] turn t={}ms seq={seq} {}: {}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis()), match &turn { Ok(CommandTurn::Settled(_)) => "settled", Ok(CommandTurn::MoreWork) => "more-work", Err(_) => "error" }, self.instances.get(&instance).map_or_else(String::new, |poll| poll.pending_diagnostic())); }
            let turn = match turn {
                Ok(turn) if matches!(real_command, store::AppCommand::MediaOut { .. }) => scope.advance(ActivationPhase::ReadingDocument, 0.5).map(|()| turn),
                result => result,
            };
            match turn {
                Ok(CommandTurn::Settled(frame)) => return Ok(frame),
                Ok(CommandTurn::MoreWork) if std::time::Instant::now() < deadline => continue,
                Ok(CommandTurn::MoreWork) => {
                    self.discard_instance(instance);
                    return Err(Fault { code: "budget.exceeded".to_string(), message: format!("AppCommand seq {seq} reached its wall budget before it settled; the instance was discarded and the next command starts on a fresh one") });
                }
                Err(fault) if fault.code == ACTIVATION_CANCELLED_FAULT_CODE => {
                    if !self.closing_instances.contains(&instance) { self.discard_instance(instance); }
                    if let Err(cleanup) = self.retire_cancelled_command(instance, seq) {
                        return Err(Fault { code: cleanup.code, message: format!("{}; cleanup: {}", fault.message, cleanup.message) });
                    }
                    return Err(self.settle_instance_cancellation(instance, fault));
                }
                Err(fault) => return Err(fault),
            }
        }
    }

    /// ♻️ Retires the host command and answer pages after the cancelled guest was closed.
    fn retire_cancelled_command(&mut self, instance: u32, seq: u64) -> Result<(), Fault> {
        if !self.pending_exchanges.get(instance).is_some_and(|pending| pending.seq == seq) {
            return Ok(());
        }
        if self.pending_command_closes.is_active(u64::from(instance), seq) {
            self.pending_command_closes.begin_close(u64::from(instance), seq).map_err(|fault| Self::not_wired("cancelled command owner", format!("{}: {}", fault.code.0, fault.message)))?;
        }
        let page_bytes = semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES;
        while !self.pending_exchanges.close_response_step(instance, page_bytes).0 {}
        while !self.pending_command_closes.close_step(page_bytes).0 {}
        let terminal = self.pending_exchanges.remove(instance).expect("cancelled exchange reached terminal empty");
        assert!(terminal.response.terminal_is_empty(), "cancelled response reached terminal empty");
        Ok(())
    }

    /// 🔁️ ONE guest turn, or one bounded host-side bookkeeping step, of the command above. Returns [Design notes](README.md#source-notes-44).
    fn exchange_one_turn(&mut self, instance: u32, real_command: &store::AppCommand, seq: u64, scope: &ActivationScope) -> Result<CommandTurn, Fault> {
        if !self.rejected_command_builds.terminal_is_empty() {
            self.rejected_command_builds.close_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES);
            return Ok(CommandTurn::MoreWork);
        }
        let left_behind = self.pending_exchanges.slots.iter().flatten().find(|pending| pending.instance != instance).map(|pending| (pending.instance, pending.seq));
        if let Some((other, abandoned)) = left_behind {
            self.retire_cancelled_command(other, abandoned)?;
            return Ok(CommandTurn::MoreWork);
        }
        begin_closing_abandoned_exchange(&self.pending_exchanges, &mut self.pending_command_closes, instance, seq)?;
        if let Some(seq) = self.pending_exchanges.get(instance).map(|pending| pending.seq) {
            if !self.pending_command_closes.is_active(u64::from(instance), seq) {
                let (response_complete, _) = self.pending_exchanges.close_response_step(instance, semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES);
                if !response_complete {
                    return Ok(CommandTurn::MoreWork);
                }
                let (complete, _, _) = self.pending_command_closes.close_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES);
                if complete {
                    let terminal = self.pending_exchanges.remove(instance).expect("closed pending exchange reached terminal empty");
                    assert!(terminal.response.terminal_is_empty(), "closed pending response reached terminal empty");
                }
                return Ok(CommandTurn::MoreWork);
            }
        }
        if self.pending_exchanges.get(instance).is_none() && !persistent_command_completion_port_ready() {
            return Err(Self::not_wired("AppCommand", "persistent command completion submit/poll/cancel authority is not admitted"));
        }
        if self.pending_exchanges.get(instance).is_none() {
            if let Some(guest) = self.instances.get(&instance) {
                if std::env::var_os("SEMIO_ESCROW_TRACE").is_some() {
                    eprintln!("[semio-os-mcp] command spent={:?} (items, copy bytes, release bytes)", guest.spent_currencies());
                }
                guest.renew_command_currencies().map_err(|error| Self::not_wired("command currencies", format!("{error:?}")))?;
                if std::env::var_os("SEMIO_ESCROW_TRACE").is_some() {
                    eprintln!("[semio-os-mcp] escrow instance={instance} held={:?}", guest.held_escrow());
                }
            }
            if !self.pending_exchanges.can_insert(instance) || !self.pending_command_closes.can_insert(u64::from(instance)) || !self.rejected_command_builds.can_insert(u64::from(instance)) {
                return Err(Fault { code: "budget.exceeded".to_string(), message: "fixed pending command authority is saturated or collided".to_string() });
            }
            let command = ::semio_framework_async::poll::resolve_ready(store::encode_app_command(real_command)).map_err(|fault| Self::not_wired("encoding AppCommand", format!("{}: {}", fault.code.0, fault.message)))?;
            let envelope = semio_framework::kernel::CommandEnvelope { instance, seq, command };
            let mut owners = semio_framework::kernel::CommandEnvelopeSet::try_new().map_err(|fault| Self::not_wired("reserving command batch", format!("{}: {}", fault.code.0, fault.message)))?;
            if let Err((fault, rejected)) = owners.try_push(envelope) {
                self.rejected_command_builds.insert_admitted(u64::from(instance), semio_framework::kernel::RejectedCommandBuild::new(owners, rejected));
                return Err(Self::not_wired("admitting command owner", format!("{}: {}", fault.code.0, fault.message)));
            }
            let batch = match semio_framework::kernel::CommandBatch::try_new(seq, owners) {
                Ok(batch) => batch,
                Err((fault, owners)) => {
                    self.rejected_command_builds.insert_admitted(u64::from(instance), semio_framework::kernel::RejectedCommandBuild::from_admitted(owners));
                    return Err(Self::not_wired("admitting command batch", format!("{}: {}", fault.code.0, fault.message)));
                }
            };
            self.pending_command_closes.insert_admitted(u64::from(instance), seq, semio_framework::kernel::CommandBatchDriver::new(seq, batch));
            self.pending_exchanges.insert_admitted(PendingExchange { instance, seq, response: PendingResponsePage::Empty, ingress_fault: None });
        }
        assert_eq!(self.pending_exchanges.get(instance).expect("pending exchange was admitted").seq, seq, "the retained exchange answers the command this turn drives");
        let event = self
            .pending_command_closes
            .with_driver_mut(u64::from(instance), seq, |driver| driver.next_page())
            .map_err(|fault| Self::not_wired("retained command driver", format!("{}: {}", fault.code.0, fault.message)))?
            .map_err(|fault| Self::not_wired("command page", format!("{}: {}", fault.code.0, fault.message)))?
            .map(|(cursor, bytes)| semio_framework::kernel::Event::CommandIngressPage { cursor, bytes })
            .unwrap_or(semio_framework::kernel::Event::Wake);
        self.pending_command_closes.prepare_suspend(u64::from(instance), seq).map_err(|fault| Self::not_wired("suspending command owner", format!("{}: {}", fault.code.0, fault.message)))?;
        let mut resumed = false;
        let mut published: Vec<String> = Vec::new();
        let mut unreadable: Vec<u8> = Vec::new();
        let outcome = self.with_native_turn_scoped(instance, std::slice::from_ref(&event), scope, |channel, turn| {
            channel.pending_command_closes.resume(u64::from(instance), seq).map_err(|fault| Self::not_wired("resuming command owner", format!("{}: {}", fault.code.0, fault.message)))?;
            resumed = true;
            let progress = channel.pending_command_closes
                .with_driver_mut(u64::from(instance), seq, |driver| driver.observe(&turn.command_ingress, semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES))
                .map_err(|fault| Self::not_wired("retained command driver", format!("{}: {}", fault.code.0, fault.message)))?
                .map_err(|fault| Self::not_wired("command acknowledgement", format!("{}: {} — the guest answered {:?} while this gateway drives instance {instance} seq {seq}", fault.code.0, fault.message, turn.command_ingress)))?;
            for effect in &turn.effects {
                published.push(effect_shape(instance, effect));
                if let Some(payload) = document_backbone_payload(&channel.actor_label, effect) { channel.backbone_egress.push(payload.to_vec()); }
            }
            for effect in &turn.effects { channel.note_deferred(effect); channel.capture_local_interaction(instance, effect); }
            let pending = channel.pending_exchanges.get_mut(instance).expect("pending exchange was admitted");
            for effect in &turn.effects { unreadable.extend(Self::admit_reply_frame(pending, instance, seq, effect)); }
            if matches!(progress, semio_framework::kernel::CommandBatchProgress::Faulted) && pending.ingress_fault.is_none() {
                pending.ingress_fault = Some(ingress_fault_text(&turn.command_ingress));
            }
            Ok(progress)
        });
        if !resumed {
            self.pending_command_closes.resume(u64::from(instance), seq).map_err(|fault| Self::not_wired("resuming command owner", format!("{}: {}", fault.code.0, fault.message)))?;
        }
        if outcome.is_err() { self.discard_instance(instance); }
        match outcome? {
            semio_framework::kernel::CommandBatchProgress::Complete => {
                self.pending_command_closes.remove_terminal(u64::from(instance), seq).map_err(|fault| Self::not_wired("terminal command owner", format!("{}: {}", fault.code.0, fault.message)))?;
                let mut pending = self.pending_exchanges.remove(instance).expect("terminal pending exchange");
                if let Err(fault) = self.await_response(instance, seq, &mut pending.response, unreadable, scope, matches!(real_command, store::AppCommand::MediaOut { .. })) {
                    while !pending.response.close_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES).0 {}
                    return Err(Fault { code: fault.code, message: format!("{}; the acknowledging turn published {}", fault.message, named_shapes(&published)) });
                }
                pending.response.take(seq).map(CommandTurn::Settled)
            }
            semio_framework::kernel::CommandBatchProgress::Faulted => {
                self.pending_command_closes.begin_close(u64::from(instance), seq).map_err(|fault| Self::not_wired("faulted command owner", format!("{}: {}", fault.code.0, fault.message)))?;
                let (response_complete, _) = self.pending_exchanges.close_response_step(instance, semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES);
                if !response_complete {
                    return Ok(CommandTurn::MoreWork);
                }
                let (complete, _, _) = self.pending_command_closes.close_step(semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES);
                if complete {
                    let terminal = self.pending_exchanges.remove(instance).expect("faulted exchange reached an empty terminal owner");
                    assert!(terminal.response.terminal_is_empty(), "faulted pending response reached terminal empty");
                    Err(Self::not_wired("command ingress", format!("the guest refused seq {seq}: {}", terminal.ingress_fault.unwrap_or_else(|| "no reason reported".to_string()))))
                } else {
                    Ok(CommandTurn::MoreWork)
                }
            }
            semio_framework::kernel::CommandBatchProgress::PageReady | semio_framework::kernel::CommandBatchProgress::Waiting => Ok(CommandTurn::MoreWork),
        }
    }

    /// 📬️ Admits one effect, if it is THIS command's answer. [Design notes](README.md#source-notes-192).
    fn admit_reply_frame(pending: &mut PendingExchange, instance: u32, seq: u64, effect: &semio_framework::kernel::Effect) -> Option<u8> {
        let payload = shell_app_frame_payload(instance, effect)?;
        let Some(prefix) = store::app_frame_reply_prefix(payload) else { return payload.first().copied() };
        if !(prefix.done && pending.response.holds_frame()) && prefix.answers(seq) {
            pending.response.admit_frame(payload);
        }
        None
    }

    /// 📮️ Wakes the guest until it publishes the frame answering `seq`, once its command ingress has [Design notes](README.md#source-notes-234).
    fn await_response(&mut self, instance: u32, seq: u64, response: &mut PendingResponsePage, mut unreadable: Vec<u8>, scope: &ActivationScope, media: bool) -> Result<(), Fault> {
        let mut deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
        let mut foreign: Vec<u64> = Vec::new();
        let mut next_events = vec![semio_framework::kernel::Event::Wake];
        while matches!(response, PendingResponsePage::Empty) || !self.spawned_jobs.is_empty() || next_events.iter().any(|event| !matches!(event, semio_framework::kernel::Event::Wake)) {
            let job_scope = self.owe_spawned_jobs(instance, &mut next_events, scope)?;
            let outcome = self.with_native_turn_scoped_disposition(instance, &next_events[..1], job_scope.as_ref().unwrap_or(scope), |channel, turn| {
                for effect in &turn.effects {
                    channel.note_deferred(effect);
                    channel.capture_job_refusal(instance, effect);
                    channel.capture_local_interaction(instance, effect);
                    if let semio_framework::kernel::Effect::Respond { req, .. } = effect { foreign.push(req.0); }
                    let Some(payload) = shell_app_frame_payload(instance, effect) else { continue; };
                    let Some(prefix) = store::app_frame_reply_prefix(payload) else { unreadable.extend(payload.first()); continue; };
                    if prefix.answers(seq) && matches!(response, PendingResponsePage::Empty) { response.admit_frame(payload); }
                }
                Ok(matches!(turn.status, semio_framework::kernel::TurnStatus::Idle) && turn.next_wake.is_none())
            });
            if outcome.is_err() { self.discard_instance(instance); }
            let (mut idle, admitted) = outcome?;
            retain_unadmitted(&mut next_events, admitted);
            if next_events.is_empty() { next_events.push(semio_framework::kernel::Event::Wake); }
            let invocations = self.take_deferred_invocations();
            if !invocations.is_empty() {
                let completed = self.settle_invocations(instance, &invocations, scope)?;
                if next_events.len() == 1 && matches!(next_events[0], semio_framework::kernel::Event::Wake) { next_events.clear(); }
                next_events.extend(completed);
                idle = false;
            }
            if !self.spawned_jobs.is_empty() {
                self.settle_spawned_jobs(&next_events, idle && admitted)?;
                deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
                if !self.spawned_jobs.is_empty() { continue; }
            }
            if matches!(response, PendingResponsePage::Empty) && idle && admitted {
                if !foreign.is_empty() {
                    return Err(Fault { code: "channel.not-wired".to_string(), message: format!("the guest acknowledged command seq {seq} and answered request(s) {foreign:?} instead") });
                }
                if !unreadable.is_empty() {
                    return Err(Fault { code: "channel.not-wired".to_string(), message: format!("the guest answered command seq {seq} with frame tag(s) {unreadable:?} this gateway cannot classify") });
                }
                response.stamp_settled();
                return Ok(());
            }
            if std::time::Instant::now() >= deadline {
                return Err(Self::budget_fault(&format!("the guest acknowledged command seq {seq} but published no response in")));
            }
            if media && matches!(response, PendingResponsePage::Empty) {
                scope.advance(ActivationPhase::ReadingDocument, 0.5)?;
            }
        }
        Ok(())
    }
}
//#endregion 🔖️ArtifactChannel
