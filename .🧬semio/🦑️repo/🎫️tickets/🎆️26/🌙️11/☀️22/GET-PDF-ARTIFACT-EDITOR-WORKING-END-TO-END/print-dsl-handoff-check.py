from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
export = (Path(sys.argv[1]) / "📤️export/🦀️.rs").read_text()
value = Path("🧰️framework/🔨️modules/🌱️value/🌳️intrinsic/🦀️.rs").read_text()
form = re.search(r"pub enum DslValue \{[\s\S]+?\n\}", value)[0]
method = re.search(r"^fn print_pages_effect\([\s\S]+?^\}", export, re.M)[0]
native = re.search(r"^    fn print_handoff_moves_each_svg_string_storage\([\s\S]+?^    \}", export, re.M)[0]
command_id = re.search(r"^pub const PRINT_COMMAND_ID: [^\n]+", export, re.M)[0]
shim = """
extern crate self as semio_framework_value;
extern crate self as semio_plugin;
pub enum Number {}
pub enum Effect { ReplayShellCommand { action_id: String, args: Option<DslValue> } }
"""
driver = """
fn main() {
    print_handoff_moves_each_svg_string_storage();
    let input = vec!["<svg><text>First</text></svg>".into(), "<svg>Second &amp; café</svg>".into(), "<svg><text>First</text></svg>".into()];
    let Effect::ReplayShellCommand { action_id, args: Some(DslValue::Object(fields)) } = print_pages_effect(input) else { panic!("shape") };
    let [(field, DslValue::Array(pages))] = fields.as_slice() else { panic!("page array") };
    println!("{action_id}\\n{field}");
    for page in pages {
        let DslValue::String(svg) = page else { panic!("page string") };
        println!("{svg}");
    }
}
"""
with tempfile.TemporaryDirectory(prefix="print-dsl-", dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    source = root / "proof.rs"
    source.write_text("\n".join([shim, form, command_id, method, native, driver]))
    build = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(source)]
    binary = root / ("proof.exe" if sys.platform == "win32" else "proof")
    subprocess.run(build + ["-o", str(binary)], check=True)
    actual = subprocess.check_output([str(binary)], text=True, encoding="utf-8").splitlines()
    subprocess.run(build + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(root / "proof.rmeta")], check=True)
expected = json.loads((ticket / "print-dsl-handoff.json").read_text())
assert actual == [expected["command"], "pages", *expected["pages"]], actual
print("Mounted print handoff reuses the tested page allocations and matches the independent JSON shape and UTF-8 order")
