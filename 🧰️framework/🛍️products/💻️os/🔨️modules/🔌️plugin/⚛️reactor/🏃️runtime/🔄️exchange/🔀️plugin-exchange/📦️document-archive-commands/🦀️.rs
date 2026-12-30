//! 📦️ Document archive commands: archive load, merge, poll, cancel, acknowledge and the identity and archive reads of one plugin exchange. See [`super`].

use super::*;

/// 📥️ Starts loading a document archive.
pub(super) async fn arm_load_document_archive<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
    parent: Option<&mut protocol::channel::archive_ingress::DocumentArchiveParentPages>,
    admission:&mut semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission,
    cx:&mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let (seq, archive, mode) = match command {
        protocol::AppCommand::LoadDocumentArchive { seq, archive } => (*seq, archive, 0),
        protocol::AppCommand::CopyDocumentArchive { seq, archive } => (*seq, archive, 1),
        protocol::AppCommand::InspectDocumentArchive { seq, archive } => (*seq, archive, 2),
        _ => unreachable!("archive loading is dispatched only for its own commands"),
    };
    let parent_bytes = parent.as_ref().map_or(archive.parent_pack.len() + archive.parent_spr.len(), |pages| pages.pack.len() + pages.spr.len());
    protocol::record_document_archive_extent(archive.members.iter().fold(parent_bytes, |total, member| total.saturating_add(member.envelope_pack.len())));
    let admitted = with_instances_original_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        let admitted = if mode == 2 {
            instance.app.begin_document_archive_inspection(seq, archive, parent, admission, cx)?
        } else if mode == 1 {
            instance.app.begin_document_archive_copy(seq, archive, parent, admission, cx)?
        } else {
            match parent {
                Some(pages) => instance.app.begin_command_document_archive_load(seq, archive, pages, admission, cx)?,
                None => instance.app.begin_document_archive_load(seq, archive, admission, cx)?,
            }
        };
        if admitted { instance.cell.pending_effects.retain(); }
        Ok(admitted)
    }).await?;
    if admitted{frames.push(protocol::AppFrame::Done{in_reply_to:seq});}Ok(admitted)
}

/// 🧩️ Starts merging a document archive.
pub(super) async fn arm_merge_document_archive<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
    admission:&mut semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission,
    cx:&mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::MergeDocumentArchive { seq, archive } = command else { unreachable!("arm_merge_document_archive is dispatched only for its own command") };
    let seq=*seq;
    let admitted=with_instances_original_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;Ok(instance.app.begin_document_archive_merge(seq,archive,admission,cx)?)}).await?;
    if admitted{frames.push(protocol::AppFrame::Done{in_reply_to:seq});}Ok(admitted)
}

/// 📊️ Polls the progress of an archive load.
pub(super) async fn arm_poll_document_archive_load<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,
    cx: &mut semio_framework_job::StepContext<'_>,
    frames: &mut Vec<protocol::AppFrame>,
    flags: &mut ExchangeFlags,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::PollDocumentArchiveLoad { seq, operation } = command else { unreachable!("arm_poll_document_archive_load is dispatched only for its own command") };
    let seq=*seq;
    let status = with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        drive_self_waking_ready(instance.app.poll_document_archive_load(*operation, identity, cx))
    });
    match status.await {
        Ok(status) => {
            flags.mutated |= status.state == protocol::DocumentArchiveLoadState::Ready;
            frames.push(protocol::AppFrame::DocumentArchiveLoad { in_reply_to: seq, status });
        }
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}

/// 🛑️ Cancels an archive load.
pub(super) async fn arm_cancel_document_archive_load<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::CancelDocumentArchiveLoad { seq, operation } = command else { unreachable!("arm_cancel_document_archive_load is dispatched only for its own command") };
    let seq=*seq;
    let cancelled = with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        instance.app.cancel_document_archive_load(*operation)
    });
    match cancelled.await {
        Ok(()) => frames.push(protocol::AppFrame::Done { in_reply_to: seq }),
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}

/// ✅️ Acknowledges a finished archive load.
pub(super) async fn arm_acknowledge_document_archive_load<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::AcknowledgeDocumentArchiveLoad { seq, operation } = command else { unreachable!("arm_acknowledge_document_archive_load is dispatched only for its own command") };
    let seq=*seq;
    let acknowledged = with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        instance.app.acknowledge_document_archive_load(*operation)
    });
    match acknowledged.await {
        Ok(()) => frames.push(protocol::AppFrame::Done { in_reply_to: seq }),
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}

/// 🪪️ Reads the document identity.
pub(super) async fn arm_read_document_identity<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::ReadDocumentIdentity { seq } = command else { unreachable!("arm_read_document_identity is dispatched only for its own command") };
    let seq=*seq;
    let read = with_instances_mut(runtime, |list| {
        let instance = find_instance(list, instance_id)?;
        let parent_document_id = instance.app.document_identity();
        let base_revision = if parent_document_id.is_some() { instance.app.document_base_revision()? } else { 0 };
        Ok(protocol::AppDocumentIdentity { app_instance_id: instance_id, parent_document_id, base_revision })
    });
    match read.await {
        Ok(identity) => frames.push(protocol::AppFrame::DocumentIdentity { in_reply_to: seq, identity }),
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}

/// 🗄️ Reads the document archive.
pub(super) async fn arm_read_document_archive<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::ReadDocumentArchive { seq } = command else { unreachable!("arm_read_document_archive is dispatched only for its own command") };
    let seq=*seq;
    let read = with_instances_mut(runtime, |list| {
        let instance = find_instance(list, instance_id)?;
        ::semio_framework_async::poll::resolve_ready(instance.app.document_archive())
    });
    match read.await {
        Ok(archive) => {
            protocol::record_document_archive_extent(archive.members.iter().fold(archive.parent_pack.len() + archive.parent_spr.len(), |total, member| total.saturating_add(member.envelope_pack.len())));
            frames.push(protocol::AppFrame::DocumentArchive { in_reply_to: seq, archive })
        }
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}
