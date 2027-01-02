//! 🎞️ Media commands: media import, export submission, poll, cancel and fingerprint of one plugin exchange. See [`super`].

use super::*;

/// 🎙️ Imports a media port payload; a whole document answers its stepped archive load, and the import answers `false` while it stays pending for its next funded turn.
pub(super) async fn arm_media_in<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    cx: &mut semio_framework_job::StepContext<'_>,
    frames: &mut Vec<protocol::AppFrame>,
    flags: &mut ExchangeFlags,
    command: &mut protocol::AppCommand,
    media_descriptor: &semio_plugin_decl_app::MediaArtifactDescriptor,
    archive: &mut Option<protocol::DocumentArchivePack>,
    admission: &mut semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission,
) -> Result<bool, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::MediaIn { seq, port, descriptor, data } = command else { unreachable!("arm_media_in is dispatched only for its own command") };
    let seq=*seq;
    assert!(descriptor.is_empty(),"original descriptor bytes must be donated before media dispatch");
    match plugin_consume_media(runtime, instance_id, seq, &port, media_descriptor, data, archive, admission, cx).await? {
        MediaImport::Applied => {
            flags.mutated = true;
            frames.push(protocol::AppFrame::Done { in_reply_to: seq });
            Ok(true)
        }
        MediaImport::Loading(status) => {
            frames.push(protocol::AppFrame::DocumentArchiveLoad { in_reply_to: seq, status });
            Ok(true)
        }
        MediaImport::Refused(fault) => {
            push_app_fault(frames, Some(seq), fault).await;
            Ok(true)
        }
        MediaImport::Pending => Ok(false),
    }
}

/// 📤️ Answers a submitted media export handle.
pub(super) async fn arm_submit_media_export(
    frames: &mut Vec<protocol::AppFrame>,
    owner: &mut semio_plugin_runtime_ops::ops_ingress::OriginalDecodedPluginCommand,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::SubmitMediaExport { seq, .. } = command else { unreachable!("arm_submit_media_export is dispatched only for its own command") };
    let seq=*seq;
    let handle=owner.take_media_submission().expect("original media submission is complete before command donation");
    frames.push(protocol::AppFrame::MediaExportSubmitted{in_reply_to:seq,handle:media_export_handle_into_wire(handle)});
    Ok(())
}

/// ⏳️ Answers the poll status of a media export.
pub(super) async fn arm_poll_media_export(
    frames: &mut Vec<protocol::AppFrame>,
    owner: &mut semio_plugin_runtime_ops::ops_ingress::OriginalDecodedPluginCommand,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::PollMediaExport { seq, handle } = command else { unreachable!("arm_poll_media_export is dispatched only for its own command") };
    let seq=*seq;
    let handle = media_export_handle_from_wire(std::mem::take(handle));
    if let Some(status)=owner.take_media_status(){
        let descriptor=semio_plugin_decl_app::MediaArtifactDescriptor{edge_id:None,port_id:Some(status.port),kind_id:None,media_type:Some(status.media_type),wire:semio_framework::MediaWireFormat::Binary{format_kind:status.schema},blob_hash:None};
        frames.push(protocol::AppFrame::MediaExportStatus{in_reply_to:seq,handle:media_export_handle_into_wire(handle),state:protocol::MediaExportStateWire::Complete,applied_progress:status.total_bytes,checkpoint_available:false,mime_type:status.mime_type,total_bytes:status.total_bytes,detail:String::new(),descriptor:encode_wire_serialized(&descriptor)});
    }else{
    match owner.take_media_poll().expect("original media poll is retained before command donation") {
        ArtifactMediaExportPoll::Running { applied_progress, total_bytes, checkpoint_available } => frames.push(protocol::AppFrame::MediaExportStatus {
            in_reply_to: seq,
            handle: media_export_handle_into_wire(handle),
            state: protocol::MediaExportStateWire::Running,
            applied_progress,
            checkpoint_available,
            mime_type: String::new(),
            total_bytes,
            detail: String::new(),
            descriptor: Vec::new(),
        }),
        ArtifactMediaExportPoll::Complete(_) => unreachable!("terminal result donates only to its original download registry before decoded command consumption"),
        ArtifactMediaExportPoll::Cancelled => frames.push(protocol::AppFrame::MediaExportStatus {
            in_reply_to: seq,
            handle: media_export_handle_into_wire(handle),
            state: protocol::MediaExportStateWire::Cancelled,
            applied_progress: 0,
            checkpoint_available: false,
            mime_type: String::new(),
            total_bytes: 0,
            detail: String::new(),
            descriptor: Vec::new(),
        }),
        ArtifactMediaExportPoll::AppRefused(refusal) => push_app_fault(frames, Some(seq), refusal.into_fault()).await,
        ArtifactMediaExportPoll::Failed(detail) => frames.push(protocol::AppFrame::MediaExportStatus {
            in_reply_to: seq,
            handle: media_export_handle_into_wire(handle),
            state: protocol::MediaExportStateWire::Failed,
            applied_progress: 0,
            checkpoint_available: false,
            mime_type: String::new(),
            total_bytes: 0,
            detail,
            descriptor: Vec::new(),
        }),
    }
}
    Ok(())
}

/// ❌️ Cancels a media export.
pub(super) async fn arm_cancel_media_export<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::CancelMediaExport { seq, handle } = command else { unreachable!("arm_cancel_media_export is dispatched only for its own command") };
    let seq=*seq;
    let handle = media_export_handle_from_wire(std::mem::take(handle));
    match plugin_cancel_media_export(runtime, instance_id, &handle).await {
        Ok(()) => frames.push(protocol::AppFrame::Done { in_reply_to: seq }),
        Err(error) => push_app_fault(frames, Some(seq), plugin_internal_fault(error.to_string())).await,
    }
    Ok(())
}

/// 🖐️ Answers the fingerprint of a media port.
pub(super) async fn arm_media_fingerprint<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::MediaFingerprint { seq, port } = command else { unreachable!("arm_media_fingerprint is dispatched only for its own command") };
    let seq=*seq;
    let fingerprint = with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        ::semio_framework_async::poll::resolve_ready(instance.app.media_fingerprint(&port)).map_err(|error| plugin_internal_fault(error.to_string()))
    });
    match fingerprint.await {
        Ok(fingerprint) => {
            let value = DslValue::String(fingerprint.0);
            frames.push(protocol::AppFrame::MediaFingerprint { in_reply_to: seq, port: std::mem::take(port), fingerprint: encode_wire_serialized(&value) });
        }
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}
