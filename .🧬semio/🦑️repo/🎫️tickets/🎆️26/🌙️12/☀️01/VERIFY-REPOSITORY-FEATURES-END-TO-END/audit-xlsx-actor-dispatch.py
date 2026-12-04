"""🧪 Exercise the actual actor dispatch slot used by original XLSX Store turns."""
from pathlib import Path
import json
import subprocess
import tempfile

ticket = Path(__file__).parent
actor = Path("🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context")
source = (actor / "🦀️.rs").read_text()
start = source.index("fn retained_dispatch")
function = source[start:source.index("#[cfg(test)]", start)]
fixture = json.loads((actor / "🧪️tests/🧫️fixtures/🛬️decoder.json").read_text())
schema = json.loads((actor / "🧬️schema/🛬️decoder.json").read_text())
assert "sameDispatchAfterRecovery" in json.dumps(schema)
assert "freshDispatchAfterRecovery" not in json.dumps(fixture)
support = r'''
use std::cell::Cell;
#[derive(Debug)] struct ValueError;
fn refusal(_: &str) -> ValueError { ValueError }
#[derive(Debug,PartialEq,Eq)] struct OriginalSourceTurn { source:u64, sequence:u64 }
struct OriginalCallerSourceParent { id:u64, next:Cell<u64> }
impl OriginalCallerSourceParent {
    fn issue_dispatch(&self) -> Result<OriginalSourceTurn,ValueError> {
        let sequence=self.next.get();
        self.next.set(sequence+1);
        Ok(OriginalSourceTurn{source:self.id,sequence})
    }
}
'''
checks = r'''
fn main() {
    let source=OriginalCallerSourceParent{id:4,next:Cell::new(1)};
    let mut slot=None;
    assert!(retained_dispatch(&source,&mut slot,true).is_err());
    assert_eq!(source.next.get(),1);
    let initial=retained_dispatch(&source,&mut slot,false).unwrap();
    let expected=(initial.source,initial.sequence);
    for pending in [false,true,true,false] {
        let following=retained_dispatch(&source,&mut slot,pending).unwrap();
        assert_eq!((following.source,following.sequence),expected);
        assert_eq!(source.next.get(),2);
    }
    assert!(slot.take().is_some());
    let following=retained_dispatch(&source,&mut slot,false).unwrap();
    assert_eq!((following.source,following.sequence),(4,2));
}
'''
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    main.write_text(support + function + checks)
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print("Actual actor dispatch slot preserves one original token across settled and pending borrows")
