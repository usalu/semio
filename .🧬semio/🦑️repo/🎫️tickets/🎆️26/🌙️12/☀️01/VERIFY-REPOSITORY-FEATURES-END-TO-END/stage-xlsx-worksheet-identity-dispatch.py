"""🧭 Stage separately paid dispatch on the live worksheet identity stage runner."""
from pathlib import Path
import sys

source = next(Path("✏️s").glob("**/📕️xlsx/**/🧭️worksheet-identity/🦀️.rs"))
text = source.read_text()
needle = "pub struct WorksheetIdentityCursor {\n    phase: u8,"
assert text.count(needle) == 1
text = text.replace(needle, needle + "\n    dispatch_paid: bool,")
start = text.index("        use WorksheetIdentityStatus as S;", text.index("    pub fn advance("))
end = text.index("        macro_rules! step", start)
wrapper = "        use WorksheetIdentityStatus as S;\n        if self.phase == 19 { return Ok((0, S::Complete)); }\n        if maximum_work == 0 { return Ok((0, S::NeedBudget(1))); }\n        let dispatch = usize::from(!self.dispatch_paid);\n        if maximum_work == dispatch {\n            self.dispatch_paid = true;\n            return Ok((dispatch, S::Progress));\n        }\n        let (work, status) = self.advance_dispatched(snapshot, sheet_name, paths, frames, maximum_work - dispatch)?;\n        let waiting = !matches!(status, S::Progress | S::Complete);\n        let receipt = if waiting && work == 0 { 0 } else {\n            self.dispatch_paid = false;\n            work + dispatch\n        };\n        let status = match status {\n            S::NeedBudget(needed) => S::NeedBudget(needed.saturating_add(usize::from(!self.dispatch_paid))),\n            other => other,\n        };\n        Ok((receipt, status))\n    }\n\n    fn advance_dispatched(&mut self, snapshot: &XlsxSnapshot, sheet_name: &str, paths: WorksheetIdentityPaths<'_>, frames: &mut [RevisionTreeFrame], budget: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {\n        use WorksheetIdentityStatus as S;\n        let WorksheetIdentityPaths { workbook: workbook_bytes, worksheet: worksheet_bytes, shared_strings } = paths;\n"
text = text[:start] + wrapper + text[end:]
start = text.index("        macro_rules! step", start)
body = text[start:]
for marker in ("(work + 1, S::Progress)", "(work + 1, S::Complete)", "(work + 1, match status"):
    assert marker in body, marker
body = body.replace("work + 1", "work").replace("S::NeedBudget(needed.saturating_add(1))", "S::NeedBudget(needed)")
text = text[:start] + body
if __name__ == "__main__":
    Path(sys.argv[1]).write_text(text)
