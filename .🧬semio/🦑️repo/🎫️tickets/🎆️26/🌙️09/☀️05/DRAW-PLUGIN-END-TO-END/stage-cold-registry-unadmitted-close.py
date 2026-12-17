from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch","cold-registry-pin.INCOMPLETE.patch","cold-registry-real-slot.INCOMPLETE.patch"):
 scope["changed_files"]((ticket/name).read_text())
p=(root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair/🦀️.rs").resolve();old=scope["staged"][p];new=old
a="    /// 🌀️ Records one poll's progress reading"
b="""    /// ♻️ Returns a never-installed admission identity on its original Source.
    pub fn close_unadmitted_registry_seal(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.validate_cold_turn(cx)?;
        if self.admitted { return Err(semio_framework_value::ValueError::invariant("admitted seal requires its Active return").into()); }
        if self.cold_seal_issued && self.cold_admission_seal.is_none() {
            return Err(semio_framework_value::ValueError::invariant("transferred seal requires exact Active recovery").into());
        }
        if let Some(seal)=self.cold_admission_seal.as_mut() {
            if !seal.close(cx)? { return Ok(false); }
            let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<Option<semio_plugin_actor_host::registry_seal::InstalledSeal>>()+std::mem::size_of::<bool>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.cold_admission_seal=None;self.cold_seal_issued=false;return Ok(false);
        }
        if !self.cold_registry_seal.close(cx)? { return Ok(false); }
        if self.cold_seal_issued {
            let progress=semio_framework_value::RetainedCloneProgress { copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            cx.consume_retained(progress)?;cx.consume_fuel(1);self.cold_seal_issued=false;
        }
        Ok(true)
    }

"""
assert new.count(a)==1;new=new.replace(a,b+a)
patch="".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root))))
(ticket/"cold-registry-unadmitted-close.DRAFT.patch").write_text(patch)
print("Staged funded never-installed seal close; archive owner retirement remains separate.")
