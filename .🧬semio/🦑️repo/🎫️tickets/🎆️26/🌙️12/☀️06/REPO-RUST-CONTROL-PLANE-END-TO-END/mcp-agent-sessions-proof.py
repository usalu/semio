"""Verify the current MCP session-flight owner with retained Rust artifacts."""

from hashlib import file_digest
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile


ticket = Path(__file__).parent.resolve()
compiler, sdk, capsule = [Path(argument).resolve(strict=True) for argument in sys.argv[1:]]
files = capsule / "files"
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
links = []
for name in ("serde", "serde_json"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive.with_suffix(".rmeta"), archive):
        with path.open("rb") as stream:
            assert not path.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[path.name]
        links.append(f"--extern={name}={path}")

runner = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🔨️build-runner").resolve(strict=True)
fixture = json.loads((runner / "agent-sessions.json").read_bytes())
with sqlite3.connect(":memory:") as database:
    groups, = database.execute("""
        SELECT COUNT(*) FROM (SELECT DISTINCT value->>'root', value->'argv' FROM json_each(?))
    """, (json.dumps(fixture["rows"]),)).fetchone()
    assert groups == fixture["opens"]
    flights = database.execute("""
        SELECT CASE WHEN value->>'leader' = 'cancelled' THEN 2 ELSE 1 END,
               CASE value->>'leader' WHEN 'cancelled' THEN 'reopened'
                   WHEN 'success' THEN 'opened' ELSE 'refused' END
        FROM json_each(?)
    """, (json.dumps(fixture["flights"]),)).fetchall()
    assert flights == [(row["opens"], row["follower"]) for row in fixture["flights"]]
print(f"SQLite verified {len(fixture['rows'])} identity vectors and {len(flights)} shared-flight outcomes", flush=True)

with tempfile.TemporaryDirectory(prefix="mcp-sessions-", dir=ticket / "🗑️generated") as temporary:
    scratch = Path(temporary)
    wrapper = scratch / "law.rs"
    source = (runner / "🦀️.rs").read_text()
    start = source.index("#[derive(Clone)]\nstruct Agent {")
    end = source.index("\n}", start) + 2
    wrapper.write_text("#[allow(dead_code)]\n" + source[start:end] + "\n#[path = "
                       + json.dumps(str(runner / "agent_sessions.rs"), ensure_ascii=False)
                       + "] mod agent_sessions;\n", encoding="utf-8")
    output = scratch / "law"
    environment = dict(os.environ, SDKROOT=str(sdk), TMPDIR=temporary, TMP=temporary, TEMP=temporary)
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target_lib.parent / "bin/rust-lld"
    subprocess.run([compiler, "--edition=2021", "--test", wrapper, "-o", output,
                    f"-Ldependency={files}", *links, "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                    f"-Clinker={linker}"], check=True, env=environment)
    subprocess.run([output], check=True, env=environment)
