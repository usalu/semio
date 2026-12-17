"""🔬 Compare the broker's Warden lifecycle policy with SQLite."""
import csv
import json
import os
from pathlib import Path
import runpy
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
broker = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker").resolve()
with (broker / "🧪️tests/🔣️warden.tsv").open(encoding="utf-8", newline="") as fixture:
    rows = list(csv.DictReader(fixture, delimiter="\t"))
with sqlite3.connect(":memory:") as db:
    actual = db.execute(
        """
        WITH RECURSIVE inputs AS (
            SELECT key AS step, CAST(json_extract(value, '$.brokerStart') AS INTEGER) AS began,
                   CAST(json_extract(value, '$.now') AS INTEGER) AS now,
                   CAST(json_extract(value, '$.maximumAge') AS INTEGER) AS age,
                   CAST(NULLIF(json_extract(value, '$.publication'), '-') AS INTEGER) AS stamp
            FROM json_each(?)
        ), results(step, latest, decision) AS (
            SELECT -1, NULL, NULL
            UNION ALL
            SELECT i.step,
                   CASE WHEN i.stamp BETWEEN MAX(i.began, i.now-i.age, COALESCE(r.latest, 0)) AND i.now
                        THEN i.stamp ELSE r.latest END,
                   CASE WHEN i.stamp BETWEEN MAX(i.now-i.age, COALESCE(r.latest, 0)) AND i.now THEN 'observed'
                        WHEN r.latest IS NOT NULL THEN 'lost' ELSE 'bootstrap' END
            FROM inputs i JOIN results r ON i.step = r.step+1
        )
        SELECT decision FROM results WHERE step >= 0 ORDER BY step
        """,
        (json.dumps(rows),),
    ).fetchall()
assert actual == [(row["decision"],) for row in rows], actual
print(f"SQLite checked {len(rows)} Warden observations", flush=True)
runpy.run_path(str(ticket / "native-compiler-stall-pressure-oracle.py"))
with tempfile.TemporaryDirectory(prefix="cwp-", dir=ticket / "🗑️generated") as temporary:
    folder = Path(temporary)
    source, test = folder / "test.rs", folder / "test"
    source.write_text(f"#[path = {json.dumps(str(broker / '🛡️warden/🦀️.rs'), ensure_ascii=False)}] mod warden;\n", encoding="utf-8")
    environment = {**os.environ, "SDKROOT": sys.argv[2], "TMPDIR": temporary, "TMP": temporary, "TEMP": temporary}
    subprocess.run([sys.argv[1], "--edition=2021", "-Cdebuginfo=0", "--test", source, "-o", test], check=True, env=environment)
    subprocess.run([test, "--exact", "warden::cold_bootstrap_and_lost_telemetry_follow_the_publication_sequence"], check=True, env=environment)
    for candidate in (broker / "🦀️.rs", broker / "🧪️tests/🦀️.rs"):
        subprocess.run([sys.argv[1], "--edition=2021", "--crate-name", "syntax_check", "-Zparse-crate-root-only", candidate], check=True, env=environment)
