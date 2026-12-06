"""🗜️ Test both ZIP methods with the production native picker and raw inflater in isolation."""

import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib
from zipfile import ZIP_DEFLATED, ZIP_STORED, ZipFile


ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
framework = root / "🧰️framework"
os_modules = framework / "🛍️products/💻️os/🔨️modules"
deflate = framework / "🔨️modules/🗜️deflate"
fixture = os_modules / "📺️renderer/🧑‍🎨engine/🧪️tests/🗜️package-routing/🧫️fixtures/🔣️.json"
cases = json.loads(fixture.read_text(encoding="utf-8"))
toolchain = tomllib.loads((root / "rust-toolchain.toml").read_text(encoding="utf-8"))["toolchain"]["channel"]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)

def rust_string(value):
    return json.dumps(str(value), ensure_ascii=False)

def archive(row, method):
    if "raw" in row:
        return row["raw"].encode("latin-1")
    output = io.BytesIO()
    with ZipFile(output, "w", method) as zip_file:
        pad = row.get("padPart", {})
        for name, text in row["entries"].items():
            if name == pad.get("path"):
                text += f"<!-- {'x' * pad['bytes']} -->"
            zip_file.writestr(name, text)
    return output.getvalue()[: -row["cutTail"] if "cutTail" in row else None]

with tempfile.TemporaryDirectory(prefix="pick-", dir=generated) as scratch:
    work = Path(scratch)
    assertions = []
    for method in (ZIP_STORED, ZIP_DEFLATED):
        for index, row in enumerate(cases["cases"]):
            filename = f"{method}-{index}.zip"
            (work / filename).write_bytes(archive(row, method))
            expected = row["verdict"].get("artifactRef")
            if row["verdict"]["kind"] == "mismatch":
                verdict = "PackageVerdict::Mismatch"
            else:
                reference = f"Some({rust_string(expected)}.into())" if expected else "None"
                verdict = f"PackageVerdict::Match {{ artifact_ref: {reference} }}"
            assertions.append(f'assert_eq!(inspect_package(&Bytes(include_bytes!("{filename}")), &claim), Ok({verdict}), {rust_string(row["id"])});')
    types = ", ".join(f"{rust_string(value)}.into()" for value in cases["claim"]["mainPartContentTypes"])
    dialects = ", ".join("PackageDialect { artifact_ref: " + rust_string(row["artifactRef"]) + ".into(), namespace: " + rust_string(row["namespace"]) + ".into() }" for row in cases["claim"]["dialects"])
    modules = "\n".join(f"#[path = {rust_string(deflate / folder / '🦀️.rs')}] mod {alias}; use {alias}::*;" for folder, alias in [
        ("📋️errors-and-tables", "errors"), ("🔁️bit-io-and-huffman", "bits"), ("🧱️inflate-state", "inflate_state"), ("🚰️inflater", "inflater"),
    ])
    (work / "picker.rs").write_text(f'''
extern crate self as semio_framework_deflate;
extern crate self as semio_framework_value;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueRefusalKind {{ AllocationFailed, InvariantViolated, OwnershipLimit }}
#[derive(Default)]
pub struct RetirementDemand {{ pub release_bytes: usize, pub depth: usize }}
{modules}
#[path = {rust_string(os_modules / '🚪️io/🗜️package-sniff/🦀️.rs')}]
mod picker;
use picker::*;
struct Bytes(&'static [u8]);
impl PackageSource for Bytes {{
    fn size(&self) -> u64 {{ self.0.len() as u64 }}
    fn read(&self, start: u64, end: u64) -> Option<Vec<u8>> {{
        self.0.get(start as usize..end as usize).map(<[u8]>::to_vec)
    }}
    fn cancelled(&self) -> bool {{ false }}
}}
fn main() {{
    let claim = PackageClaim {{ main_part_content_types: vec![{types}], dialects: vec![{dialects}] }};
    {' '.join(assertions)}
    println!("{len(assertions)} native picker cases passed with the production raw inflater");
}}
''', encoding="utf-8")
    executable = work / ("picker.exe" if os.name == "nt" else "picker")
    subprocess.run(["repo", "tools", "exec", "rustup", "--", "run", toolchain, "rustc", "--edition=2021", "-Awarnings", str(work / "picker.rs"), "-o", str(executable)], cwd=root, check=True)
    subprocess.run([str(executable)], cwd=work, check=True)
