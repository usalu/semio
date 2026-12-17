from pathlib import Path
import difflib, re
ticket = Path(__file__).resolve().parent
solver = (ticket / "check-staged-draw-graph.py").read_text()
scope = {"Path": Path, "re": re, "staged": {}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")], scope)
paths = {
    "decl": Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🦀️.rs").resolve(),
    "active": Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs").resolve(),
    "ladder": Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs").resolve(),
}
original = {p: scope["staged"].get(p, p.read_text()) for p in paths.values()}
updated = dict(original)
def edit(path, old, new, count=1):
    assert updated[path].count(old) == count, (path, old[:100], updated[path].count(old), count)
    updated[path] = updated[path].replace(old, new)
p = paths["decl"]
anchor = "pub use semio_plugin_actor_host::requests::{ActivationLease,ActivationOwner};"
edit(p, anchor, anchor+"\npub use semio_plugin_actor_host::{cold_attachment::ColdArchiveAttachment,cold_authority::ColdPairLoadingLease};")
p = paths["active"]
anchor = "    pub mounted_activation: Option<semio_plugin_decl_app::ActivationLease>,"
edit(p, anchor, anchor+"\n    pub cold_attachment: semio_plugin_decl_app::ColdArchiveAttachment,\n    cold_fault_taken: bool,")
anchor = "            mounted_activation: None,"
edit(p, anchor, anchor+"\n            cold_attachment: semio_plugin_decl_app::ColdArchiveAttachment::empty(),\n            cold_fault_taken: false,")
anchor = "    pub fn status(&self) -> protocol::DocumentArchiveLoadStatus {"
method = """    /// 🧊️ Attaches a cold witness only to the exact resident operation.
    pub fn attach_cold(&mut self, input: &mut Option<semio_plugin_decl_app::ColdPairLoadingLease>, lifetime: semio_framework::kernel::ActorInstanceLifetime, live: Option<semio_framework::kernel::ActorInstanceLifetime>, issuer: &semio_plugin_decl_app::ActivationLease, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.terminal() || self.terminal_target.is_some() { return Err(ValueError::invariant("terminal archive cannot accept a cold witness").into()); }
        let resident = self.mounted_activation.as_ref().ok_or_else(|| ValueError::invariant("archive has no resident activation"))?;
        if !resident.matches(issuer) || input.as_ref().and_then(|lease| lease.operation(lifetime, live, cx)) != Some(self.operation) {
            return Err(ValueError::invariant("cold archive attachment authority mismatch").into());
        }
        if !self.bind_blob_source(issuer, cx)? { return Ok(false); }
        let resident = self.mounted_activation.as_ref().ok_or_else(|| ValueError::invariant("archive has no resident activation"))?;
        self.cold_attachment.attach(input, self.operation, lifetime, live, resident, issuer, cx)
    }
"""
edit(p, anchor, method+anchor)
anchor = "    pub fn status_with_decoded(&self, live_decoded: u64) -> protocol::DocumentArchiveLoadStatus {"
methods = """    /// 🔎️ Borrows an exact terminal fault under its original Source.
    pub fn borrow_cold_terminal_fault<'a>(&'a self, operation: u64, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<&'a [u8]>, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.operation != operation || !self.terminal() || !self.inputs_are_empty() || self.cold_fault_taken || self.blob_source.is_none_or(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("cold archive fault borrow requires its exact terminal operation and original Source").into());
        }
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 { return Ok(None); }
        cx.consume_fuel(1);
        Ok(Some(&self.fault))
    }

    /// 📤️ Moves an exact terminal fault to its original Source without cloning its bytes.
    pub fn take_cold_terminal_fault(&mut self, operation: u64, output: &mut Option<Vec<u8>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.operation != operation || !self.terminal() || !self.inputs_are_empty() || self.cold_fault_taken || self.blob_source.is_none_or(|binding| !binding.matches(cx)) || output.is_some() {
            return Err(ValueError::invariant("cold archive fault transfer requires its exact terminal operation and original Source").into());
        }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Vec<u8>>() + std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<bool>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        *output = Some(std::mem::take(&mut self.fault));
        self.cold_fault_taken = true;
        Ok(true)
    }

"""
edit(p, anchor, methods+anchor)
anchor = "self.blob_emitter.is_none() && self.replacement.is_none()"
edit(p, anchor, "self.blob_emitter.is_none() && self.cold_attachment.is_empty() && self.replacement.is_none()")
anchor = "                    && self.blob_emitter.is_none()"
edit(p, anchor, anchor+"\n                    && self.cold_attachment.is_empty()")
p = paths["ladder"]
anchor = "        if active.blob_emitter.is_some() && (active.terminal_target.is_some() || closing) {"
edit(p, anchor, "        if !active.cold_attachment.is_empty() && (active.terminal_target.is_some() || closing) { return Ok(item); }\n"+anchor)
anchor = "        if !active.roster_terminal() {\n            return Ok(PluginLifecycleStep::Progress(cx.with_original_retirement(|cx| active.retire_roster(cx))?));\n        }"
insert = """        if !active.cold_attachment.is_empty() {
            let before = cx.retained_progress();
            let resident = active.mounted_activation.as_ref().ok_or_else(|| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "cold archive activation is absent during retirement"))?;
            cx.with_original_retirement(|cx| active.cold_attachment.close(resident, cx))?;
            return Ok(PluginLifecycleStep::Progress(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?));
        }
"""
edit(p, anchor, insert+anchor)
root = Path.cwd().resolve()
patch = "".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True), updated[p].splitlines(keepends=True), fromfile="a/"+str(p.relative_to(root)), tofile="b/"+str(p.relative_to(root)))) for p in paths.values())
(ticket / "cold-archive-active.DRAFT.patch").write_text(patch)
print("Cold archive attachment and original-source retirement staged.")
