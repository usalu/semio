"""🐍️ Verifies the neutral doctor daemon fixture with SQLite and shlex."""

import json
import pathlib
import shlex
import sqlite3
import sys

vectors = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))["cases"]
policy = json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))["eventDaemons"]
with sqlite3.connect(":memory:") as database:
    database.create_function(
        "executable", 1, lambda command: pathlib.PurePosixPath(next(iter(shlex.split(command)), "")).name
    )
    for case in vectors:
        rows = database.execute(
            """WITH procs AS (
                SELECT key, executable(value ->> 'command') AS program,
                    value ->> 'pid' AS pid, value ->> 'rssMegabytes' AS rss,
                    value ->> 'cpuPercent' AS cpu
                FROM json_each(?) WHERE ? = 'darwin'
            )
            SELECT json_object('program', program, 'pid', pid, 'rssMegabytes', rss, 'cpuPercent', cpu),
                CASE WHEN rss >= ? THEN 'error' WHEN rss >= ? OR cpu >= ? THEN 'warn' END, program
            FROM procs WHERE program IN (SELECT value FROM json_each(?))
            ORDER BY CAST(key AS INTEGER)""",
            (
                json.dumps(case["processes"]),
                case["platform"],
                policy["rssErrorMegabytes"],
                policy["rssWarnMegabytes"],
                policy["cpuWarnPercent"],
                json.dumps(policy["programs"]),
            ),
        ).fetchall()
        facts = [json.loads(row) for row, _, _ in rows] if case["platform"] == "darwin" else None
        findings = [["host.event-daemon-heavy", severity, program] for _, severity, program in rows if severity]
        assert {"facts": facts, "findings": findings} == case["expect"], case["name"]
print(f"{len(vectors)} daemon fixture cases match")
