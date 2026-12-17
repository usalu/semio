"""🧷 Keep one dense donor in custody until its exact fixed header return settles."""
import pathlib
import sys

ticket = pathlib.Path(sys.argv[1])
generated = ticket / "🗑️generated"
source = generated / "array-dense-values"
out = generated / "paste-dense-scalar-donation"
s = (source / "dense.rs").read_text()


def edit(text, old, updated):
    assert text.count(old) == 1, old
    return text.replace(old, updated)


s = edit(s, "#[derive(Clone,Copy,PartialEq,Eq)]\nenum PendingKind", """/// 🧷 Identifies the one dense donor still awaiting its settled header return.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct DenseDonorClose {
    owner: usize,
    index: usize,
    slot: usize,
    turn: OriginalSourceTurnIdentity,
}

impl DenseCellReceipt {
    fn close_identity(&self) -> DenseDonorClose {
        DenseDonorClose { owner: self.owner, index: self.index, slot: self.slot, turn: self.turn }
    }
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum PendingKind""")
s = edit(s, "    pending:Option<RetainedCloneProgress>,", "    awaiting_donor:Option<DenseDonorClose>,\n    pending:Option<RetainedCloneProgress>,")
s = s.replace("&&self.pending.is_none()&&self.pending_kind.is_none()", "&&self.pending.is_none()&&self.pending_kind.is_none()&&self.awaiting_donor.is_none()", 1)
s = edit(s, "retired:None,pending:Some(progress)", "retired:None,awaiting_donor:None,pending:Some(progress)")
s = edit(s, "self.current(original,&placement,cx,child)?;\n                let held=", "self.current(original,&placement,cx,child)?;\n                if self.awaiting_donor.is_some() { return Err(invalid()); }\n                let held=")
s = s.replace("size_of::<Option<DenseCellReceipt>>()+size_of::<Option<RetainedCloneProgress>>()",
              "size_of::<Option<DenseCellReceipt>>()+size_of::<Option<DenseDonorClose>>()+size_of::<Option<RetainedCloneProgress>>()", 1)
s = edit(s, "*receipt=Some(DenseCellReceipt{owner:owner_id,index,slot,turn:source,settled:false,recovered:false});", """let transfer = DenseCellReceipt{owner:owner_id,index,slot,turn:source,settled:false,recovered:false};
                self.awaiting_donor = Some(transfer.close_identity());
                *receipt = Some(transfer);""")
s = edit(s, "&&cells.len()==self.layout.area()", "&&self.awaiting_donor.is_none()&&cells.len()==self.layout.area()")
a = "    /// 🔐 Confirms the latest exact empty donor"
pos = s.index(a)
s = s[:pos] + """    /// 🧾 Keeps the exact donor identity in the header receipt until its Work is posted.
    pub(super) fn donor_close_identity(&self, receipt: &DenseCellReceipt) -> Option<DenseDonorClose> {
        let identity = receipt.close_identity();
        self.matches_donor_close(identity).then_some(identity)
    }

    /// 🔒 Validates the still-pending donor completion without touching a released packet cell.
    pub(super) fn matches_donor_close(&self, close: DenseDonorClose) -> bool {
        self.awaiting_donor == Some(close) && close.owner == std::ptr::from_ref(self) as usize
    }

    /// ✅ Clears the donor latch after its exact empty header return has settled.
    pub(super) fn finish_donor_close(&mut self, close: DenseDonorClose) -> Result<(), ValueError> {
        if !self.matches_donor_close(close) { return Err(invalid()); }
        self.awaiting_donor = None;
        Ok(())
    }

""" + s[pos:]
a = "pub(super) fn validate_cell_donation"
i = s.index(a)
j = s.index("\n    }", i)
s = s[:i] + edit(s[i:j], "&&receipt.settled", "&&self.matches_donor_close(receipt.close_identity())&&receipt.settled") + s[j:]
a = "pub(super) fn close_payload"
i = s.index(a)
j = s.index("\n    }", i)
s = s[:i] + edit(s[i:j], "if !cx.original_retirement_active()", "if self.awaiting_donor.is_some() || !cx.original_retirement_active()") + s[j:]
if "pub(super) fn prepare_mutation" in s:
    i = s.index("pub(super) fn prepare_mutation")
    j = s.index("\n    }", i)
    assert "self.completed()" in s[i:j], "mutation must require the settled completed payload"

(out / "dense.rs").write_text(s)
