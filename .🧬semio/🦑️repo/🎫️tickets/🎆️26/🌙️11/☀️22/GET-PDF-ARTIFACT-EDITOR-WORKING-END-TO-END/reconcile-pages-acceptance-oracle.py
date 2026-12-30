"""🔍️ Verify the release result contract using independent SQLite constraints."""
import json
from pathlib import Path
import sqlite3

cases = json.loads(Path(__file__).with_name("reconcile-pages-acceptance-cases.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as connection:
    for case in cases:
        report = None if case.get("missing") else {
            "site": case.get("site", "exact"),
            "interrupted": case.get("interrupted", False),
            "results": case["reported"],
        }
        accepted, = connection.execute("""
            with expected as (select key as pos, value as name from json_each(?)),
                 reported as (
                     select key as pos, json_extract(value, '$[0]') as name, json_extract(value, '$[1]') as exit_code
                     from json_each(?, '$.results')
                 )
            select json_extract(?1, '$') is not null
                   and json_extract(?2, '$.site') is 'exact'
                   and json_type(?2, '$.interrupted') is 'false'
                   and (select count(*) from reported) = (select count(*) from expected)
                   and not exists (
                       select 1 from expected left join reported using (pos)
                       where reported.name is not expected.name or reported.exit_code is not 0
                   )
        """, (json.dumps(case["jobs"]), json.dumps(report))).fetchone()
        assert bool(accepted) == case["pass"], case["name"]
print(f"{len(cases)} independent SQLite acceptance cases passed.")
