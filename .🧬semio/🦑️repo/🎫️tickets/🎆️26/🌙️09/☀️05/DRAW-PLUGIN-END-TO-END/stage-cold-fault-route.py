from pathlib import Path
import difflib,re
root=Path.cwd().resolve(); ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-poll-sync.DRAFT.patch"):
 scope["changed_files"]((ticket/name).read_text())
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
paths={"active":base/"🗃️document/🗄️document-archive-load/🦀️.rs","envelope":base/"🧵️instance/📄️docs/🦠️envelope/📥️staging/🦠️envelope-jobs/🦀️.rs","app":base/"⚛️reactor/🔌️app/🦀️.rs","impl":base/"🧵️instance/🔌️plugin-app-impl/🦀️.rs","ops":base/"⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs","exchange":base/"⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🦀️.rs"}
paths={k:(root/p).resolve() for k,p in paths.items()}; original={p:scope["staged"].get(p,p.read_text()) for p in paths.values()};updated=dict(original)
def edit(k,a,b):
 p=paths[k];assert updated[p].count(a)==1,(k,a[:120],updated[p].count(a));updated[p]=updated[p].replace(a,b)
edit("active","    pub fn status_with_decoded(&self, live_decoded: u64) -> protocol::DocumentArchiveLoadStatus {", """    pub fn status_with_decoded(&self, live_decoded: u64) -> protocol::DocumentArchiveLoadStatus {
        self.status_with_decoded_scoped(live_decoded, true)
    }

    /// 📊️ Reports progress while optionally retaining fault custody in this owner.
    pub fn status_with_decoded_scoped(&self, live_decoded: u64, include_fault: bool) -> protocol::DocumentArchiveLoadStatus {""")
edit("active","fault: reported_fault(self.state, &self.fault)","fault: if include_fault { reported_fault(self.state, &self.fault) } else { Vec::new() }")
a="    pub fn status_with_decoded_scoped(&self, live_decoded: u64, include_fault: bool) -> protocol::DocumentArchiveLoadStatus {"
b="""    /// 🪹️ Observes whether an uninstalled cold cancellation owns no terminal fault allocation.
    pub fn cold_unbound_terminal_empty(&self) -> bool { self.terminal() && self.inputs_are_empty() && self.fault.capacity()==0 }

"""+a
edit("active",a,b)
edit("envelope","""        let load = self.document_archive_loads.get(operation)?;
        let live = load.replacement""","""        self.document_archive_status_scoped(operation, true)
    }

    /// 📊️ Reports progress without cloning a retained fault when requested.
    pub fn document_archive_status_scoped(&self, operation: u64, include_fault: bool) -> Option<protocol::DocumentArchiveLoadStatus> {
        let load = self.document_archive_loads.get(operation)?;
        let live = load.replacement""")
edit("envelope","Some(load.status_with_decoded(live))","Some(load.status_with_decoded_scoped(live, include_fault))")
anchor="    /// 🛑️ Requests cancellation without releasing the retained archive owner."
method="""    /// 📊️ Polls while retaining terminal fault bytes for a paid transfer.
    async fn poll_document_archive_load_cold(&mut self, operation: u64, _identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {
        Err(document_load_fault(DOCUMENT_LOAD_UNAVAILABLE_CODE, format!("cold recursive document archive operation {operation} is unavailable for this app")))
    }
"""
edit("app",anchor,method+anchor)
a="""    async fn poll_document_archive_load(&mut self, operation: u64, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {
        if self.ingest.document_archive_loads.get(operation)"""
b="""    async fn poll_document_archive_load(&mut self, operation: u64, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {
        self.poll_document_archive_load_scoped(operation, identity, cx, true).await
    }

    async fn poll_document_archive_load_cold(&mut self, operation: u64, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {
        self.poll_document_archive_load_scoped(operation, identity, cx, false).await
    }

    async fn poll_document_archive_load_scoped(&mut self, operation: u64, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>, include_fault: bool) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {
        if self.ingest.document_archive_loads.get(operation)"""
# The shared implementation is a private trait hook because this is a trait impl.
edit("impl",a,b)
anchor="    /// 📊️ Polls while retaining terminal fault bytes for a paid transfer."
method="""    /// 📊️ Implements a scoped poll for the resident archive owner.
    async fn poll_document_archive_load_scoped(&mut self, operation: u64, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>, include_fault: bool) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {
        if !include_fault { return Err(document_load_fault(DOCUMENT_LOAD_UNAVAILABLE_CODE, "cold scoped archive status is unavailable")); }
        self.poll_document_archive_load(operation, identity, cx).await
    }
"""
edit("app",anchor,method+anchor)
edit("impl","app.ingest.document_archive_status(operation).ok_or_else", "app.ingest.document_archive_status_scoped(operation, include_fault).ok_or_else")
edit("ops","plugin_poll_document_archive_load_now(runtime, instance_id, operation, identity, cx)","plugin_poll_document_archive_load_now(runtime, instance_id, operation, identity, cx, true)")
a="cx: &mut semio_framework_job::StepContext<'_>) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {\n    let list = runtime.instances"
b="cx: &mut semio_framework_job::StepContext<'_>, include_fault: bool) -> Result<protocol::DocumentArchiveLoadStatus, Fault> {\n    let list = runtime.instances"
edit("ops",a,b)
edit("ops","drive_self_waking_ready(instance.app.poll_document_archive_load(operation, identity, cx))", "if include_fault { drive_self_waking_ready(instance.app.poll_document_archive_load(operation, identity, cx)) } else { drive_self_waking_ready(instance.app.poll_document_archive_load_cold(operation, identity, cx)) }")
anchor="    /// 📨️ Releases one terminal archive operation after the caller consumed its status."
method="""    /// 🪹️ Borrows the empty terminal fact without installing a cold Source binding.
    fn cold_unbound_terminal_empty(&self, _operation: u64, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> {
        Err(document_load_fault(DOCUMENT_LOAD_UNAVAILABLE_CODE, "cold terminal observation is unavailable").into())
    }
"""
edit("app",anchor,method+anchor)
method="""    /// 📤️ Transfers a terminal cold fault under the exact original Source.
    fn take_cold_archive_fault(&mut self, _operation: u64, _output: &mut Option<Vec<u8>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(document_load_fault(DOCUMENT_LOAD_UNAVAILABLE_CODE, "cold archive fault transfer is unavailable").into())
    }
"""
edit("app",anchor,method+anchor)
anchor="    fn acknowledge_document_archive_load(&mut self, operation: u64) -> Result<(), Fault>"
method="""    fn cold_unbound_terminal_empty(&self, operation: u64, cx: &mut StepContext<'_>) -> Result<Option<bool>, OriginalTurnFailure> {
        cx.original_source_parent()?;
        let active=self.ingest.document_archive_loads.get(operation).ok_or_else(|| plugin_sdk_fault("cold archive operation is absent"))?;
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 { return Ok(None); }
        cx.consume_fuel(1);Ok(Some(active.cold_unbound_terminal_empty()))
    }

"""
edit("impl",anchor,method+anchor)
method="""    fn take_cold_archive_fault(&mut self, operation: u64, output: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let active = self.ingest.document_archive_loads.get_mut(operation).ok_or_else(|| plugin_sdk_fault("cold archive operation is absent"))?;
        active.take_cold_terminal_fault(operation, output, cx)
    }

"""
edit("impl",anchor,method+anchor)
anchor="/// 🛑️ Requests the cancellation of one running whole-document archive load"
method="""/// 🪹️ Observes an uninstalled cold terminal without changing its Active owner.
pub fn plugin_cold_unbound_terminal_empty<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, operation: u64, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> {
    let list=runtime.instances.try_borrow_mut().map_err(|_|plugin_internal_fault("runtime instance authority is busy"))?;
    let instance=find_instance(&list,instance_id)?;
    instance.app.cold_unbound_terminal_empty(operation,cx)
}
"""
edit("ops",anchor,method+anchor)
method="""/// 📤️ Transfers a cold terminal fault from the exact resident owner.
pub fn plugin_take_cold_archive_fault<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, operation: u64, output: &mut Option<Vec<u8>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    let list = runtime.instances.try_borrow_mut().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let mut instance = find_instance(&list, instance_id)?;
    instance.app.take_cold_archive_fault(operation, output, cx)
}
"""
edit("ops",anchor,method+anchor)
patch="".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True),updated[p].splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root)))) for p in paths.values())
(ticket/"cold-fault-route.DRAFT.patch").write_text(patch)
print("Cold no-clone status and terminal transfer staged.")
