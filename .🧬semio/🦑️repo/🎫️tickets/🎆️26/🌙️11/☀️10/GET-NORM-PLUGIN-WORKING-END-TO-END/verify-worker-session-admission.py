import csv
from pathlib import Path
import sqlite3
import subprocess
import sys

ticket = Path(__file__).parent
owner = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation")
source = (owner / "🏭️producer/🦀️.rs").read_text()
start = source.index("    pub fn session_admission_wait(")
end = source.index("\n    }", start) + len("\n    }")
assert "fn session_admission_wait(" not in (owner / "🦀️.rs").read_text()
with (ticket / "worker-session-admission.tsv").open() as stream:
    cases = [tuple(int(value) for value in row.values()) for row in csv.DictReader(stream, delimiter="\t")]
with sqlite3.connect(":memory:") as database:
    for worker, cancelled, terminal, present, pending, expected in cases:
        row = database.execute("select (? and not ? and not ? and ? and ?)", (worker, cancelled, terminal, present, pending)).fetchone()
        assert row == (expected,), (worker, cancelled, terminal, present, pending)
generated = Path(sys.argv[1])
harness = generated / "worker-session-admission.rs"
binary = generated / "worker-session-admission"
harness.write_text('''
type RetirementDemand = usize;
#[derive(PartialEq)]
enum MountedTypedCommandFullOperationStage { Worker, Other }
struct Source(bool);
impl Source {
    fn admission_pending(&self) -> bool { self.0 }
    fn admission_demand(&self) -> usize { 512 }
    fn admission_phases(&self) -> (&'static str, &'static str) { ("queued", "worker") }
}
struct Operation {
    stage: MountedTypedCommandFullOperationStage,
    user_cancel_requested: bool,
    terminal_seen: bool,
    session_rejected: Option<Source>,
}
impl Operation {\n''' + source[start:end] + '''
}
fn main() {
    let cases = ''' + repr(cases) + ''';
    for (worker, cancelled, terminal, present, pending, expected) in cases {
        let operation = Operation {
            stage: if worker == 1 { MountedTypedCommandFullOperationStage::Worker } else { MountedTypedCommandFullOperationStage::Other },
            user_cancel_requested: cancelled == 1,
            terminal_seen: terminal == 1,
            session_rejected: (present == 1).then_some(Source(pending == 1)),
        };
        assert_eq!(operation.session_admission_wait(), (expected == 1).then_some((512, ("queued", "worker"))));
    }
}
''')
subprocess.run(["rustc", "--crate-name", "worker_session_admission", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"{len(cases)} session transitions matched the live Rust method and SQLite")
