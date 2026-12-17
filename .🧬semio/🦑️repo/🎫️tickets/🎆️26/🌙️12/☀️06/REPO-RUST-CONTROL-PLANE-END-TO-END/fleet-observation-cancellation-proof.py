"""Verify the exact Rust fleet observation lifecycle and its neutral vectors."""

import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

compiler, context = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
cases = (context / "🧪️tests/🔣️.tsv").read_text().splitlines()[1:]
with sqlite3.connect(":memory:") as database:
    for row in cases:
        case, cancelled, busy, elapsed, expected = row.split("\t")
        observed, = database.execute("""
            SELECT CASE WHEN ? THEN 'cancelled' WHEN ? THEN 'deadline'
                        WHEN ? THEN 'blocked' ELSE 'read' END
        """, (int(cancelled), int(elapsed), int(busy))).fetchone()
        assert observed == expected, (case, observed, expected)
print(f"SQLite agreed on {len(cases)} fleet observation vectors", flush=True)

generated = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="fleet-observation-", dir=generated) as scratch:
    work = Path(scratch)
    binary = work / "collection-test"
    env = dict(os.environ, TMPDIR=scratch, TEMP=scratch, TMP=scratch)
    subprocess.run([compiler, "--edition=2024", "--test", context / "collection.rs", "-o", binary], env=env, check=True)
    subprocess.run([binary], env=env, check=True)
    readers = context.parent
    sources = [readers / path for path in [
        "🦀️.rs", "🔌️context/🦀️.rs", "📡️live/🦀️.rs", "🧪️tests/🦀️.rs",
        "🩺️workers/🦀️.rs", "🛡️memory/🦀️.rs", "🪟️rates/🦀️.rs", "🌊️backlog/🦀️.rs",
    ]]
    for source in sources:
        subprocess.run([compiler, "-Zunpretty=ast-tree", "--edition=2024", source],
                       env=env, stdout=subprocess.DEVNULL, check=True)
    subprocess.run(["git", "diff", "--check", "--", readers], check=True)
