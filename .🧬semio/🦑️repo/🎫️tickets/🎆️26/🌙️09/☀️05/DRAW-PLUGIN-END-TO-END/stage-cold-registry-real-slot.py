from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch","cold-registry-pin.INCOMPLETE.patch"):
 scope["changed_files"]((ticket/name).read_text())
p=(root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair/🦀️.rs").resolve();old=scope["staged"][p];new=old
def edit(a,b):
 global new
 assert new.count(a)==1,(a[:120],new.count(a));new=new.replace(a,b)
a="    pub cold_witness: Option<semio_plugin_actor_host::cold_authority::ColdPairLoadingLease>,"
edit(a,a+"\n    pub cold_registry_seal: semio_plugin_actor_host::registry_seal::RegistrySeal,\n    pub cold_admission_seal: Option<semio_plugin_actor_host::registry_seal::InstalledSeal>,\n    cold_seal_issued: bool,")
a="admitted: false, cold_witness: None, cold_fault:"
edit(a,"admitted: false, cold_witness: None, cold_registry_seal: semio_plugin_actor_host::registry_seal::RegistrySeal::empty(), cold_admission_seal: None, cold_seal_issued: false, cold_fault:")
a="    pub fn finish_not_live_retained(&mut self, pending: &mut ColdPairDocumentLoad,"
method="""    /// 🔐️ Issues an admission seal only for this exact retained ingress slot.
    pub fn issue_admission_seal(&self, pending: &mut ColdPairDocumentLoad, resident: &semio_plugin_actor_host::requests::ActivationLease, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        pending.validate_cold_turn(cx)?;
        let owner = pending.load.owner.borrow();
        let lifetime = owner.header().lifetime;
        let index = Self::slot_index(lifetime);
        if live != Some(lifetime) || self.slots[index].as_ref().is_none_or(|held| !Rc::ptr_eq(held, &pending.load.owner)) || !owner.is_loading() || pending.admitted {
            return Err(semio_framework_value::ValueError::invariant("cold admission requires its exact live retained ingress slot").into());
        }
        drop(owner);
        if pending.cold_admission_seal.is_some() { return Ok(true); }
        if pending.cold_seal_issued { return Err(semio_framework_value::ValueError::invariant("cold admission seal already transferred").into()); }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<semio_plugin_actor_host::registry_seal::InstalledSeal>>() + std::mem::size_of::<bool>(), ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        let Some(seal) = pending.cold_registry_seal.issue(pending.operation, resident, cx)? else { return Ok(false); };
        pending.cold_admission_seal = Some(seal); pending.cold_seal_issued = true; Ok(true)
    }

"""
edit(a,method+a)
patch="".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root))))
(ticket/"cold-registry-real-slot.INCOMPLETE.patch").write_text(patch)
print("Staged exact retained-slot seal issuance; runtime admission, cancellation and scoped transfer remain unwired.")
