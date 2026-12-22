//! ⚙️ Config commands: config load and read and the window config load and read of one plugin exchange. See [`super`].

use super::*;

/// 🔧️ Loads the config pack and spr.
pub(super) async fn arm_load_config<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::LoadConfig { seq, pack, spr } = command else { unreachable!("arm_load_config is dispatched only for its own command") };
    let seq=*seq;
    let applied = with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        ::semio_framework_async::poll::resolve_ready(instance.app.load_config_pack(&store::os_store::serialization::ArtifactPackFiles { pack: std::mem::take(pack), spr: std::mem::take(spr), ops: String::new() }))
    });
    match applied.await {
        Ok(()) => frames.push(protocol::AppFrame::Done { in_reply_to: seq }),
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}

/// 📖️ Reads the config pack, spr and ops.
pub(super) async fn arm_read_config<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::ReadConfig { seq } = command else { unreachable!("arm_read_config is dispatched only for its own command") };
    let seq=*seq;
    let read = with_instances_mut(runtime, |list| {
        let instance = find_instance(list, instance_id)?;
        ::semio_framework_async::poll::resolve_ready(instance.app.config_pack())
    });
    match read.await {
        Ok(files) => frames.push(protocol::AppFrame::Config { in_reply_to: seq, pack: files.pack, spr: files.spr, ops: files.ops }),
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}

/// 📝️ Reads the draft pack, spr and ops.
pub(super) async fn arm_read_draft<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::ReadDraft { seq } = command else { unreachable!("arm_read_draft is dispatched only for its own command") };
    let seq=*seq;
    let read = with_instances_mut(runtime, |list| {
        let instance = find_instance(list, instance_id)?;
        ::semio_framework_async::poll::resolve_ready(instance.app.draft_pack())
    });
    match read.await {
        Ok(files) => frames.push(protocol::AppFrame::Draft { in_reply_to: seq, pack: files.pack, spr: files.spr, ops: files.ops }),
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}

/// 🔎️ Reads decoded app state for one `ReadState` query.
pub(super) async fn arm_read_state<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::ReadState { seq, query } = command else { unreachable!("arm_read_state is dispatched only for its own command") };
    let seq = *seq;
    let query = std::mem::take(query);
    let read = with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        ::semio_framework_async::poll::resolve_ready(instance.app.read_state(&query))
    });
    match read.await {
        Ok(state) => frames.push(protocol::AppFrame::State { in_reply_to: seq, state }),
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}

/// 🪟️ Loads one window config pack entry.
pub(super) async fn arm_load_window_config<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::LoadWindowConfig { seq, entry } = command else { unreachable!("arm_load_window_config is dispatched only for its own command") };
    let seq=*seq;
    if !entry.window_id.is_empty()||!entry.window_kind_id.is_empty()||!entry.envelope_pack.is_empty(){return Err(plugin_internal_fault("original native Window input remains before completed command dispatch").into())}
    frames.push(protocol::AppFrame::Done { in_reply_to: seq });
    Ok(())
}

/// 🗂️ Reads every window config pack entry.
pub(super) async fn arm_read_window_configs<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<(), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let protocol::AppCommand::ReadWindowConfigs { seq } = command else { unreachable!("arm_read_window_configs is dispatched only for its own command") };
    let seq=*seq;
    let read = with_instances_mut(runtime, |list| {
        let instance = find_instance(list, instance_id)?;
        ::semio_framework_async::poll::resolve_ready(instance.app.window_config_packs())
    });
    match read.await {
        Ok(packs) => {
            let mut entries = Vec::with_capacity(packs.len());
            for pack in packs {
                entries.push(protocol::WindowConfigPackEntry { window_id: pack.window_id, window_kind_id: pack.window_kind_id, envelope_pack: match pack.source {semio_plugin_window_config::WindowConfigPackSource::Pair(files)=>store::os_store::serialization::encode_document_pack_bytes(&files.pack,&files.spr).await,semio_plugin_window_config::WindowConfigPackSource::Framed(bytes)=>bytes} });
            }
            frames.push(protocol::AppFrame::WindowConfigs { in_reply_to: seq, entries });
        }
        Err(fault) => push_app_fault(frames, Some(seq), fault).await,
    }
    Ok(())
}
