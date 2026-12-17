from pathlib import Path
import difflib

root = Path.cwd()
ticket = Path(__file__).resolve().parent
folder = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📥️cold-pair")
entry = folder / "🦀️.rs"
manifest = folder / "📦️packages/🦀️rust/Cargo.toml"
old = (root / entry).read_text()
start = old.index("enum ColdDocumentPairPhase {")
end = old.index("pub struct ColdDocumentPairLoad {")
new = old[:start] + "use semio_plugin_actor_host::cold_authority::{ColdPairAuthority as ColdDocumentPairOwner, ColdDocumentPairCloseStep};\n\n" + old[end:]
def replace(a, b, count=1):
    global new
    assert new.count(a) == count, (a, new.count(a), count)
    new = new.replace(a, b)
replace("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nstruct ColdDocumentPairCloseStep {\n    wiped_bytes: usize,\n    pub closed: bool,\n}\n\n", "")
replace("self.owner.borrow().header.lifetime", "self.owner.borrow().header().lifetime")
replace("if matches!(owner.phase, ColdDocumentPairPhase::Loading) {\n                owner.phase = ColdDocumentPairPhase::Faulted;\n            }", "if owner.is_loading() { owner.mark_faulted(); }")
replace("owner.header.lifetime", "owner.header().lifetime", 2)
replace("owner.header.transfer_generation", "owner.header().transfer_generation", 1)
replace("!matches!(owner.phase, ColdDocumentPairPhase::Loading)", "!owner.is_loading()", 1)
replace("owner.borrow().header.lifetime", "owner.borrow().header().lifetime", 7)
replace("(owner.reserved_bytes, owner.reserved_pages)", "(owner.reserved_bytes(), owner.reserved_pages())", 2)
replace("!matches!(owner.phase, ColdDocumentPairPhase::Receiving)", "!owner.is_receiving()")
replace("""            if state.header.lifetime != lifetime || state.header.transfer_generation != transfer_generation || !matches!(state.phase, ColdDocumentPairPhase::Verified) {
                return None;
            }
            state.phase = ColdDocumentPairPhase::Loading;
            Rc::clone(&state.files)""", """            if !state.claim_loading(lifetime, transfer_generation, live) { return None; }
            state.files()""")
replace("load.owner.borrow().header.clone()", "load.owner.borrow().header().clone()")
replace("!matches!(load.owner.borrow().phase, ColdDocumentPairPhase::Loading)", "!load.owner.borrow().is_loading()")
replace("load.owner.borrow_mut().phase = ColdDocumentPairPhase::Closing;", "load.owner.borrow_mut().mark_closing();")
replace("load.owner.borrow_mut().phase = ColdDocumentPairPhase::Applied;", "load.owner.borrow_mut().mark_applied();")
replace("load.owner.borrow_mut().phase = ColdDocumentPairPhase::Faulted;", "load.owner.borrow_mut().mark_faulted();")
replace("owner.borrow_mut().phase = ColdDocumentPairPhase::Closing;", "owner.borrow_mut().mark_closing();", 2)
replace("matches!(owner.phase, ColdDocumentPairPhase::Applied)", "owner.is_applied()")
replace("    pub owner: Rc<RefCell<ColdDocumentPairOwner>>,\n    pub files: Rc<store::os_store::serialization::ArtifactPackFiles>,\n    pub finished: bool,", "    owner: Rc<RefCell<ColdDocumentPairOwner>>,\n    files: Rc<store::os_store::serialization::ArtifactPackFiles>,\n    finished: bool,")
replace("    pub fn new(load: ColdDocumentPairLoad, transfer_generation: u64, cursor: ColdDocumentPairCursor) -> Self {", """    pub fn new(load: ColdDocumentPairLoad) -> Self {
        let (operation, cursor) = {
            let owner = load.owner.borrow();
            let header = owner.header();
            (COLD_PAIR_DOCUMENT_LOAD_OPERATION | header.transfer_generation, header.cursor(header.page_count - 1))
        };""")
replace("Self { load, operation: COLD_PAIR_DOCUMENT_LOAD_OPERATION | transfer_generation, cursor,", "Self { load, operation, cursor,")
replace("""        let complete = self.close_step(key.lifetime()).closed;
        self.closes[index].as_mut().expect("retained cold pair close owner").complete = complete;
        true""", """        let step = self.close_step(key.lifetime());
        self.closes[index].as_mut().expect("retained cold pair close owner").complete = step.closed;
        step.closed || step.wiped_bytes != 0""")
replace("    pub admitted: bool,\n    observed: Option<(u64, u64)>,", "    pub admitted: bool,\n    pub cold_witness: Option<semio_plugin_actor_host::cold_authority::ColdPairLoadingLease>,\n    observed: Option<(u64, u64)>,")
replace("admission: semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission::empty(), admitted: false, observed: None", "admission: semio_plugin_runtime_ops::ops_document::OriginalDocumentArchiveAdmission::empty(), admitted: false, cold_witness: None, observed: None")
anchor = "    /// 🌀️ Records one poll's progress reading"
methods = """    /// 🎟️ Issues a cold witness from this exact retained verified owner.
    pub fn issue_cold_witness(&mut self, live: Option<ActorInstanceLifetime>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.admitted { return Err(semio_framework_value::ValueError::invariant("cold pair archive is not admitted").into()); }
        let mut owner = self.load.owner.borrow_mut();
        let header = owner.header();
        if self.cursor != header.cursor(header.page_count - 1) || self.operation != (COLD_PAIR_DOCUMENT_LOAD_OPERATION | header.transfer_generation) || !owner.owns_files(&self.load.files) {
            return Err(semio_framework_value::ValueError::invariant("cold pair source identity changed before witness issuance").into());
        }
        if let Some(lease) = self.cold_witness.as_ref() {
            if lease.operation(self.cursor.lifetime, live, cx) != Some(self.operation) { return Err(semio_framework_value::ValueError::invariant("cold pair witness Source changed").into()); }
            return Ok(true);
        }
        let lease = owner.issue_lease(self.cursor.lifetime, self.cursor.transfer_generation, live, cx)?;
        if let Some(lease) = lease { self.cold_witness = Some(lease); Ok(true) } else { Ok(false) }
    }
    /// ♻️ Returns a witness that was not handed to the active archive.
    pub fn retire_cold_witness(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(lease) = self.cold_witness.as_mut() else { return Ok(true); };
        if !lease.release_source(cx)? { return Ok(false); }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of_val(&self.cold_witness), ..Default::default() };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?; cx.consume_fuel(1); self.cold_witness = None; Ok(true)
    }
    /// 🧹️ Returns the gate after the active archive has released its witness.
    pub fn retire_cold_gate(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let mut owner = self.load.owner.borrow_mut();
        if !owner.cancel_pending_source(cx)? { return Ok(false); }
        owner.release_gate_source(cx)
    }

"""
replace(anchor, methods+anchor)
assert "ColdDocumentPairPhase::" not in new
manifest_old = (root / manifest).read_text()
anchor = 'semio-framework-hash = { path = \"../../../../../../../../🔨️modules/🔏️hash/📦️packages/🦀️rust\" }'
assert manifest_old.count(anchor) == 1
manifest_new = manifest_old.replace(anchor, anchor + '\nsemio-plugin-actor-host = { path = "../../../../🌐host/📦️packages/🦀️rust" }')
patch = "".join(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile="a/"+str(entry), tofile="b/"+str(entry)))
patch += "".join(difflib.unified_diff(manifest_old.splitlines(keepends=True), manifest_new.splitlines(keepends=True), fromfile="a/"+str(manifest), tofile="b/"+str(manifest)))
turn = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧊️cold-pair-loads-and-process-pool/🦀️.rs")
turn_old = (root / turn).read_text()
a = "load.map(|load| cold_pair::ColdPairDocumentLoad::new(load, transfer_generation, terminal_cursor))"
assert turn_old.count(a) == 1
turn_new = turn_old.replace(a, "load.map(cold_pair::ColdPairDocumentLoad::new)")
patch += "".join(difflib.unified_diff(turn_old.splitlines(keepends=True), turn_new.splitlines(keepends=True), fromfile="a/"+str(turn), tofile="b/"+str(turn)))
test = folder / "🧪️tests/📥️cold-pair/🦀️.rs"
test_old = (root / test).read_text()
a = "crate::ColdPairDocumentLoad::new(load, pair.transfer_generation, pair.cursor(pair.page_count - 1))"
assert test_old.count(a) == 1
test_new = test_old.replace(a, "crate::ColdPairDocumentLoad::new(load)")
patch += "".join(difflib.unified_diff(test_old.splitlines(keepends=True), test_new.splitlines(keepends=True), fromfile="a/"+str(test), tofile="b/"+str(test)))
(ticket / "cold-authority-registry.DRAFT.patch").write_text(patch)
print("Cold registry owner migration staged; paid terminal witness phase remains open.")
