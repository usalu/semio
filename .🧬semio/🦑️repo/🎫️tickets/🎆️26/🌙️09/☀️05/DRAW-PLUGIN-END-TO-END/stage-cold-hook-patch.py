from pathlib import Path
import difflib,re
ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text()
scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
paths={
 "trait":Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs").resolve(),
 "impl":Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs").resolve(),
 "ops":Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs").resolve(),
}
original={p:scope["staged"].get(p,p.read_text()) for p in paths.values()}
updated=dict(original)
def edit(p,a,b):
 assert updated[p].count(a)==1,(p,a[:80],updated[p].count(a))
 updated[p]=updated[p].replace(a,b)
p=paths["trait"]
anchor="    /// 🔀️ Admits a read-back of the document this program already shows as a MERGE"
method="""    /// 🧊️ Attaches a cold-pair witness to one exact admitted archive operation.
    fn attach_cold_archive(&mut self, _operation: u64, _lifetime: semio_framework::kernel::ActorInstanceLifetime, _live: Option<semio_framework::kernel::ActorInstanceLifetime>, _issuer: &semio_plugin_decl_app::ActivationLease, _witness: &mut Option<semio_plugin_decl_app::ColdPairLoadingLease>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(document_load_fault(DOCUMENT_LOAD_UNAVAILABLE_CODE, "cold archive witness is unavailable for this app").into())
    }
"""
edit(p,anchor,method+anchor)
p=paths["impl"]
anchor="    fn begin_document_archive_merge(&mut self,operation:u64,"
method="""    fn attach_cold_archive(&mut self, operation: u64, lifetime: semio_framework::kernel::ActorInstanceLifetime, live: Option<semio_framework::kernel::ActorInstanceLifetime>, issuer: &semio_plugin_decl_app::ActivationLease, witness: &mut Option<semio_plugin_decl_app::ColdPairLoadingLease>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let active = self.ingest.document_archive_loads.get_mut(operation).ok_or_else(|| plugin_sdk_fault("cold archive operation is absent"))?;
        active.attach_cold(witness, lifetime, live, issuer, cx)
    }
"""
edit(p,anchor,method+anchor)
p=paths["ops"]
anchor="/// 🔔️ Signals paid live archive maintenance so status queries can observe it independently."
method="""/// 🧊️ Attaches a paid cold witness through the exact resident runtime cell.
pub fn plugin_attach_cold_archive<PA: PluginApp>(runtime: &PluginRuntime<PA>, lifetime: semio_framework::kernel::ActorInstanceLifetime, live: Option<semio_framework::kernel::ActorInstanceLifetime>, operation: u64, witness: &mut Option<semio_plugin_decl_app::ColdPairLoadingLease>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    if live != Some(lifetime) { return Err(plugin_internal_fault("cold archive activation is no longer live").into()); }
    let instances = runtime.instances.try_borrow_mut().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let cell = instances.get(lifetime.instance_id).ok_or_else(|| plugin_internal_fault("cold archive resident instance is absent"))?;
    cx.original_source_parent()?;
    let progress = semio_framework_value::RetainedCloneProgress { copied_items: 2, copied_bytes: 2 * std::mem::size_of::<semio_plugin_decl_app::ActivationLease>(), ..Default::default() };
    if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
    cx.consume_retained(progress)?;
    cx.consume_fuel(1);
    let activation = cell.activation_lease();
    let mut instance = find_instance(&instances, lifetime.instance_id)?;
    instance.app.attach_cold_archive(operation, lifetime, live, &activation, witness, cx)
}
"""
edit(p,anchor,method+anchor)
root=Path.cwd().resolve()
patch="".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True),updated[p].splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root)))) for p in paths.values())
(ticket/"cold-archive-hook.DRAFT.patch").write_text(patch)
print("Cold witness runtime attachment hook staged.")
