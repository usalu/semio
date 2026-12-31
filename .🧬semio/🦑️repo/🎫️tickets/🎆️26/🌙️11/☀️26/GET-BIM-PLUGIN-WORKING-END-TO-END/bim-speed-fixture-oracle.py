"""🧮 Checks the applied fixture-selection vectors with an independent SQLite query."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("bim-speed-fixture.vectors.json").read_text())["cases"]
with sqlite3.connect(":memory:") as db:
    for case in cases:
        row = db.execute("""
            with witness as (
              select case :target when 'empty' then '__none__' else :target end as id
            )
            select case when :start = id then
                          json_array(case id when 'house' then 'office' else 'house' end, id)
                        else json_array(id) end,
                   2 + (:start = id),
                   case when :after <= :before then 'advance'
                        when :actual <> id then 'selection' end
            from witness
        """, dict(case, actual=case["start"] if case.get("error") == "selection" else case["pick"][-1])).fetchone()
        assert (json.loads(row[0]), row[1], row[2]) == (case["pick"], case["before"], case.get("error")), case["name"]
print(f"{len(cases)} fixture selection vectors agree with SQLite")
