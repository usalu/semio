"""Verify Windows allocation records and cross-check the exact physical workspace implementation."""

import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

compiler, workspace, hashes, disk = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
cases = json.loads((workspace / "📏️allocation/🧪️tests/windows-allocation.json").read_bytes())
with sqlite3.connect(":memory:") as database:
    for row in cases["streams"]:
        actual, = database.execute("""
          WITH entries AS (
            SELECT key AS position, value->>'$.size' AS logical, value->>'$.bytes' AS allocated,
                24+coalesce(value->>'$.nameBytes',2*(value->>'$.nameUnits')) AS need,
                ((24+2*(value->>'$.nameUnits')+7)/8)*8 AS span,
                value->>'$.next' AS offset FROM json_each(:rows)
          ), layout AS (
            SELECT *,coalesce(sum(span) OVER (ORDER BY position ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING),0) AS start
            FROM entries
          )
          SELECT CASE WHEN sum(logical<0 OR allocated<0 OR need%2<>0
                       OR coalesce(offset,span)%8<>0 OR coalesce(offset,span)<need
                       OR start+need>coalesce(:cut,2147483647))>0 THEN NULL ELSE sum(allocated) END
          FROM layout
        """, {"rows":json.dumps(row["rows"]), "cut":row.get("cut")}).fetchone()
        assert actual == row["expected"], row
    for row in cases["standard"]:
        actual, = database.execute(
            "SELECT :allocation>=0 AND :size>=0 AND :links>0 AND :pending=0 AND :directory IN (0,1)", row,
        ).fetchone()
        assert bool(actual) == row["valid"], row
print(f"SQLite agreed on {sum(map(len,cases.values()))} Windows allocation record cases", flush=True)

generated = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="win-allocation-", dir=generated) as scratch:
    output = Path(scratch)
    env = dict(os.environ, TMPDIR=scratch, TEMP=scratch, TMP=scratch,
               CARGO_MANIFEST_DIR=str(workspace / "📦️packages/🦀️rust"))
    for target in ("x86_64-pc-windows-gnu", "x86_64-pc-windows-gnullvm", "x86_64-unknown-linux-gnu"):
        artefacts = output / target
        artefacts.mkdir()
        metadata = artefacts / "libsemio_framework_hash.rmeta"
        subprocess.run([compiler, "--target", target, "--edition=2021", "--crate-type=rlib", "--emit=metadata",
                        "--crate-name", "semio_framework_hash", hashes / "🦀️.rs", "-o", metadata], env=env, check=True)
        subprocess.run([compiler, "--target", target, "--edition=2021", "--crate-type=rlib", "--emit=metadata",
                        "--crate-name", "semio_framework_filesystem_workspace", workspace / "🦀️.rs",
                        f"--extern=semio_framework_hash={metadata}", "-o", artefacts / "libworkspace.rmeta"], env=env, check=True)
        print(f"Cross-checked exact workspace source for {target}", flush=True)
    for source in [disk / "🦀️.rs", disk / "physical.rs", disk / "../../🧹️cache-gc/📋️status/🦀️.rs"]:
        subprocess.run([compiler, "-Zunpretty=ast-tree", "--edition=2021", source],
                       env=env, stdout=subprocess.DEVNULL, check=True)
