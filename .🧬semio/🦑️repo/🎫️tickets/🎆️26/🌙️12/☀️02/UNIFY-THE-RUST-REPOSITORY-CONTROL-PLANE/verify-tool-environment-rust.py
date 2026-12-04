"""🦀 Check the tracked Rust environment functions with the ordinary CLI registry and neutral vectors."""
from pathlib import Path
import re
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
repo = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools"
process = root / "🧰️framework/🔨️modules/🏃️process/🧰️tools"
execution = (repo / "🚀️exec/🦀️.rs").read_text()
utilities = (repo / "🦀️.rs").read_text()
tests = (repo / "🚀️exec/🧪️tests/🦀️.rs").read_text()
fixture = process / "🌿️environment/🧪️tests/🔣️.json"
source = 'use serde_json::Value; use std::{collections::BTreeMap, ffi::OsString, path::{Path, PathBuf}};\n'
source += f'const REGISTRY: &str = include_str!(r"{process / "🔣️.json"}");\n'
source += "\n".join(re.findall(r"^fn (?:document|array|text)\([^\n]+", utilities, re.M)) + "\n"
source += execution[execution.index("fn owner(") if "fn owner(" in execution else execution.index("fn owner<'a>"):execution.index("fn delegated_rustup")]
source += execution[execution.index("fn wildcard"):execution.index("fn direct_bun_command")]
block = tests[tests.index("#[test]\nfn sanitizes_environment"):tests.index("#[test]\nfn owned_child_fixture")]
source += re.sub(r'include_str!\("[^"\n]+"\)', lambda _: f'include_str!(r"{fixture}")', block)
rustc, serde = map(Path, sys.argv[1:])
output = generated / "windows-tool-environment-test"
subprocess.run([rustc, "--test", "--edition=2021", "--extern", f"serde_json={serde}", "-L", f"dependency={serde.parent}", "-o", output, "-"], input=source, text=True, check=True)
subprocess.run([output], check=True)
