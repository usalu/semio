"""🧪 Run the exact scheduler gate and an independent SQLite oracle."""
import csv
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
session = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session").resolve()
with (session / "🧪️tests/scheduler.tsv").open(encoding="utf-8", newline="") as fixture:
    rows = list(csv.DictReader(fixture, delimiter="\t"))
with sqlite3.connect(":memory:") as db:
    actual = db.execute(
        """
        WITH inputs AS (
            SELECT key, json_extract(value, '$.managed') = '1' AS managed,
                   json_extract(value, '$.held') = '1' AS held,
                   json_extract(value, '$.wrapper') = 'ok' AS wrapped,
                   json_extract(value, '$.start') = 'ok' AS starts
            FROM json_each(?)
        )
        SELECT CASE WHEN NOT (managed OR held) THEN 'unmanaged'
                    WHEN NOT wrapped THEN 'wrapper'
                    WHEN NOT (held OR starts) THEN 'broker'
                    ELSE 'managed' END,
               managed OR held, managed AND NOT held AND wrapped,
               held OR (managed AND wrapped AND starts)
        FROM inputs ORDER BY key
        """,
        (json.dumps(rows),),
    ).fetchall()
assert actual == [(row["result"], int(row["wrapperCalls"]), int(row["startCalls"]), int(row["brokerReady"])) for row in rows], actual
print(f"SQLite checked {len(rows)} scheduler decisions", flush=True)

with tempfile.TemporaryDirectory(prefix="csg-", dir=ticket / "🗑️generated") as temporary:
    folder = Path(temporary)
    source, test = folder / "test.rs", folder / "test"
    source.write_text(f"#[path = {json.dumps(str(session / '🛡️scheduler/🦀️.rs'), ensure_ascii=False)}] mod scheduler;\n", encoding="utf-8")
    environment = {**os.environ, "SDKROOT": sys.argv[2], "TMPDIR": temporary, "TMP": temporary, "TEMP": temporary}
    subprocess.run([sys.argv[1], "--edition=2021", "-Cdebuginfo=0", "--test", source, "-o", test], check=True, env=environment)
    subprocess.run([test, "--exact", "scheduler::broker_and_wrapper_must_be_ready_before_managed_cargo_can_start"], check=True, env=environment)
