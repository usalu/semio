import json
import pathlib
import sqlite3

ticket = pathlib.Path(__file__).parent
root = pathlib.Path.cwd()
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs"
text = source.read_text()
start = text.index("    pub fn session_admission_wait(")
opening = text.index("{", start)
depth = 1
end = opening + 1
while depth:
    depth += (text[end] == "{") - (text[end] == "}")
    end += 1
method = text[start:end]
cases = json.loads((ticket / "session-admission-cases.json").read_text())
oracle = sqlite3.connect(":memory:")
body = []
for row in cases:
    predicted = oracle.execute("select case when not ? or not ? or not ? or ? or ? then 'none' when ? then 'error' else 'wait' end", tuple(row[k] for k in ("worker", "present", "pending", "cancelled", "terminal", "error"))).fetchone()[0]
    assert predicted == row["expected"], row["name"]
    truth = lambda value: str(value).lower()
    owner = "Some(Source { pending: " + truth(row["pending"]) + ", error: " + truth(row["error"]) + " })" if row["present"] else "None"
    stage = "Worker" if row["worker"] else "Other"
    body.append(f'let operation = Operation {{ stage: Stage::{stage}, user_cancel_requested: {truth(row["cancelled"])}, terminal_seen: {truth(row["terminal"])}, session_rejected: {owner} }}; assert_eq!(classify(operation.session_admission_wait()), "{row["expected"]}", {json.dumps(row["name"])});')
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
rust = '''#[derive(PartialEq)] enum Stage { Worker, Other }
use Stage as MountedTypedCommandFullOperationStage;
#[derive(Debug)] struct RetirementDemand;
#[derive(Debug)] struct ValueError;
struct Source { pending: bool, error: bool }
impl Source {
fn admission_pending(&self) -> bool { self.pending }
fn admission_demands(&self) -> Result<RetirementDemand, ValueError> { if self.error { Err(ValueError) } else { Ok(RetirementDemand) } }
fn admission_phases(&self) -> (&'static str, &'static str) { ("mounted", "batch") }
}
struct Operation { stage: Stage, user_cancel_requested: bool, terminal_seen: bool, session_rejected: Option<Source> }
impl Operation {
''' + method + '''
}
fn classify(value: Result<Option<(RetirementDemand, (&'static str, &'static str))>, ValueError>) -> &'static str {
    match value { Ok(Some((_, ("mounted", "batch")))) => "wait", Ok(None) => "none", Err(_) => "error", _ => "wrong phases" }
}
#[test] fn vectors() {
''' + "\n".join(body) + "\n}\n"
(generated / "session-admission-check.rs").write_text(rust)
print(f"SQLite oracle: {len(cases)} cases passed; extracted production method for rustc")
