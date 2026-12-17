import json
import sqlite3
import sys
from pathlib import Path

fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
limits = fixture["limits"]
with sqlite3.connect(":memory:") as database:
    for row in fixture["cases"]:
        actual = database.execute(
            """SELECT CASE WHEN :entries > :maximumEntries THEN 'entries'
                            WHEN :depth > :maximumDepth THEN 'depth'
                            WHEN :manifests > :maximumManifests THEN 'manifests'
                            WHEN :fileBytes > :maximumFileBytes THEN 'file-bytes'
                            WHEN :readBytes > :maximumReadBytes THEN 'read-bytes'
                            WHEN :manifestBytes > :maximumManifestBytes THEN 'manifest-bytes'
                            WHEN :pathCharacters > :maximumMountedPathCharacters THEN 'mounted-path'
                            WHEN :mounts > :maximumMountedFiles THEN 'mounted-files'
                            ELSE 'ok' END""",
            {"pathCharacters": 0} | row | limits,
        ).fetchone()[0]
        assert actual == row["result"], (row["name"], actual)
        if "uncachedReadBytes" in row:
            within_budget = database.execute(
                "SELECT (? <= ?), (? > ?)",
                (row["readBytes"], limits["maximumReadBytes"], row["uncachedReadBytes"], limits["maximumReadBytes"]),
            ).fetchone()
            assert within_budget == (1, 1)
print(f"SQLite agrees for {len(fixture['cases'])} graph budget cases")
