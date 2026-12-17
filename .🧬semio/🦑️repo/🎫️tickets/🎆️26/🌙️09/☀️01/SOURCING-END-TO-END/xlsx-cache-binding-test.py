"""🧮 Check exact XLSX cache method binding and independent storage decisions."""

import json
from pathlib import Path
import sqlite3
import subprocess
import sys
import tomllib

ticket = Path(__file__).parent
live = Path.cwd()
old = Path(sys.argv[1])
work = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️reference-work")
cases = json.loads((ticket / "xlsx-cache-binding-cases.json").read_text())["cases"]
generated = ticket / "🗑️generated" / "xlsx-cache-method"
generated.mkdir(parents=True, exist_ok=True)
toolchain = tomllib.loads((live / "rust-toolchain.toml").read_text())["toolchain"]["channel"]

with sqlite3.connect(":memory:") as sql:
    for case in cases:
        fields = tuple(case[key] for key in ("cache", "rows", "error"))
        (oracle,) = sql.execute("SELECT CASE WHEN ? THEN (? OR ?) ELSE 0 END", fields).fetchone()
        assert bool(oracle) is case["pending"], case["name"]

def method(file, name):
    lines = [line.strip() for line in file.read_text().splitlines() if f"fn {name}(" in line]
    assert len(lines) == 1
    return lines[0]

def literal(value):
    return str(value).lower()

def build(directory, name):
    reference = directory / work
    cache = method(reference / "cache.rs", "has_pending_storage")
    singleton = method(reference / "singleton-cache-work.rs", "has_pending_cache_storage")
    source = generated / f"{name}.rs"
    binary = generated / (f"{name}.exe" if sys.platform == "win32" else name)
    vectors = []
    for case in cases:
        flags = ", ".join(literal(case[key]) for key in ("cache", "rows", "error"))
        vectors.append(
            f'assert_eq!(reference_work::check({flags}), {literal(case["pending"])}, '
            f'{json.dumps(case["name"])});'
        )
    source.write_text(f"""
mod reference_work {{
    mod cache {{
        pub(super) struct ScalarCacheRows {{
            pub(super) rows: Option<Vec<()>>,
            pub(super) error: Option<String>,
        }}
        impl ScalarCacheRows {{ {cache} }}
    }}
    use cache::ScalarCacheRows;
    struct SingletonCacheWork {{ cache: Option<ScalarCacheRows> }}
    impl SingletonCacheWork {{ {singleton} }}
    pub(super) fn check(cache: bool, rows: bool, error: bool) -> bool {{
        SingletonCacheWork {{
            cache: cache.then(|| ScalarCacheRows {{
                rows: rows.then(Vec::new),
                error: error.then(String::new),
            }}),
        }}.has_pending_cache_storage()
    }}
}}
fn main() {{ {" ".join(vectors)} }}
""")
    command = [
        "repo", "tools", "exec", "--light", "rustup", "--",
        "run", toolchain, "rustc", "--edition=2021", str(source), "-o", str(binary),
    ]
    return subprocess.run(command, capture_output=True, text=True, timeout=30), binary

red, _ = build(old, "red")
assert red.returncode != 0 and "E0599" in red.stderr and "has_unpublished_storage" in red.stderr, red.stderr
green, binary = build(live, "green")
assert green.returncode == 0, green.stderr
subprocess.run([str(binary.resolve())], check=True, timeout=10)
print(f"Retained input reproduced E0599. Current exact methods matched SQLite on {len(cases)} cases.")
