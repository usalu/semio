"""🧪 Exercise the actual dependency-free OBJ boundary with the shared neutral cases."""

import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import tomllib

ROOT = Path.cwd()
TICKET = Path(__file__).parent
NATIVE = ROOT / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📥️import/🦀️.rs"
CASES = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-logical-lines.json"


def main():
    """🔬 Compile the isolated production helper with the pinned repo Rust tool."""
    source = NATIVE.read_text()
    current = "fn validate_obj_single_file(" in source
    start = source.index("fn validate_obj_single_file(" if current else "fn obj_external_library(")
    end = source.index("\n}", start) + len("\n}")
    helper = source[start:end]
    rows = json.loads(CASES.read_text())
    literal = lambda value: json.dumps(value, ensure_ascii=False)
    cases = ",\n".join(f"({literal(row['case'])},{literal(row['text'])},{literal(row['statement'] or 'accepted')})" for row in rows)
    call = ('validate_obj_single_file(text).err().unwrap_or_else(|| "accepted".into())' if current else
            'obj_external_library(text).map(|name| format!("external:{name}")).unwrap_or_else(|| "accepted".into())')
    harness = f'{helper}\n#[test] fn logical_lines() {{ for (name, text, expected) in [{cases}] {{ assert_eq!({call}, expected, "{{name}}"); }} }}'
    rust = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    with TemporaryDirectory(prefix="obj-", dir=TICKET / "🗑️generated") as directory:
        source_path = Path(directory) / "obj.rs"
        binary = Path(directory) / ("obj.exe" if os.name == "nt" else "obj")
        source_path.write_text(harness, encoding="utf-8")
        subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--",
                        "run", rust, "rustc", "--edition=2024", "--test",
                        str(source_path), "-o", str(binary)], check=True)
        subprocess.run([str(binary)], check=True)


if __name__ == "__main__":
    main()
