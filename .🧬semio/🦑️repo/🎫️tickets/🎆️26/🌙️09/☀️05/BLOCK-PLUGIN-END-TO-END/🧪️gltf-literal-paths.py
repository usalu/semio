"""📎 Verify the live Rust glTF path boundary against shared selection vectors."""
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from urllib.parse import unquote, urlsplit

io = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io")
fixture = json.loads((io / "📥️import/🧪️tests/file-set-literal-names.json").read_text())
module = (io / "🔗️uri/🦀️.rs").resolve()
literal = lambda value: json.dumps(value, ensure_ascii=False)
checks = [
    f"assert!(paths::is_literal_resource_path({literal(fixture['documentFile'])}));",
    'assert!(!paths::is_literal_resource_path("../mesh.bin"));',
    'assert!(!paths::is_literal_resource_path("nested//mesh.bin"));',
    'assert!(!paths::is_literal_resource_path("nested/./mesh.bin"));',
    'assert!(!paths::is_literal_resource_path("/mesh.bin"));',
]
for reference in fixture["references"]:
    uri, name = reference["uri"], reference["file"]
    assert unquote(urlsplit(uri).path) == name
    checks.append(f"assert_eq!(paths::resolve_relative_uri({literal(uri)}).as_deref(), Ok({literal(name)}));")
    checks.append(f"assert!(paths::is_literal_resource_path({literal(name)}));")
for uri in fixture["refused"]:
    checks.append(f"assert!(paths::resolve_relative_uri({literal(uri)}).is_err());")
generated = Path(__file__).parent / "🗑️generated"
with TemporaryDirectory(prefix="gltf-path-", dir=generated) as scratch:
    path = Path(scratch)
    rust = path / "verify.rs"
    rust.write_text(f"mod paths {{ #[path = {literal(str(module))}] mod uri; pub use uri::*; }} fn main() {{ {''.join(checks)} }}")
    executable = path / ("verify.exe" if os.name == "nt" else "verify")
    compiler = os.environ.get("SEMIO_GLTFLITERAL_RUSTC")
    if compiler is None:
        command = ["repo", "tools", "exec", "--light", "rustc", "--"]
    else:
        command = ["repo", "capacity", "run", "--memory=256", "--cpu=1", "--", compiler]
    subprocess.run([*command, "--edition=2024", "-A", "dead_code", str(rust), "-o", str(executable)], check=True)
    subprocess.run([executable], check=True)
print("Live Rust path code and Python urllib agreed on the literal companion fixtures and the Rust path refusals passed.")
