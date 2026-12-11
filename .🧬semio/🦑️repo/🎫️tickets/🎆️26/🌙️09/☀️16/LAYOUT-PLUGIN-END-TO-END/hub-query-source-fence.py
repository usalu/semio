"""🧪 Exercise actual Hub fence predicates with a controlled Source and a SQLite oracle."""
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = (root / "🌎️hub/🏗️bootstrap/📌️check-in/🦀️.rs").read_text()
def block(anchor):
    start = source.index(anchor); opening = source.index("{", start); end = opening + 1; depth = 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}"); end += 1
    return source[start:end]
identity = block("fn original_query_identity_matches(")
fence = block("fn original_query_source_matches(").replace("semio_framework_job::OriginalSourceBinding", "OriginalSourceBinding").replace("semio_framework_job::StepContext<'_>", "StepContext")
rows = json.loads((ticket / "hub-query-source-fence.json").read_text()); db = sqlite3.connect(":memory:")
assertions = []
for row in rows:
    expected = db.execute("select ?=1 and ?>=2 and not ? and ?=? and ?=941", (row["source"], row["epoch"], row["cancelled"], row["actor"], row["live"], row["operation"])).fetchone()[0]
    assert bool(expected) == row["allowed"]
    assertions.append(f'assert_eq!(original_query_source_matches(OriginalSourceBinding(1),2,&StepContext{{source:{row["source"]},epoch:{row["epoch"]},cancelled:{str(row["cancelled"]).lower()},operation:OperationId({row["operation"]})}},{json.dumps(row["actor"])},{json.dumps(row["live"])},"link",941),{str(row["allowed"]).lower()});')
program = '''#[derive(Clone,Copy)] struct OriginalSourceBinding(u64);
struct OperationId(u64);
struct StepContext { source:u64, epoch:u64, cancelled:bool, operation:OperationId }
impl OriginalSourceBinding { fn matches(&self,cx:&StepContext)->bool { self.0==cx.source } }
impl StepContext { fn is_cancelled(&self)->bool { self.cancelled } fn original_source_epoch(&self)->Option<u64> { Some(self.epoch) } fn operation(&self)->OperationId { OperationId(self.operation.0) } }
IDENTITY
FENCE
fn main() { ASSERTIONS println!("Hub source fence: six actual-predicate cases passed"); }
'''.replace("IDENTITY", identity).replace("FENCE", fence).replace("ASSERTIONS", "\n".join(assertions))
generated = ticket / "🗑️generated"; generated.mkdir(exist_ok=True)
(generated / "hub-query-source-fence.rs").write_text(program)
print("SQLite oracle passed; emitted actual Hub fence predicates")
