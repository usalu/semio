from pathlib import Path
import json, subprocess, tempfile

root = Path.cwd()
base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations"
leaf = base / "📥️staging/🪆️child-group/🎟️receiving-quote/🦀️.rs"
vectors = json.loads((base / "📥️staging/🪆️child-group/🧪️tests/🔣️.json").read_text())
owner = (base / "🧮️child-turn/🦀️.rs").read_text()
consumer = (base / "📥️staging/🪆️child-group/🦀️.rs").read_text()
assert "pub use receiving_quote::child_publication_receiving_quote;" in owner
assert "use semio_plugin_instance_typed_ops_child_turn::child_publication_receiving_quote;" in consumer
assert "mod receiving_quote;" not in consumer
fields = ["maximum_items", "maximum_copy_bytes", "maximum_capacity_bytes", "maximum_release_bytes", "maximum_depth"]
def grant(a):
    return "G{" + ",".join(f"{field}:{number}" for field, number in zip(fields, a)) + "}"
lines = []
for case in vectors:
    head = case["headroom"]
    lines.append(f"let (q,w)=owner::child_publication_receiving_quote({grant(case['requested'])},{grant(case['live'])},({head[0]},{head[1]},{head[2]}),{case['fuel']}); assert_eq!(q,{grant(case['quote'])}); assert_eq!(w,{case['work']}); assert_eq!(q.restricted_by({grant(case['issued'])}),{grant(case['funded'])});")
source = """extern crate self as semio_framework_value;
pub mod retained_clone {
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RetainedCloneGrant { pub maximum_items:usize, pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize, pub maximum_release_bytes:usize, pub maximum_depth:usize }
impl RetainedCloneGrant { pub fn restricted_by(self,source:Self)->Self { Self { maximum_items:self.maximum_items.min(source.maximum_items),maximum_copy_bytes:self.maximum_copy_bytes.min(source.maximum_copy_bytes),maximum_capacity_bytes:self.maximum_capacity_bytes.min(source.maximum_capacity_bytes),maximum_release_bytes:self.maximum_release_bytes.min(source.maximum_release_bytes),maximum_depth:self.maximum_depth.min(source.maximum_depth) } } }
}
use retained_clone::RetainedCloneGrant as G;
mod owner { #[path = LEAF] mod receiving_quote; pub use receiving_quote::child_publication_receiving_quote; }
fn main() { CASES }
""".replace("LEAF", json.dumps(str(leaf), ensure_ascii=False)).replace("CASES", "\n".join(lines))
with tempfile.TemporaryDirectory(dir=root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END") as tmp:
    binary = Path(tmp) / "quote-check"
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-o", str(binary), "-"], input=source, text=True, check=True)
    subprocess.run([str(binary)], check=True)
print(f"PASS: actual quote leaf through owner export, {len(vectors)} fixture cases; grant type is a small isolated stand-in")
