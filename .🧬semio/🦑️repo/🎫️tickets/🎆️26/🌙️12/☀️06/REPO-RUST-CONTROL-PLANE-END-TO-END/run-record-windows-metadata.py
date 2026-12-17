"""🪟 Check the exact Windows private-directory and serve adapter sources without linking or executing."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("--execute", action="store_true")
cli.add_argument("--workspace", type=Path, default=Path.cwd())
args = cli.parse_args()
root = args.workspace.resolve()
kit = root / "🧰️framework/🔨️modules/📁️filesystem/🔐️private-directory/🪟️windows/🦀️.rs"
serve = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/🥾️supervisor/📓️journal/🔐️directory/🦀️.rs"
assert kit.is_file() and serve.is_file()
assert "CreateDirectoryW" in kit.read_text()
assert "Directory::create_at" in (serve.parent / "🪟️windows/🦀️.rs").read_text()
if not args.execute:
    print("Prepared exact Win32 custody sources. No compiler started.")
    raise SystemExit(0)

def literal(path):
    return json.dumps(str(path), ensure_ascii=False)

harness = f"""
#[path = {literal(kit)}]
mod run_record_custody;
#[path = {literal(serve)}]
mod serve_journal_directory;
pub fn exercise(path: &std::path::Path) -> std::io::Result<()> {{
    use std::io::Write;
    let run = run_record_custody::Directory::create_at(path)?;
    let mut log = run.create_append("output.log")?;
    log.write_all(b"owner output")?;
    drop(log);
    run.open_append("output.log")?;
    run.file("run.json.tmp")?;
    run.publish("run.json.tmp", "run.json", true)?;
    run.open_read("run.json")?;
    let serve = serve_journal_directory::Directory::open(path)?;
    serve.read_bounded("run.json", 100)?;
    Ok(())
}}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="win-acl-", dir=generated) as scratch:
    output = Path(scratch) / "probe.rmeta"
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "--crate-type=lib",
                    "--target=x86_64-pc-windows-gnu", "--emit=metadata", "-A", "dead_code", "-", "-o", output],
                   input=harness, text=True, cwd=root, check=True)
    assert output.is_file() and output.stat().st_size
    print("Windows target metadata emitted; no linking or runtime execution.")
