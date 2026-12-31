//! 📥️ Diverts registered original-media pages before the generic command byte reader.

#[path = "📥️natural-source.rs"]
mod natural_source;
pub use natural_source::drive_natural_source_format;
#[path = "📤️picker.rs"]
mod picker;
#[path = "📥️folder-load.rs"]
mod folder_load;
#[path = "📸️projection.rs"]
mod projection;
pub use projection::{drive_projection_request, ProjectionProgress, ProjectionSource};
pub use folder_load::{drive_folder_archive, is_folder_archive_event};
pub use picker::continue_original_picker_effects;
pub use semio_plugin_decl_media::original_media::issue::pending_picker_effect;

use semio_framework::kernel::{CommandIngressStatus, CommandPageCursor, Event, FixedCommandPage, OriginalMediaControlEvent, OriginalMediaWireControl, ORIGINAL_MEDIA_COMMAND_KIND};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime;
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;

pub fn drive_raw_media<PA: PluginApp>(
    runtime: &PluginRuntime<PA>, events: &mut Option<Event>, command_page: &mut Option<(CommandPageCursor, FixedCommandPage)>,
    closing: &[u32], _identity: &mut EntityIdentityAuthority<'_>, cx: &mut StepContext<'_>,
) -> Result<Option<CommandIngressStatus>, OriginalTurnFailure> {
    if let Some(Event::WindowSelectionControl(event))=events.as_ref(){
        if command_page.is_some()||closing.contains(&event.instance)||event.activation_generation==0||event.action_sequence==0||event.request_id==0||event.attempt==0||!matches!(event.phase.as_str(),"request"|"poll"|"release"){return Err(reactor_close_fault("selection ACK control is invalid").into())}
        let key=runtime.live_instance_key(event.instance)?;if key.lifetime.activation_generation!=event.activation_generation{return Err(reactor_close_fault("selection ACK activation changed").into())}
        let token=semio_framework_actor::typed_operation_page::TypedOperationResultToken{receiver:event.instance,operation:event.operation,generation:event.page_generation,sequence:event.sequence,attempt:event.attempt};
        let origin=semio_framework::kernel::MountedUiActionOrigin{activation_generation:event.activation_generation,action_sequence:event.action_sequence};
        let grant=cx.retained_grant();let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Event>>()+size_of::<semio_framework::kernel::WindowSelectionAck>(),..Default::default()};
        if cx.should_yield()||cx.fuel_remaining()<2||!receipt.fits(grant){return Ok(Some(CommandIngressStatus::Idle))}
        let mut result=None;cx.with_retained_loan(semio_framework_value::RetainedCloneGrant{maximum_items:grant.maximum_items-receipt.copied_items,maximum_copy_bytes:grant.maximum_copy_bytes-receipt.copied_bytes,..grant},|cx|cx.with_original_work_loan(cx.fuel_remaining()-1,u64::MAX,|cx|{
            result=with_slot(runtime,event.instance,cx,|_,app,cx|match event.phase.as_str(){
                "request"=>Ok(match app.enqueue_selection_ack_request(token,event.operation_generation,origin,event.request_id,cx)?{Some(true)=>1,Some(false)=>0,None=>2}),
                "poll"=>Ok(match app.selection_ack_receipt_settled(token,event.operation_generation,origin,event.request_id){Some(true)=>1,Some(false)=>0,None=>2}),
                "release"=>Ok(if app.release_selection_ack(token,event.operation_generation,origin,event.request_id,cx)?{1}else{0}),
                _=>unreachable!(),
            })?;Ok(())
        }))?;
        let Some(result)=result else{return Ok(Some(CommandIngressStatus::Idle))};cx.consume_retained(receipt)?;cx.consume_fuel(1);
        let Some(Event::WindowSelectionControl(event))=events.take() else{unreachable!()};
        return Ok(Some(CommandIngressStatus::WindowSelectionAck(semio_framework::kernel::WindowSelectionAck{instance:event.instance,activation_generation:event.activation_generation,action_sequence:event.action_sequence,operation:event.operation,operation_generation:event.operation_generation,page_generation:event.page_generation,sequence:event.sequence,attempt:event.attempt,request_id:event.request_id,phase:event.phase,result})));
    }
    if let Some(Event::MountedDownloadControl(event))=events.as_ref(){
        if command_page.is_some(){return Err(reactor_close_fault("mounted download shares a fixed-page turn").into())}
        if closing.contains(&event.instance){return Err(reactor_close_fault("mounted download instance is closing").into())}
        let parse=|value:&str|->Result<u64,OriginalTurnFailure>{if value.is_empty() || value.len()>20 || (value.len()>1 && value.starts_with('0')) || !value.bytes().all(|b|b.is_ascii_digit()){return Err(reactor_close_fault("mounted download decimal is invalid").into())}value.parse().map_err(|_|reactor_close_fault("mounted download decimal exceeds u64").into())};
        let operation=parse(&event.operation_id)?;let generation=parse(&event.generation)?;let offset=parse(&event.offset)?;
        let action=match event.action.as_str(){"read"=>0,"acknowledge"=>1,"close"=>2,"cancel"=>3,_=>return Err(reactor_close_fault("mounted download action is invalid").into())};
        if operation==0 || (action==1 && !(1..=4096).contains(&event.length)) || (action!=1 && event.length!=0){return Err(reactor_close_fault("mounted download control is invalid").into())}
        let key=runtime.live_instance_key(event.instance)?;if key.lifetime.activation_generation!=event.activation_generation{return Err(reactor_close_fault("mounted download activation changed").into())}
        let grant=cx.retained_grant();let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Event>>()+size_of::<semio_framework::kernel::MountedDownloadAck>()+event.offset.len(),retained_capacity_bytes:event.offset.len(),..Default::default()};
        if cx.should_yield()||cx.fuel_remaining()<2||!receipt.fits(grant){return Ok(Some(CommandIngressStatus::Idle))}
        let mut result=None;cx.with_retained_loan(semio_framework_value::RetainedCloneGrant{maximum_items:grant.maximum_items-receipt.copied_items,maximum_copy_bytes:grant.maximum_copy_bytes-receipt.copied_bytes,maximum_capacity_bytes:grant.maximum_capacity_bytes-receipt.retained_capacity_bytes,..grant},|cx|cx.with_original_work_loan(cx.fuel_remaining()-1,u64::MAX,|cx|{result=with_slot(runtime,event.instance,cx,|_,app,cx|app.mounted_download_step(operation,generation,offset,event.length,action,cx))?;Ok(())}))?;
        let Some((chunk,acknowledged,source_closed))=result else{return Ok(Some(CommandIngressStatus::Idle))};
        if chunk.is_none()&&!acknowledged&&!source_closed{return Ok(Some(CommandIngressStatus::Idle))}
        let chunk_offset=if chunk.is_some(){Some(event.offset.clone())}else{None};
        let mut actual=receipt;if chunk_offset.is_none(){actual.copied_bytes-=event.offset.len();actual.retained_capacity_bytes=0}else{actual.retained_capacity_bytes=chunk_offset.as_ref().unwrap().capacity()}
        cx.consume_retained(actual)?;cx.consume_fuel(1);
        let Some(Event::MountedDownloadControl(event))=events.take() else{unreachable!()};
        return Ok(Some(CommandIngressStatus::MountedDownloadAck(semio_framework::kernel::MountedDownloadAck{instance:event.instance,activation_generation:event.activation_generation,operation_id:event.operation_id,generation:event.generation,offset:event.offset,action:event.action,length:event.length,chunk:chunk.map(|(_,bytes,output_closed)|semio_framework::kernel::MountedDownloadChunk{offset:chunk_offset.expect("paid chunk offset"),bytes,output_closed}),acknowledged,source_closed})));
    }
    if !matches!(events.as_ref(), Some(Event::OriginalMediaControl(_))) {
        if let Some(status) = natural_source::drive(runtime, events, command_page, closing, cx)? { return Ok(Some(status)); }
    }
    if let Some(Event::OriginalMediaControl(event)) = events.as_ref() {
        if command_page.is_some() { return Err(reactor_close_fault("original media control shares a fixed-page turn").into()); }
        let grant = cx.retained_grant();
        let close = raw_control_close(event);
        if grant.maximum_depth == 0 || cx.fuel_remaining() == 0 || !close.fits(grant) {
            return Ok(Some(CommandIngressStatus::Idle));
        }
        let mut ack = None;
        cx.with_retained_loan(semio_framework_value::RetainedCloneGrant {
            maximum_items: grant.maximum_items - close.copied_items,
            maximum_copy_bytes: grant.maximum_copy_bytes - close.copied_bytes,
            maximum_release_bytes: grant.maximum_release_bytes - close.released_bytes,
            ..grant
        }, |cx| {
            cx.with_original_work_loan(cx.fuel_remaining() - 1, u64::MAX, |cx| {
                ack = control(runtime, event, closing, cx)?;
                Ok(())
            })
        })?;
        if ack.is_some() {
            cx.consume_retained(close)?;
            cx.consume_fuel(1);
            events.take();
        }
        return Ok(Some(ack.unwrap_or(CommandIngressStatus::Idle)));
    }
    if let Some((cursor, _)) = command_page.as_ref().filter(|(cursor, _)| cursor.kind == ORIGINAL_MEDIA_COMMAND_KIND) {
        let cursor = cursor.clone();
        if closing.contains(&cursor.instance) {
            return Ok(Some(fault(cursor, b"plugin.original-media-instance-closing")));
        }
        let routed = with_slot(runtime, cursor.instance, cx, |slot, app, cx| {
            if slot.raw_media.terminal_is_empty() { return Ok(Some(fault(cursor.clone(), b"plugin.original-media-unissued"))); }
            let live = app.original_media_live_document();
            Ok(slot.raw_media.page(live.as_ref(), command_page, cx)?.map(CommandIngressStatus::OriginalMediaAck))
        })?;
        return Ok(Some(routed.flatten().unwrap_or_else(|| CommandIngressStatus::Backpressure(cursor))));
    }
    if command_page.is_some() { return Ok(None); }
    let next = runtime.guest_lifetimes.try_borrow_mut().map_err(|_| reactor_close_fault("original media lifetime is busy"))?
        .next_raw_media_poll(closing);
    let Some(instance) = next else { return Ok(None); };
    Ok(with_slot(runtime, instance, cx, |slot, app, cx| {
        let live = app.original_media_live_document();
        if let Some(ack) = slot.raw_media.poll(live.as_ref(), app.original_media_format_closed(), cx)? {
            return Ok(Some(CommandIngressStatus::OriginalMediaAck(ack)));
        }
        Ok(None)
    })?.flatten())
}

/// 🖼️ Pays and consumes only the exact completion control that receives a preview page.
pub fn drive_raw_media_preview_request<PA: PluginApp>(runtime: &PluginRuntime<PA>, events: &mut Option<Event>, cx: &mut StepContext<'_>) -> Result<Option<CommandIngressStatus>, OriginalTurnFailure> {
    let Some(Event::OriginalMediaControl(event)) = events.as_ref() else { return Ok(None); };
    if !matches!(&event.control, OriginalMediaWireControl::Complete { preview: true }) { return Ok(None); }
    let grant = cx.retained_grant();
    let close = raw_control_close(event);
    if grant.maximum_depth == 0 || cx.fuel_remaining() == 0 || !close.fits(grant) { return Ok(None); }
    let mut ack = None;
    cx.with_retained_loan(semio_framework_value::RetainedCloneGrant {
        maximum_items: grant.maximum_items - close.copied_items, maximum_copy_bytes: grant.maximum_copy_bytes - close.copied_bytes,
        maximum_release_bytes: grant.maximum_release_bytes - close.released_bytes, ..grant
    }, |cx| cx.with_original_work_loan(cx.fuel_remaining() - 1, u64::MAX, |cx| {
        ack = with_slot(runtime, event.loan.instance_id, cx, |slot, app, cx| {
            let live = app.original_media_live_document();
            slot.raw_media.preview_control(event, live.as_ref(), cx)
        })?.flatten();
        Ok(())
    }))?;
    if let Some(ack) = ack {
        cx.consume_retained(close)?;
        cx.consume_fuel(1);
        events.take();
        return Ok(Some(CommandIngressStatus::OriginalMediaAck(ack)));
    }
    Ok(None)
}

/// 🎛️ Drives one paid picker mount or return while the actor retains its real command Source.
pub async fn drive_raw_media_format<PA: PluginApp>(
    runtime: &PluginRuntime<PA>, closing: &[u32], priority: Option<u32>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    let instance = {
        let mut lifetimes = runtime.guest_lifetimes.try_borrow_mut()
            .map_err(|_| reactor_close_fault("Original picker lifetime is busy"))?;
        let preferred = priority.filter(|id| lifetimes.get_mut(*id).is_some_and(|slot| slot.raw_media.picker.receipt_due()));
        preferred.or_else(|| lifetimes.next_raw_media_poll(&[]))
    };
    let Some(instance) = instance else { return Ok(false); };
    let key = runtime.live_instance_key(instance)?;
    let instances = runtime.instances.try_borrow()
        .map_err(|_| reactor_close_fault("Original picker registry is busy"))?;
    let cell = instances.get(instance).ok_or_else(|| reactor_close_fault("Original picker instance is absent"))?;
    let mut active = match cell.instance.try_lock() {
        Ok(value) => value,
        Err(std::sync::TryLockError::WouldBlock) => return Ok(true),
        Err(std::sync::TryLockError::Poisoned(_)) => return Err(reactor_close_fault("Original picker instance is poisoned").into()),
    };
    let mut lifetimes = runtime.guest_lifetimes.try_borrow_mut()
        .map_err(|_| reactor_close_fault("Original picker lifetime is busy"))?;
    let slot = lifetimes.get_mut(instance).ok_or_else(|| reactor_close_fault("Original picker lifetime is absent"))?;
    if !slot.admit_command_origin(key, cx)? { return Ok(true); }
    if closing.contains(&instance) && !slot.raw_media.picker.request_supersession(cx)? { return Ok(true); }
    let mounted = &mut *active;
    mounted.app.advance_original_media_format(&mut slot.raw_media.picker, identity, mounted.surface_contexts.view(), cx).await?;
    Ok(slot.raw_media.picker.receipt_due())
}

fn raw_control_close(event: &OriginalMediaControlEvent) -> RetainedCloneProgress {
    let loan = &event.loan;
    let release = loan.operation_id.capacity() + loan.generation.capacity() +
        loan.document_id.capacity() + loan.base_revision.capacity() + match &event.control {
            OriginalMediaWireControl::Begin { name, media_type } => name.capacity() + media_type.capacity(),
            OriginalMediaWireControl::Complete { .. } | OriginalMediaWireControl::Cancel | OriginalMediaWireControl::CustodyPage | OriginalMediaWireControl::CustodyAck(_) => 0,
        };
    RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Event>>(),
        released_bytes: release, ..Default::default() }
}

fn control<PA: PluginApp>(
    runtime: &PluginRuntime<PA>, event: &OriginalMediaControlEvent, closing: &[u32], cx: &mut StepContext<'_>,
) -> Result<Option<CommandIngressStatus>, OriginalTurnFailure> {
    let instance = event.loan.instance_id;
    if closing.contains(&instance) {
        return Ok(None);
    }
    Ok(with_slot(runtime, instance, cx, |slot, app, cx| {
        app.observe_original_media_commit(&mut slot.raw_media.picker, cx)?;
        let live = app.original_media_live_document();
        Ok(slot.raw_media.control(event, live.as_ref(), cx)?.map(CommandIngressStatus::OriginalMediaAck))
    })?.flatten())
}

fn with_slot<PA: PluginApp, R>(
    runtime: &PluginRuntime<PA>, instance: u32, cx: &mut StepContext<'_>,
    step: impl FnOnce(&mut semio_plugin_reactor_lifecycle::instance_lifetime::NativeLifetimeSlot<PA>, &mut PA, &mut StepContext<'_>) -> Result<R, OriginalTurnFailure>,
) -> Result<Option<R>, OriginalTurnFailure> {
    let key = runtime.live_instance_key(instance)?;
    let instances = runtime.instances.try_borrow().map_err(|_| reactor_close_fault("original media instance registry is busy"))?;
    let cell = instances.get(instance).ok_or_else(|| reactor_close_fault("original media instance is missing"))?;
    let mut active = match cell.instance.try_lock() {
        Ok(value) => value,
        Err(std::sync::TryLockError::WouldBlock) => return Ok(None),
        Err(std::sync::TryLockError::Poisoned(_)) => return Err(reactor_close_fault("original media app is poisoned").into()),
    };
    let mut lifetimes = runtime.guest_lifetimes.try_borrow_mut().map_err(|_| reactor_close_fault("original media lifetime is busy"))?;
    let slot = lifetimes.get_mut(instance).ok_or_else(|| reactor_close_fault("original media lifetime is missing"))?;
    if !slot.admit_command_origin(key, cx)? { return Ok(None); }
    step(slot, &mut active.app, cx).map(Some)
}

fn fault(cursor: CommandPageCursor, fault: &[u8]) -> CommandIngressStatus {
    CommandIngressStatus::Fault { cursor, fault: fault.to_vec() }
}

fn reactor_close_fault(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, message)
}
