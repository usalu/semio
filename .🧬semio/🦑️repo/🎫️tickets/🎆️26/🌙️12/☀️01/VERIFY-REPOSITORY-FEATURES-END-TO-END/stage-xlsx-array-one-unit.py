"""🧩 Stage one-unit array vacancy and group dispatch without touching product files."""
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
root = next(Path.cwd().glob("✏️s/**/📕️xlsx/**/💡️inferences/🧭️cell-address/🧮️array-groups"))
group = (root / "🦀️.rs").read_text()
vacancy = (root / "🕳️vacancy/🦀️.rs").read_text()

def once(text, old, new):
    assert text.count(old) == 1, old[:100]
    return text.replace(old, new, 1)

group = once(group, "    cells_complete: bool,\n    complete: bool,", "    cells_complete: bool,\n    dispatch_paid: bool,\n    complete: bool,")
start = group.index("        if let Some(bounds @ [first_row")
end = group.index("        if let Some(position) = &self.current {", start)
candidate = group[start:end]
group = group[:start] + group[end:]
old = """        if maximum_work < 2 { return Ok((0, S::NeedBudget(2))); }
        let grant = maximum_work - 1;
        if self.cells_complete {"""
new = """        if maximum_work == 0 { return Ok((0, S::NeedBudget(1))); }
        if !self.cells_complete && self.candidate.is_some() {
CANDIDATE        }
        let dispatch = if self.dispatch_paid { self.dispatch_paid = false; 0 } else { 1 };
        if maximum_work == dispatch { self.dispatch_paid = true; return Ok((dispatch, S::Progress)); }
        let grant = maximum_work - dispatch;
        if self.cells_complete {""".replace("CANDIDATE", "".join("    " + line if line.strip() else line for line in candidate.splitlines(keepends=True)))
group = once(group, old, new)
group = once(group, "OverlapStatus::Pending => Ok((work + 1, S::Progress)),", "OverlapStatus::Pending => Ok((work + dispatch, S::Progress)),")
group = once(group, "Ok((work + 1, S::Complete))", "Ok((work + dispatch, S::Complete))")
group = once(group, "return Ok((work + 1, S::Progress));", "return Ok((work + dispatch, S::Progress));")
group = once(group, "        Ok((work + 1, S::Progress))", "        Ok((work + dispatch, S::Progress))")

vacancy = once(vacancy, "    merges_validated: bool,\n", "    merges_validated: bool,\n    dispatch_paid: bool,\n")
vacancy = once(vacancy, "            merges_validated: false,\n", "            merges_validated: false,\n            dispatch_paid: false,\n")
old = """            if grant < 2 { return Ok((0, S::NeedBudget(2))); }
            let (work, done) = self.merges.advance(root, vacancy.target, grant - 1)?;"""
new = """            if grant == 0 { return Ok((0, S::NeedBudget(1))); }
            let dispatch = if self.dispatch_paid { self.dispatch_paid = false; 0 } else { 1 };
            if grant == dispatch { self.dispatch_paid = true; return Ok((dispatch, S::Progress)); }
            let (work, done) = self.merges.advance(root, vacancy.target, grant - dispatch)?;"""
vacancy = once(vacancy, old, new)
vacancy = once(vacancy, "return Ok((work + 1, S::Progress));", "return Ok((work + dispatch, S::Progress));")
if len(sys.argv) > 1:
    dest = Path(sys.argv[1])
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "array-groups.rs").write_text(group)
    (dest / "vacancy.rs").write_text(vacancy)
else:
    print("unique array-group and vacancy anchors verified")
