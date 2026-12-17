"""🧾 Exercise the production receipt decoder and native argument selector with authenticated Rust archives."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent.resolve()
compiler, sdk, capsule = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
files = capsule / "files"
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
links = []
for name in ("serde", "serde_json"):
    archive, = files.glob("lib" + name + "-*.rlib")
    for item in (archive, archive.with_suffix(".rmeta")):
        with item.open("rb") as stream:
            assert not item.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[item.name]
        links.append(f"--extern={name}={item}")

module = (Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/") / "📚️library/🏗️build/🧹️cache-gc/📋️status/🎬️tasks").resolve(strict=True)
engine = (module / "../../../🔧️tools/🐙️semio").resolve(strict=True)
source = (module / "🦀️.rs").read_text()
selector = source[source.index("static ENGINE_SCHEMA"):source.index("/// 📋️ Keeps custom registered entry")]
tests = source[source.index("    #[test]\n    fn public_arguments"):source.index("    #[test]\n    fn storage_choices")]
tests = tests.replace('include_str!("🧪️tests/🔣️.json")',
                      f'include_str!({json.dumps(str(module / "🧪️tests/🔣️.json"), ensure_ascii=False)})')
tests = tests.replace('include_str!("../../../🔧️tools/🐙️semio/🧪️tests/action-receipt.json")',
                      f'include_str!({json.dumps(str(engine / "🧪️tests/action-receipt.json"), ensure_ascii=False)})')
quote = lambda path: json.dumps(str(path), ensure_ascii=False)
harness = f"""
#[path={quote(module / 'receipt.rs')}] mod receipt;
use receipt::{{ReceiptRequest, matches_entry}};
use serde_json::Value;
use std::sync::LazyLock;
const ENGINE: &[u8] = include_bytes!({quote(engine / '🧬️schema/🔣️.json')});
const SCHEMA: &str = include_str!({quote(module / '🔣️.json')});
static PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).unwrap()["definitions"]["Protocol"]["const"].take());
{selector}
{tests}
"""

with tempfile.TemporaryDirectory(prefix="receipt-", dir=ticket / "🗑️generated") as temporary:
    executable = Path(temporary) / "law"
    law = Path(temporary) / "law.rs"
    law.write_text(harness)
    env = {**os.environ, "SDKROOT": str(sdk), "TMPDIR": temporary, "TMP": temporary, "TEMP": temporary}
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target_lib.parent / "bin/rust-lld"
    subprocess.run([compiler, "--edition=2021", "--test", law, "-o", executable,
                    "-Ldependency=" + str(files), *links, "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                    "-Clinker=" + str(linker)], check=True, env=env)
    subprocess.run([executable], check=True, env=env)
