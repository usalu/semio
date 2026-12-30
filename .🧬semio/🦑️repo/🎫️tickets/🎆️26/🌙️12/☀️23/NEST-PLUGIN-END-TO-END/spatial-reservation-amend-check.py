from pathlib import Path
import subprocess
import tempfile

root = next(Path("✏️s").glob("🔌*/🪺*"))
source = next(root.glob("⚙*/🧊*/🎛*/🦀*")).read_text()
method = source[source.index("    pub fn amend_exclusions"):source.index("    fn settle_amendment")]
definitions = '''
use std::collections::BTreeSet;
type InstanceId = u32;
#[derive(Debug, PartialEq)]
enum NestRefusal { UnknownInstance(InstanceId) }
#[derive(Clone, PartialEq, Debug)]
struct Body { instance: InstanceId }
#[derive(Default)]
struct Holds { removed: BTreeSet<InstanceId>, pinned: BTreeSet<InstanceId>, fixed: Vec<Body> }
#[derive(Default)]
struct Lane { pending: Vec<InstanceId>, catch_up_runs: u32 }
impl Lane {
    fn catch_up(&mut self, _: &Context, _: &Holds) {
        self.catch_up_runs += 1;
        self.pending.clear();
    }
}
struct Context { model: Model }
struct Model { problem: Problem }
struct Problem;
impl Problem { fn has_instance(&self, id: InstanceId) -> bool { id < 8 } }
struct Nester { context: Context, holds: Holds, lanes: Vec<Lane>, settlements: u32 }
impl Nester {
    fn settle_amendment(&mut self, touched: Option<InstanceId>) {
        assert_eq!(touched, None);
        self.settlements += 1;
    }
'''
checks = '''
}
fn main() {
    let mut run = Nester {
        context: Context { model: Model { problem: Problem } },
        holds: Holds { removed: BTreeSet::from([5]), pinned: BTreeSet::from([1, 4]),
            fixed: vec![Body { instance: 1 }, Body { instance: 4 }] },
        lanes: vec![Lane::default(), Lane::default()], settlements: 0,
    };
    assert_eq!(run.amend_exclusions(&[1, 8], &[5]), Err(NestRefusal::UnknownInstance(8)));
    assert_eq!(run.holds.removed, BTreeSet::from([5]));
    assert_eq!(run.holds.pinned, BTreeSet::from([1, 4]));
    assert_eq!(run.settlements, 0);
    run.amend_exclusions(&[1, 2, 1], &[1, 5]).unwrap();
    assert_eq!(run.holds.removed, BTreeSet::from([1, 2]));
    assert_eq!(run.holds.pinned, BTreeSet::from([4]));
    assert_eq!(run.holds.fixed, vec![Body { instance: 4 }]);
    assert_eq!(run.lanes[0].catch_up_runs, 1);
    assert_eq!(run.lanes[1].pending, [1, 2, 5]);
    assert_eq!(run.settlements, 1);
    run.amend_exclusions(&[2, 1], &[]).unwrap();
    assert_eq!(run.settlements, 1);
    run.amend_exclusions(&[], &[1, 2]).unwrap();
    assert!(run.holds.removed.is_empty());
    assert_eq!(run.settlements, 2);
    println!("Actual batched amendment passed refusal, exclusions, precedence, no-op and restore checks.");
}
'''
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    src = Path(work) / "amend.rs"
    binary = src.with_suffix("")
    src.write_text(definitions + method + checks)
    subprocess.run(["rustc", "--edition=2021", str(src), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
if not any(generated.iterdir()):
    generated.rmdir()
