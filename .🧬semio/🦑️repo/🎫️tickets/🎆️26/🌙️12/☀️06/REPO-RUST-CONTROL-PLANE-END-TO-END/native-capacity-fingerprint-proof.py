"""Verify the Rust fingerprint reader, numeric law, and focused patched source."""

from hashlib import sha256
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

compiler, sdk, capsule, identity, capacity = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
files = capsule / "files"
links = []
for name in ("serde", "serde_json", "semio_framework_hash"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive.with_suffix(".rmeta"), archive):
        digest = sha256()
        with path.open("rb") as stream:
            for block in iter(lambda: stream.read(65536), b""):
                digest.update(block)
        assert not path.is_symlink() and digest.hexdigest() == roster[path.name]
        links.append(f"--extern={name}={path}")

rows = json.loads((identity / "🧪️tests/🔣️observation.json").read_bytes())
scheduler = (identity / "../../../🗓️scheduler/🧬️schema/🔣️.json").resolve()
policy = json.loads(scheduler.read_bytes())["definitions"]["Policy"]["const"]
with sqlite3.connect(":memory:") as database:
    for row in rows["reservations"]:
        actual = database.execute("""
            WITH reservation AS (SELECT min(:maximum,max(1,coalesce(:asked,:maximum))) AS paid)
            SELECT paid,max(1,:entries*paid/:maximum) FROM reservation
        """, {"maximum":policy["fingerprintMegabytes"], "entries":policy["fingerprintEntries"], "asked":row["asked"]}).fetchone()
        assert actual == (row["booked"], row["entries"]), row
    for row in rows["walk"]:
        actual, = database.execute("""
          WITH entries(retained) AS (VALUES (0),(0),(0),(1),(1))
          SELECT CASE WHEN count(*)<=? THEN sum(retained) ELSE NULL END FROM entries
        """, (row["limit"],)).fetchone()
        assert actual == row["rows"], row
print(f"SQLite agreed on {len(rows['reservations'])+len(rows['walk'])} reservation and walk cases", flush=True)

generated = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="native-fingerprint-", dir=generated) as scratch:
    work = Path(scratch)
    wrapper = work / "law.rs"
    wrapper.write_text("#[path = " + json.dumps(str(identity / "directory.rs"), ensure_ascii=False) +
                       "] mod directory;\n", encoding="utf-8")
    output = work / "law"
    env = dict(os.environ, SDKROOT=str(sdk), TMPDIR=scratch, TMP=scratch, TEMP=scratch)
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    subprocess.run([compiler, "--edition=2024", "--test", wrapper, "-o", output,
                    f"-Ldependency={files}", *links, "-Zunstable-options",
                    "-Clinker-flavor=darwin-lld", f"-Clinker={target_lib.parent / 'bin/rust-lld'}"],
                   check=True, env=env)
    subprocess.run([output], check=True, env=env)
    for source in [identity / "🦀️.rs", capacity / "🦀️.rs", capacity / "fingerprint.rs",
                   capacity / "schedule.rs", capacity / "supervisor.rs"]:
        subprocess.run([compiler, "-Zunpretty=ast-tree", "--edition=2024", source],
                       env=env, stdout=subprocess.DEVNULL, check=True)
    subprocess.run(["git", "diff", "--check", "--", identity, capacity], check=True)
