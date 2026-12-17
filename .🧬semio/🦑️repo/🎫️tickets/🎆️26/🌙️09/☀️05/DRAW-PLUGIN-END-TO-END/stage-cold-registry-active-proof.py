from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch","cold-registry-pin.INCOMPLETE.patch","cold-registry-real-slot.INCOMPLETE.patch","cold-registry-unadmitted-close.DRAFT.patch"):
 scope["changed_files"]((ticket/name).read_text())
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
paths=[base/"🗃️document/🗄️document-archive-load/🦀️.rs",base/"⚛️reactor/📥️cold-pair/🦀️.rs"]
original={p:scope["staged"][p] for p in paths};modified=dict(original)
def edit(p,a,b):
 assert modified[p].count(a)==1,(str(p),a[:120],modified[p].count(a));modified[p]=modified[p].replace(a,b)
active,registry=paths
a="    pub fn status(&self) -> protocol::DocumentArchiveLoadStatus {"
method="""    /// 📤️ Moves a terminal fault only under the exact registry and admission identity.
    pub fn take_registry_terminal_fault(&mut self, operation: u64, proof: &semio_plugin_decl_app::ScopedTransfer<'_>, output: &mut Option<Vec<u8>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        cx.original_source_parent()?;
        let resident = self.mounted_activation.as_ref().ok_or_else(|| ValueError::invariant("cold terminal resident is absent"))?;
        if self.operation != operation || !self.terminal() || !self.inputs_are_empty() || self.cold_fault_taken || output.is_some() || !self.cold_admission_seal.as_ref().is_some_and(|seal| seal.accepts(proof, resident, operation, cx)) {
            return Err(ValueError::invariant("cold terminal requires the exact resident admission and registry proof").into());
        }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Vec<u8>>() + std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<bool>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        *output = Some(std::mem::take(&mut self.fault)); self.cold_fault_taken = true; Ok(true)
    }

"""
edit(active,a,method+a)
a="    pub fn finish_not_live_retained(&mut self, pending: &mut ColdPairDocumentLoad,"
method="""    /// 🧷️ Borrows proof only while the exact transferred slot remains retained.
    pub fn with_transferred_admission<R>(&self, pending: &ColdPairDocumentLoad, resident: &semio_plugin_actor_host::requests::ActivationLease, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>, apply: impl for<'a> FnOnce(semio_plugin_actor_host::registry_seal::ScopedTransfer<'a>, &mut semio_framework_job::StepContext<'_>) -> R) -> Result<Option<R>, semio_framework_job::OriginalTurnFailure> {
        pending.validate_cold_turn(cx)?;
        let owner = pending.load.owner.borrow(); let lifetime = owner.header().lifetime; let index = Self::slot_index(lifetime);
        let Some(stored) = self.slots[index].as_ref() else { return Err(semio_framework_value::ValueError::invariant("cold transfer lost its ingress slot").into()); };
        if live != Some(lifetime) || !Rc::ptr_eq(stored, &pending.load.owner) || !(owner.is_loading() || owner.is_closing()) || !pending.cold_seal_issued || pending.cold_admission_seal.is_some() {
            return Err(semio_framework_value::ValueError::invariant("cold transfer requires its exact installed admission").into());
        }
        pending.cold_registry_seal.with_transfer(stored, &pending.load.owner, resident, resident, cx, apply).ok_or_else(|| semio_framework_value::ValueError::invariant("cold transfer resident or seal is stale").into()).map(Some)
    }

"""
edit(registry,a,method+a)
patch="".join("".join(difflib.unified_diff(original[p].splitlines(keepends=True),modified[p].splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root)))) for p in paths)
(ticket/"cold-registry-active-proof.INCOMPLETE.patch").write_text(patch)
print("Staged exact scoped terminal proof; real runtime and retirement remain unwired.")
