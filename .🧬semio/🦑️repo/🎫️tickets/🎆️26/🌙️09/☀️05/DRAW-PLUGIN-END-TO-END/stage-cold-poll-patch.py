from pathlib import Path
import difflib
root=Path.cwd().resolve()
ticket=Path(__file__).resolve().parent
path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs")
old=(root/path).read_text()
a="""    with_instances_mut(runtime, |list| {
        let cell = list.get(instance_id).ok_or_else(|| plugin_internal_fault(format!("unknown instance: {instance_id}")))?;
        let mut instance = find_instance(list, instance_id)?;
        cell.note_instance_progress(semio_plugin_reactor_lifecycle::life_app_cell::InstanceProgressOwner::ArchiveLoadPoll);
        drive_self_waking_ready(instance.app.poll_document_archive_load(operation, identity, cx))
    })
    .await
}
/// 🛑️ Requests the cancellation"""
b="""    plugin_poll_document_archive_load_now(runtime, instance_id, operation, identity, cx)
}
/// 📊️ Polls under the caller’s existing original turn without retaining a future.
pub fn plugin_poll_document_archive_load_now<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, operation: u64, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {
    let list = runtime.instances.try_borrow_mut().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let cell = list.get(instance_id).ok_or_else(|| plugin_internal_fault(format!("unknown instance: {instance_id}")))?;
    let mut instance = find_instance(&list, instance_id)?;
    cell.note_instance_progress(semio_plugin_reactor_lifecycle::life_app_cell::InstanceProgressOwner::ArchiveLoadPoll);
    drive_self_waking_ready(instance.app.poll_document_archive_load(operation, identity, cx))
}
/// 🛑️ Requests the cancellation"""
assert old.count(a)==1
new=old.replace(a,b)
a="""    with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        instance.app.acknowledge_document_archive_load(operation)
    })
    .await
}
/// 📡️ One inbound backbone delivery"""
b="""    plugin_acknowledge_document_archive_load_now(runtime, instance_id, operation)
}
/// 📨️ Acknowledges one terminal load under the caller’s existing turn.
pub fn plugin_acknowledge_document_archive_load_now<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, operation: u64) -> Result<(), Fault> {
    let list = runtime.instances.try_borrow_mut().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let mut instance = find_instance(&list, instance_id)?;
    instance.app.acknowledge_document_archive_load(operation)
}
/// 📡️ One inbound backbone delivery"""
assert new.count(a)==1
new=new.replace(a,b)
a="""    with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        instance.app.cancel_document_archive_load(operation)
    })
    .await
}
/// 📨️ Releases one terminal whole-document archive load"""
b="""    plugin_cancel_document_archive_load_now(runtime, instance_id, operation)
}
/// 🛑️ Cancels one exact load under the caller’s existing turn.
pub fn plugin_cancel_document_archive_load_now<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, operation: u64) -> Result<(), Fault> {
    let list = runtime.instances.try_borrow_mut().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let mut instance = find_instance(&list, instance_id)?;
    instance.app.cancel_document_archive_load(operation)
}
/// 📨️ Releases one terminal whole-document archive load"""
assert new.count(a)==1
new=new.replace(a,b)
patch="".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
(ticket/"cold-poll-sync.DRAFT.patch").write_text(patch)
print("Cold poll synchronous seam staged.")
