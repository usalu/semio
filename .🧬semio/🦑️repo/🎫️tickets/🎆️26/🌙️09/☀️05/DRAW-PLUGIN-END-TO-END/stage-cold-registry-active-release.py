from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch","cold-registry-pin.INCOMPLETE.patch","cold-registry-real-slot.INCOMPLETE.patch","cold-registry-unadmitted-close.DRAFT.patch","cold-registry-active-proof.INCOMPLETE.patch"):
 scope["changed_files"]((ticket/name).read_text())
p=(root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs").resolve();old=scope["staged"][p];new=old
start=new.index("    pub fn release_cold_admission_seal(");end=new.index("\n    }",start)+len("\n    }")
method="""    pub fn release_cold_admission_seal(&mut self, proof: &semio_plugin_decl_app::ScopedTransfer<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(seal) = self.cold_admission_seal.as_ref() else { return Ok(true); };
        let resident = self.mounted_activation.as_ref().ok_or_else(|| ValueError::invariant("cold seal resident is absent"))?;
        if !self.terminal() || !self.inputs_are_empty() || !seal.accepts(proof, resident, self.operation, cx) {
            return Err(ValueError::invariant("cold seal release requires its exact terminal admission and registry proof").into());
        }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<semio_plugin_decl_app::InstalledSeal>>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        if !self.cold_admission_seal.as_mut().expect("checked installed seal").close(cx)? { return Ok(false); }
        self.cold_admission_seal = None; Ok(true)
    }"""
new=new[:start]+method+new[end:]
patch="".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root))))
(ticket/"cold-registry-active-release.INCOMPLETE.patch").write_text(patch)
print("Staged proof-bound Active seal retirement; driver and ACK not wired.")
