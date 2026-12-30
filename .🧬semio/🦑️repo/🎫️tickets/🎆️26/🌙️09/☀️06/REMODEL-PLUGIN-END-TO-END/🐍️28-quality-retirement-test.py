from pathlib import Path
import shutil
import subprocess

root = Path.cwd()
source = root / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🏃️run-job/🦀️.rs"
text = source.read_text()
assert text.count("self.phase.settle_products();") == 2
assert text.count("matches!(self.phase, RunPhase::Settled(None))") == 2
assert "std::mem::replace(&mut self.phase, RunPhase::Settled(None))" in text
start = text.index("    fn settle_products(&mut self) {")
opening = text.index("{", start)
depth = 1
end = opening + 1
while depth:
    depth += (text[end] == "{") - (text[end] == "}")
    end += 1
method = text[start:end]
out = Path(__file__).parent / "🗑️generated/28/quality-retirement"
out.mkdir(parents=True, exist_ok=True)
rust = out / "check.rs"
rust.write_text(r'''use std::sync::atomic::{AtomicUsize, Ordering};
static DROPS: AtomicUsize = AtomicUsize::new(0);
struct ProductPreparation { pages: Vec<Vec<u8>> }
impl Drop for ProductPreparation { fn drop(&mut self) { DROPS.fetch_add(self.pages.len(), Ordering::SeqCst); } }
enum RunPhase { Products(Box<ProductPreparation>), Pipeline, Settled(Option<Box<ProductPreparation>>) }
impl RunPhase {
''' + method + r'''
}
fn main() {
 let pages: Vec<Vec<u8>> = (0..4096).map(|_| vec![7; 256]).collect();
 let boxed = Box::new(ProductPreparation { pages });
 let address = (&*boxed) as *const ProductPreparation;
 let mut phase = RunPhase::Products(boxed);
 phase.settle_products();
 assert_eq!(DROPS.load(Ordering::SeqCst), 0);
 match &phase { RunPhase::Settled(Some(value)) => assert_eq!((&**value) as *const ProductPreparation, address), _ => panic!("lost retained product") }
 phase.settle_products();
 assert_eq!(DROPS.load(Ordering::SeqCst), 0);
 let held = std::mem::replace(&mut phase, RunPhase::Settled(None));
 assert_eq!(DROPS.load(Ordering::SeqCst), 0);
 drop(held);
 assert_eq!(DROPS.load(Ordering::SeqCst), 4096);
 let mut phase = RunPhase::Pipeline; phase.settle_products(); assert!(matches!(phase, RunPhase::Settled(None)));
}
''')
compiler = shutil.which("rustc")
if not compiler:
    raise SystemExit("rustc unavailable")
subprocess.run([compiler, str(rust), "-o", str(out / "check")], check=True, timeout=30)
subprocess.run([str(out / "check")], check=True, timeout=10)
print("settlement preserves exact owner until explicit retirement")
