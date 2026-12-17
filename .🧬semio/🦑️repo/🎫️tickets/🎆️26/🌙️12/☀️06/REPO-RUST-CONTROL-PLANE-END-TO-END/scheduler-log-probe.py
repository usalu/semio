"""🧪 Exercise production Rust task-log replay against the shared neutral fixture."""

import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib

workspace = Path.cwd()
ticket = Path(__file__).resolve().parent
modules = workspace / "🧰️framework/🔨️modules"
build = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
fixture = build / "🗓️scheduler/🧪️tests/🛫️single-flight/task-log.json"
task_log = build / "🧭️invocation/🗓️schedule/🔑️identity/📜️task-log/🦀️.rs"
members = [
    modules / "🔏️hash/📦️packages/🦀️rust/Cargo.toml",
    next((modules / "📁️filesystem").glob("*workspace/📦️packages/🦀️rust/Cargo.toml")),
]
workspace_edition = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]["package"]["edition"]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)


def rust_string(value):
    """🔤 Escape fixture text as a UTF-8 Rust string literal."""
    return json.dumps(value, ensure_ascii=False)


def rust_slice(values):
    """📜 Turn a fixture list into a Rust string slice."""
    return "&[" + ",".join(map(rust_string, values)) + "]"


def compile_rust(arguments, source=None):
    """🦀 Compile through the repository tool registry under the caller’s grant."""
    subprocess.run(
        ["repo", "tools", "exec", "--light", "rustc", "--", *arguments],
        input=source, text=True, check=True,
    )


rows = json.loads(fixture.read_text())["replay"]
cases = "\n".join(
    "(" + ", ".join((
        rust_string(row["identity"]),
        rust_string(row["text"]),
        rust_slice(row["read"]),
        rust_slice(row["flush"]),
        rust_string(row["tail"]),
    )) + "),"
    for row in rows
)
harness = f"""
#[path = {rust_string(str(task_log))}]
mod task_log;
use std::{{fs, path::PathBuf}};

fn main() {{
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let cases: &[(&str, &str, &[&str], &[&str], &str)] = &[{cases}];
    for &(identity, text, read, flush, tail) in cases {{
        let base = root.join(identity);
        fs::create_dir(&base).unwrap();
        let output = base.join("output.log");
        fs::write(&output, text).unwrap();
        let path = base.join("leader.log");
        let log = match identity {{
            "same-path" => output,
            "hard-link" => {{ fs::hard_link(output, &path).unwrap(); path }},
            "distinct-file" => {{ fs::write(&path, text).unwrap(); path }},
            _ => panic!("unknown replay fixture"),
        }};
        let mut follower = task_log::Follower::new(log, 3, Some(&base));
        assert_eq!(follower.read().iter().map(String::as_str).collect::<Vec<_>>(), read, "{{identity}}");
        assert_eq!(follower.flush().iter().map(String::as_str).collect::<Vec<_>>(), flush, "{{identity}}");
        assert_eq!(follower.tail(), tail, "{{identity}}");
        println!("{{identity}} passed");
    }}
}}
"""

with tempfile.TemporaryDirectory(prefix="scheduler-log-probe-", dir=generated) as scratch:
    directory = Path(scratch)
    search = ["-L", f"dependency={directory}"]
    dependencies = []
    for manifest in members:
        document = tomllib.loads(manifest.read_text())
        package = document["package"]
        name = package["name"].replace("-", "_")
        edition = package["edition"]
        if isinstance(edition, dict):
            edition = workspace_edition
        source = (manifest.parent / document["lib"]["path"]).resolve()
        output = directory / f"lib{name}.rlib"
        compile_rust([
            f"--edition={edition}", "--crate-name", name, "--crate-type=rlib",
            *search, *dependencies, str(source), "-o", str(output),
        ])
        dependencies.extend(["--extern", f"{name}={output}"])
    binary = directory / ("probe.exe" if os.name == "nt" else "probe")
    compile_rust(["--edition=2021", *search, *dependencies, "-", "-o", str(binary)], harness)
    subprocess.run([str(binary), str(directory)], check=True)
