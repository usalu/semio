"""🧾️ Run the native Tender text projection laws against the compiled Tender model."""
import json
import os
from pathlib import Path
import re
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
viewer = Path("✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/👁️viewer/🦀️.rs")
source = viewer.read_text()
preview = source[source.index("pub fn money("):source.index("/// 📄️ Renders the requested page windows")]
tests = source[source.index("#[cfg(test)]"):]
tests = tests.replace('path = "🧪️fixture.rs"', "path = " + json.dumps(str((viewer.parent / "🧪️fixture.rs").resolve()), ensure_ascii=False))
tests = re.sub(
    r'include_str!\("([^"\n]+)"\)',
    lambda match: "include_str!(" + json.dumps(str((viewer.parent / match[1]).resolve()), ensure_ascii=False) + ")",
    tests,
)

assembly_boundary = """
use semio_tendering::{Item, Kind, Provisional, Tender, Totals};
use std::fmt::Write;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Locale { En, De }
#[derive(Debug)]
pub struct PluginAssemblyError;
impl PluginAssemblyError {
    fn new(_: &str, _: String) -> Self { Self }
}
type UiAssemblyResult<T> = Result<T, PluginAssemblyError>;
pub struct DocumentPage { pub text: String }
pub struct DocumentView { pub pages: Vec<DocumentPage> }
"""

project = generated / "native-preview"
project.mkdir(parents=True, exist_ok=True)
(project / "lib.rs").write_text(assembly_boundary + preview + tests)
manifest = project / "Cargo.toml"
tender = viewer.parent.parent / "📦️packages/🦀️rust"
manifest.write_text(f"""
[package]
name = "native-preview-laws"
version = "0.1.0"
edition = "2021"

[workspace]

[lib]
path = "lib.rs"

[dependencies]
semio-tendering = {{ path = {json.dumps(str(tender.resolve()), ensure_ascii=False)} }}
serde_json = "1"
""")
subprocess.run([
    "sh", str(ticket / "native-types-cargo.sh"), "test", "--offline", "-j1", "--manifest-path", str(manifest), "--lib",
], env={
    **os.environ,
    "NATIVE_TYPES_TARGET": str((generated / "native-types/tendering").resolve()),
    "CARGO_PROFILE_DEV_DEBUG": "0",
    "CARGO_PROFILE_TEST_DEBUG": "0",
    "CARGO_INCREMENTAL": "0",
}, check=True)
