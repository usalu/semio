from pathlib import Path
import json
import sqlite3
import subprocess

root = Path.cwd()
owner = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations"
fixture = json.loads((owner / "🧪️tests/🔣️.json").read_text())
line = next(line.strip() for line in (owner / "🦀️.rs").read_text().splitlines() if line.strip().startswith("let session_wait=match "))
db = sqlite3.connect(":memory:")
checks = []
for case in fixture["cases"]:
    actual = db.execute("select case when ? and ? and ? then 4096 else null end", (case["operation"], case["unfunded"], case["pending"])).fetchone()[0]
    assert actual == case["capacity"], (case, actual)
    operation = "Some(Operation { pending: " + str(case["pending"]).lower() + " })" if case["operation"] else "None"
    expected = "Some(4096)" if case["capacity"] is not None else "None"
    checks.append("assert_eq!(Owner { tool_operations: Ops(" + operation + ") }.select(" + str(case["unfunded"]).lower() + ").unwrap().map(|value| value.0), " + expected + ");")
source = r'''struct Operation { pending: bool }
impl Operation { fn session_admission_wait(&self) -> Option<(u32, (&'static str, &'static str))> { self.pending.then_some((4096, ("session", "pending"))) } }
struct Ops(Option<Operation>);
impl Ops { fn get_mut(&mut self, _: u64) -> Option<&mut Operation> { self.0.as_mut() } }
struct Owner { tool_operations: Ops }
impl Owner { fn select(&mut self, unfunded: bool) -> Result<Option<(u32, (&'static str, &'static str))>, ()> { let operation_id = 1; LIVE_LINE Ok(session_wait) } }
fn main() { CHECKS println!("live Rust optional-wait match and SQLite oracle passed"); }
'''.replace("LIVE_LINE", line).replace("CHECKS", "\n".join(checks))
binary = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/wait-oracle"
subprocess.run(["rustc", "--edition=2021", "-o", str(binary), "-"], input=source, text=True, check=True, timeout=60)
subprocess.run([str(binary)], check=True, timeout=10)
