from pathlib import Path
import difflib,re
root=Path.cwd().resolve();ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
for name in ("cold-authority-owner.DRAFT.patch","cold-authority-registry.DRAFT.patch","cold-archive-active.DRAFT.patch","cold-archive-hook.DRAFT.patch","cold-fault-carrier.DRAFT.patch","cold-turn-owned.DRAFT.patch","cold-registry-pin.INCOMPLETE.patch","cold-registry-real-slot.INCOMPLETE.patch","cold-registry-unadmitted-close.DRAFT.patch","cold-registry-active-proof.INCOMPLETE.patch"):
 scope["changed_files"]((ticket/name).read_text())
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair"
p=base/"🦀️.rs";child=base/"🧊️signed-paged.rs"
old=scope["staged"][p];new=old
assert not child.exists()
def edit(a,b):
 global new
 assert new.count(a)==1,(a[:120],new.count(a));new=new.replace(a,b)
a="use std::rc::Rc;"
edit(a,a+'\n#[path = "🧊️signed-paged.rs"]\npub mod signed_pages;')
a="    pub cold_witness: Option<semio_plugin_actor_host::cold_authority::ColdPairLoadingLease>,"
edit(a,a+"\n    paged_owner: Option<BoundSignedPair>,")
a="admitted: false, cold_witness: None, cold_registry_seal:"
edit(a,"admitted: false, cold_witness: None, paged_owner: None, cold_registry_seal:")
a="/// 🌀️ Consecutive polls that may leave a cold pair's archive load status unmoved"
struct="""struct BoundSignedPair {
    pair: signed_pages::SignedPagedPair,
    origin: Option<Rc<RefCell<ColdDocumentPairOwner>>>,
}
impl Drop for BoundSignedPair {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.origin.is_none(), "bound signed pair requires original registry retirement"); }
}

"""
edit(a,struct+a)
a="    pub fn finish_not_live_retained(&mut self, pending: &mut ColdPairDocumentLoad,"
methods="""    /// 🧊️ Creates the page owner only for this exact retained live ingress slot.
    pub fn start_paged_pair(&self, pending: &mut ColdPairDocumentLoad, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        pending.validate_cold_turn(cx)?;
        let owner = pending.load.owner.borrow(); let lifetime = owner.header().lifetime; let index = Self::slot_index(lifetime);
        let Some(stored) = self.slots[index].as_ref() else { return Err(semio_framework_value::ValueError::invariant("paged cold pair lost its registry slot").into()); };
        if live != Some(lifetime) || !Rc::ptr_eq(stored, &pending.load.owner) || !owner.is_loading() {
            return Err(semio_framework_value::ValueError::invariant("paged cold pair requires its exact live registry owner").into());
        }
        if let Some(bound) = pending.paged_owner.as_ref() {
            if bound.origin.as_ref().is_none_or(|origin| !Rc::ptr_eq(origin, stored)) { return Err(semio_framework_value::ValueError::invariant("paged cold pair origin changed").into()); }
            return Ok(true);
        }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<BoundSignedPair>>() + std::mem::size_of::<Rc<RefCell<ColdDocumentPairOwner>>>(), ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        let Some(pair) = signed_pages::SignedPagedPair::new(owner.header(), cx)? else { return Ok(false); };
        pending.paged_owner = Some(BoundSignedPair { pair, origin: Some(Rc::clone(stored)) }); Ok(true)
    }

    /// 📥️ Advances only the page owner attached to the exact retained ingress slot.
    pub fn step_paged_pair(&self, pending: &mut ColdPairDocumentLoad, page: &ColdDocumentPairPage, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        pending.validate_cold_turn(cx)?;
        let owner = pending.load.owner.borrow(); let lifetime = owner.header().lifetime; let index = Self::slot_index(lifetime);
        let Some(stored) = self.slots[index].as_ref() else { return Err(semio_framework_value::ValueError::invariant("paged cold pair lost its registry slot").into()); };
        let bound = pending.paged_owner.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("paged cold pair has not been started"))?;
        if live != Some(lifetime) || !Rc::ptr_eq(stored, &pending.load.owner) || bound.origin.as_ref().is_none_or(|origin| !Rc::ptr_eq(origin, stored)) || !owner.is_loading() {
            return Err(semio_framework_value::ValueError::invariant("paged cold pair requires its exact live registry origin").into());
        }
        bound.pair.step(owner.header(), page, cx)
    }

    /// ♻️ Returns cancelled pages while the original slot still holds the origin allocation.
    pub fn cancel_paged_pair(&self, pending: &mut ColdPairDocumentLoad, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<signed_pages::SignedPairPages>, semio_framework_job::OriginalTurnFailure> {
        pending.validate_cold_turn(cx)?;
        let owner = pending.load.owner.borrow(); let index = Self::slot_index(owner.header().lifetime);
        let Some(stored) = self.slots[index].as_ref() else { return Err(semio_framework_value::ValueError::invariant("paged cold pair lost its registry slot").into()); };
        let Some(bound) = pending.paged_owner.as_mut() else { return Ok(None); };
        if !Rc::ptr_eq(stored, &pending.load.owner) || bound.origin.as_ref().is_none_or(|origin| !Rc::ptr_eq(origin, stored)) || Rc::strong_count(stored) < 2 || !(owner.is_loading() || owner.is_closing()) {
            return Err(semio_framework_value::ValueError::invariant("paged cold pair requires its retained origin during cancellation").into());
        }
        if !bound.pair.cancel(cx)? { return Ok(None); }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<BoundSignedPair>>() + std::mem::size_of::<Option<Rc<RefCell<ColdDocumentPairOwner>>>>(), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(None); }
        cx.consume_retained(progress)?; cx.consume_fuel(1);
        let Some(pages) = bound.pair.take(cx)? else { return Ok(None); };
        bound.origin = None; pending.paged_owner = None; Ok(Some(pages))
    }

"""
edit(a,methods+a)
patch="".join(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p.relative_to(root)),tofile="b/"+str(p.relative_to(root))))
patch+="".join(difflib.unified_diff([], (ticket/"cold-signed-paged-pair.rs").read_text().splitlines(keepends=True),fromfile="a/"+str(child.relative_to(root)),tofile="b/"+str(child.relative_to(root))))
(ticket/"cold-registry-paged-authority.INCOMPLETE.patch").write_text(patch)
print("Staged registry-bound page owner; no live source was changed.")
