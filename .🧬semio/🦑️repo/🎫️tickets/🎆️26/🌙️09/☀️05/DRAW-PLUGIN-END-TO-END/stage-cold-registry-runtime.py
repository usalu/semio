from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch","cold-registry-pin.INCOMPLETE.patch","cold-registry-real-slot.INCOMPLETE.patch"):
 scope["changed_files"]((ticket/name).read_text())
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
paths=[base/"⚛️reactor/🔌️app/🦀️.rs",base/"🧵️instance/🔌️plugin-app-impl/🦀️.rs",base/"⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs"]
original={p:scope["staged"].get(p,p.read_text()) for p in paths};modified=dict(original)
def edit(p,a,b):
 assert modified[p].count(a)==1,(str(p),a[:120],modified[p].count(a));modified[p]=modified[p].replace(a,b)
app,implementation,ops=paths
a='    fn begin_document_archive_merge(&mut self, _operation:u64, _archive:&mut protocol::DocumentArchivePack, _admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission, _cx:&mut semio_framework_job::StepContext<\'_>) -> Result<bool,semio_framework_job::OriginalTurnFailure> {'
b="""    /// 🧊️ Admits a cold archive together with its original registry identity.
    fn begin_cold_archive(&mut self, _operation:u64, _archive:&mut protocol::DocumentArchivePack, _admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission, _seal:&mut Option<semio_plugin_decl_app::InstalledSeal>, _cx:&mut semio_framework_job::StepContext<'_>) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        Err(document_load_fault(DOCUMENT_LOAD_UNAVAILABLE_CODE, "cold archive admission is unavailable").into())
    }
"""
edit(app,a,b+a)
a='    fn begin_document_archive_merge(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,cx:&mut StepContext<\'_>)->Result<bool,OriginalTurnFailure>{self.members_ctx().begin_document_archive_load(operation,archive,admission,true,cx)}'
b="""    fn begin_cold_archive(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,admission:&mut semio_plugin_document_media::OriginalDocumentArchiveAdmission,seal:&mut Option<semio_plugin_decl_app::InstalledSeal>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !admission.completed() && seal.is_none() { return Err(plugin_sdk_fault("cold archive admission requires its registry seal").into()); }
        self.members_ctx().begin_document_archive_load_with_seal(operation,archive,admission,false,seal,cx)
    }
"""
edit(implementation,a,b+a)
a='/// 🔔️ Signals paid live archive maintenance so status queries can observe it independently.'
b="""/// 🧊️ Runs one cold admission under the exact runtime resident activation.
pub fn plugin_with_cold_resident<PA:PluginApp>(runtime:&PluginRuntime<PA>,lifetime:semio_framework::kernel::ActorInstanceLifetime,live:Option<semio_framework::kernel::ActorInstanceLifetime>,cx:&mut semio_framework_job::StepContext<'_>,run:impl FnOnce(&mut PA,&semio_plugin_decl_app::ActivationLease,&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
    if live!=Some(lifetime){return Err(plugin_internal_fault("cold admission activation is no longer live").into())}
    cx.original_source_parent()?;
    let progress=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<semio_plugin_decl_app::ActivationLease>(),..Default::default()};
    if cx.should_yield()||cx.fuel_remaining()==0||!progress.fits(cx.retained_grant()){return Ok(None)}
    let cell=runtime_instance_cell(runtime,lifetime.instance_id)?;
    let mut instance=cell.host_instance().ok_or_else(||plugin_internal_fault("cold admission requires its exact available resident"))?;
    cx.consume_retained(progress)?;cx.consume_fuel(1);
    let activation=cell.activation_lease();
    let result=run(&mut instance.app,&activation,cx)?;
    cell.note_instance_progress(semio_plugin_reactor_lifecycle::life_app_cell::InstanceProgressOwner::ArchiveLoadAdmission);
    if result { cell.pending_effects.retain(); }
    Ok(Some(result))
}
"""
edit(ops,a,b+a)
patch="".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True),modified[p].splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root)))) for p in paths)
(ticket/"cold-registry-runtime.INCOMPLETE.patch").write_text(patch)
print("Staged resident-scoped cold admission dispatch; issuing turn and retirement not connected.")
