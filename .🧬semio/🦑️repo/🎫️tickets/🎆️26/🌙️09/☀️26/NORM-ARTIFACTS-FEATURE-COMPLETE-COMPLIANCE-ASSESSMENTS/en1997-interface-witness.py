from pathlib import Path
import json, subprocess, tempfile

base = Path.cwd() / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any"
source = (base / "🧬️schema/💡️inferences/⚖️checks/🏗️project-checks/🦀️.rs").read_text()
rows = json.loads((base / "🧪️tests/🧫️fixtures/📇️catalogue/sliding-interface.json").read_text())["cases"]
start = source.index("if !use_undrained {")
opening = source.index("{", start)
level, end = 1, opening + 1
while level:
    level += (source[end] == "{") - (source[end] == "}")
    end += 1
block = source[start:end]
rust = """#[derive(Debug)] enum CheckStatus { UnverifiedBasis }
struct Footing { base_interface_reference: Option<String>, embedment: f64 }
struct Check { status: &'static str, text: String }
fn loc(en: &str, _: &str) -> String { en.to_string() }
impl Check {
 fn status(mut self, _: CheckStatus) -> Self { self.status = "unverifiedBasis"; self }
 fn explanation(mut self, s: String) -> Self { self.text = s; self }
}
fn main() {
 for use_undrained in [false, true] {
  let mut sliding = Check { status: "numeric", text: String::new() };
  let (h_d, r_h): (f64, f64) = (100.0, 200.0);
  let footing = Footing { base_interface_reference: None, embedment: 0.0 };
  let interface_verified = false; let sliding_phi = 30.0;
""" + block + """
  println!("{}|{}", sliding.status, sliding.text);
 }
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
    file, exe = Path(d) / "interface.rs", Path(d) / "interface"
    file.write_text(rust)
    subprocess.run(["rustc", "--crate-name", "interface_witness", str(file), "-o", str(exe)], check=True)
    lines = subprocess.check_output([str(exe)], text=True).splitlines()
    for row, line in zip(rows, lines):
        status, text = line.split("|", 1)
        assert status == row["expectedStatus"], (row, line)
        if not row["undrained"]: assert "interface friction" in text
    assert len(rows) == len(lines)
    print("production status block: drained unverified with explanation; undrained retains numeric status")
if not any(generated.iterdir()): generated.rmdir()
