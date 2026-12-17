pub(super) async fn step_cold_pair_document_load<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, mut pending: cold_pair::ColdPairDocumentLoad, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<semio_framework::kernel::ColdPairIngressStatus, semio_framework_job::OriginalTurnFailure> {
    use protocol::DocumentArchiveLoadState;
    use semio_framework::kernel::ColdPairIngressStatus;
    use semio_plugin_actor_host::cold_early;
    const NOT_LIVE:u8=1; const CANCELLED:u8=2; const MEMORY:u8=3; const STALLED:u8=4;
    macro_rules! suspend { () => {{ let cursor=pending.cursor; COLD_PAIR_DOCUMENT_LOAD.with(|slot| *slot.borrow_mut()=Some(pending)); return Ok(ColdPairIngressStatus::Loading(cursor)); }} }
    macro_rules! attempt { ($value:expr) => { match $value { Ok(value)=>value, Err(failure)=>{ COLD_PAIR_DOCUMENT_LOAD.with(|slot| *slot.borrow_mut()=Some(pending)); return Err(failure); } } } }
    let lifetime=pending.cursor.lifetime;
    let live=native_close_key(runtime,lifetime.instance_id).ok().filter(|key|key.lifetime()==lifetime).map(|key|key.lifetime());
    let finish=|load,result:Result<(),Vec<u8>>|COLD_PAIR_INGRESS.with(|ingress|ingress.borrow_mut().finish_load(load,result,live));
    if pending.cold_source.is_none() {
        if live.is_none() { return Ok(finish(pending.load,Err(b"cold-pair.not-live".to_vec()))); }
        if semio_framework_trace::guest_linear_memory_over_refusal_ceiling() {
            return Ok(refuse_cold_pair_document_load(runtime,lifetime.instance_id,pending,"plugin.cold-pair.guest-memory-ceiling","the guest's linear memory passed its refusal ceiling, so the document load is refused instead of allocated into an abort").await);
        }
        if !pending.admitted {
            if pending.superseded { return Ok(finish(pending.load,Err(b"cold-pair.load-cancelled".to_vec()))); }
            match semio_plugin_runtime_ops::ops_document::plugin_begin_document_archive_load(runtime,lifetime.instance_id,pending.operation,&mut *pending.archive,&mut pending.admission,cx).await {
                Ok(true)=>pending.admitted=true,
                Ok(false)=>suspend!(),
                Err(failure)=>return Ok(finish(pending.load,Err(semio_framework_diagnostic::encode_fault_bytes(&admission_fault(&failure))))),
            }
        }
        if !attempt!(pending.begin_cold_turn(cx)) { suspend!(); }
    }
    attempt!(pending.validate_cold_turn(cx));
    if live.is_none() && pending.cold_reason!=NOT_LIVE {
        if !attempt!(pending.switch_cold_not_live(cx)) { suspend!(); }
    }
    if !pending.cold_result_ready {
        let reason=if live.is_none(){NOT_LIVE}else if semio_framework_trace::guest_linear_memory_over_refusal_ceiling(){MEMORY}else if pending.superseded{CANCELLED}else{0};
        if reason!=0 && pending.cold_reason==0 && !attempt!(pending.set_cold_phase(0,reason,cx)) { suspend!(); }
        if !attempt!(pending.cold_fault.prepare(pending.operation,cx)) { suspend!(); }
        if !attempt!(pending.cold_terminal.open(pending.operation,cx)) { suspend!(); }
        if pending.cold_reason==0 && !pending.cold_attached {
            if !attempt!(pending.prepare_cold_witness(live,cx)) { suspend!(); }
            if !attempt!(pending.attach_cold_witness(runtime,live,cx)) { suspend!(); }
        }
        if pending.cold_reason==NOT_LIVE {
            if pending.cold_output.is_none() {
                if !attempt!(pending.cold_fault.write_literal(pending.operation,cold_early::NOT_LIVE,cx)) { suspend!(); }
                if !attempt!(pending.cold_fault.take_bytes(pending.operation,&mut pending.cold_output,cx)) { suspend!(); }
            }
            if !attempt!(pending.set_cold_flag(1,cx)) { suspend!(); }
        } else {
            if pending.cold_outcome==0 {
                if pending.cold_reason!=0 {
                    let operation=pending.operation;
                    let cancel=attempt!(pending.try_cold_cancel(cx,|loan| {
                        if loan.should_yield() || loan.fuel_remaining()==0 { return Ok(false); }
                        loan.consume_fuel(1);
                        semio_plugin_runtime_ops::ops_document::plugin_cancel_document_archive_load_now(runtime,lifetime.instance_id,operation).map(|_|true).map_err(Into::into)
                    }));
                    if !cancel { suspend!(); }
                }
                let operation=pending.operation;
                let polled=attempt!(pending.cold_fault.poll_reserved(operation,cx,|loan,_| {
                    let status=semio_plugin_runtime_ops::ops_document::plugin_poll_document_archive_load_now(runtime,lifetime.instance_id,operation,identity,loan,false).map_err(semio_framework_job::OriginalTurnFailure::from)?;
                    if !status.fault.is_empty() { return Err(semio_framework_value::ValueError::invariant("cold scoped status returned owned fault bytes").into()); }
                    let phase=match status.state { DocumentArchiveLoadState::Pending|DocumentArchiveLoadState::Running=>0,DocumentArchiveLoadState::Ready=>1,DocumentArchiveLoadState::Fault=>2,DocumentArchiveLoadState::Cancelled=>3 };
                    Ok((phase,status.completed,status.total))
                }));
                let Some((phase,completed,total))=polled else { suspend!(); };
                if phase==0 {
                    if pending.cold_reason==0 && pending.observe_progress(completed,total) { if !attempt!(pending.set_cold_phase(0,STALLED,cx)) { suspend!(); } }
                    suspend!();
                }
                if phase==3 && pending.cold_reason==0 { if !attempt!(pending.set_cold_phase(0,CANCELLED,cx)) { suspend!(); } }
                if !attempt!(pending.set_cold_phase(1,if phase==1{1}else{2},cx)) { suspend!(); }
            }
            if !pending.cold_acknowledged {
                if !pending.cold_terminal.has_bytes() {
                    let operation=pending.operation;
                    if pending.cold_reason!=0 && !pending.cold_attached {
                        let empty=attempt!(semio_plugin_runtime_ops::ops_document::plugin_cold_unbound_terminal_empty(runtime,lifetime.instance_id,operation,cx));
                        let Some(empty)=empty else { suspend!(); };
                        if !empty { let failure=semio_framework_value::ValueError::invariant("uninstalled cold terminal still owns fault allocation; exact registry issuer required").into(); COLD_PAIR_DOCUMENT_LOAD.with(|slot|*slot.borrow_mut()=Some(pending)); return Err(failure); }
                        if !attempt!(pending.cold_terminal.seed_empty(operation,cx)) { suspend!(); }
                    } else {
                        let transfer=match pending.cold_terminal.destination(operation,cx) {
                            Ok(Some(output))=>semio_plugin_runtime_ops::ops_document::plugin_take_cold_archive_fault(runtime,lifetime.instance_id,operation,output,cx),
                            Ok(None)=>suspend!(),
                            Err(failure)=>{COLD_PAIR_DOCUMENT_LOAD.with(|slot|*slot.borrow_mut()=Some(pending));return Err(failure);}
                        };
                        if !attempt!(transfer) { suspend!(); }
                    }
                }
                let operation=pending.operation;
                let ack=attempt!(pending.cold_terminal.try_acknowledge(operation,cx,|_| {
                    semio_plugin_runtime_ops::ops_document::plugin_acknowledge_document_archive_load_now(runtime,lifetime.instance_id,operation).map(|_|true).map_err(Into::into)
                }));
                if !ack { suspend!(); }
                if !attempt!(pending.set_cold_flag(0,cx)) { suspend!(); }
            }
            if pending.cold_reason==0 && pending.cold_outcome==2 {
                if pending.cold_output.is_none() && !attempt!(pending.cold_terminal.take(pending.operation,&mut pending.cold_output,cx)) { suspend!(); }
            } else {
                if !attempt!(pending.cold_terminal.close(cx)) { suspend!(); }
                if pending.cold_reason!=0 {
                    let literal=match pending.cold_reason { CANCELLED=>cold_early::CANCELLED,MEMORY=>cold_early::GUEST_MEMORY,STALLED=>cold_early::LOAD_STALLED,_=>return Err(semio_framework_value::ValueError::invariant("invalid cold refusal").into()) };
                    if pending.cold_output.is_none() {
                        if !attempt!(pending.cold_fault.write_literal(pending.operation,literal,cx)) { suspend!(); }
                        if !attempt!(pending.cold_fault.take_bytes(pending.operation,&mut pending.cold_output,cx)) { suspend!(); }
                    }
                }
            }
            if !attempt!(pending.set_cold_flag(1,cx)) { suspend!(); }
        }
    }
    if !attempt!(pending.close_cold_turn(cx)) { suspend!(); }
    if pending.cold_reason==NOT_LIVE {
        let receipt=COLD_PAIR_INGRESS.with(|ingress|ingress.borrow_mut().finish_not_live_retained(&mut pending,live,cx));
        let Some(receipt)=attempt!(receipt) else { suspend!(); };
        return Ok(receipt);
    }
    let reply=attempt!(pending.finish_cold_turn(cx));
    let Some((kind,bytes))=reply else { suspend!(); };
    Ok(finish(pending.load,if kind==1 {Ok(())} else {Err(bytes.expect("fault outcome owns its bytes"))}))
}

