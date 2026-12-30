"""🧪 Exercise the actual worksheet-name policy against the neutral cases."""

import json
import pathlib
import subprocess
import sys
import tempfile

ticket = pathlib.Path(__file__).parent
policy, fixture = (pathlib.Path(arg).resolve() for arg in sys.argv[1:])
cases = json.loads(fixture.read_text())
entries = []
for case in cases:
    for operation in ("insert", "rename"):
        expected = case.get("insertResult", case["result"]) if operation == "insert" else case["result"]
        names = [name for name in case["sheets"] if operation == "insert" or name != case["rename"]]
        entries.append("\t".join((expected, case["name"], *names)))

source = r"""
#[path = "policy.rs"]
mod policy;

use policy::{WorksheetNameError, validate_worksheet_name};
use std::io::{self, BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut fields = line.split('\t');
        let expected = fields.next().unwrap();
        let name = fields.next().unwrap();
        let actual = match validate_worksheet_name(name, fields) {
            Ok(()) => "applied",
            Err(WorksheetNameError::Invalid) => "invalid",
            Err(WorksheetNameError::Duplicate) => "duplicate",
        };
        assert_eq!(actual, expected, "{name:?}");
    }
}
"""
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    title = policy.parents[2] / "🗣️vocabulary/worksheet-title.rs"
    imports = f'#[path = {json.dumps(str(title), ensure_ascii=False)}] mod worksheet_title;\nuse worksheet_title::{{WorksheetTitleCursor, WorksheetTitleStep}};\n'
    path.write_text(imports + source.replace('"policy.rs"', json.dumps(str(policy), ensure_ascii=False)))
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-W", "dead-code", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], input="\n".join(entries) + "\n", text=True, check=True)
print(f"Live Rust worksheet-name policy matched {len(entries)} cases")
