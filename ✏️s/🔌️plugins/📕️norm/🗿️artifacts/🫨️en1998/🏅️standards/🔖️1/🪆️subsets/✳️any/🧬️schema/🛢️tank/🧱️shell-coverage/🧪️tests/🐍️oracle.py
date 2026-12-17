import csv
import json
import sqlite3
import sys

connection = sqlite3.connect(":memory:")
connection.execute("create table section(id text, bottom real, top real, elastic text, plastic text, evidence text)")
output = {}
with open(sys.argv[1], encoding="utf-8", newline="") as source:
    for case in csv.DictReader(source, delimiter="\t"):
        connection.execute("delete from section")
        rows = [] if case["sections"] == "-" else [item.split(":") for item in case["sections"].split(";")]
        connection.executemany("insert into section values(?,?,?,?,?,?)", rows)
        facts = connection.execute("""with ordered as (
          select *, lag(top) over(order by bottom, top, id) previous from section
        ) select count(*), count(distinct id), min(bottom), max(top),
          sum(case when previous is not null and previous != bottom then 1 else 0 end),
          sum(case when top <= bottom then 1 else 0 end),
          sum(case when evidence != 'yes' then 1 else 0 end),
          sum(case when elastic = 'fail' then 1 else 0 end),
          sum(case when plastic = 'fail' then 1 else 0 end),
          sum(case when elastic = 'unverified' then 1 else 0 end),
          sum(case when plastic = 'unverified' then 1 else 0 end) from ordered""").fetchone()
        count, distinct, bottom, top, gaps, invalid, evidence, efail, pfail, eunknown, punknown = facts
        covered = bool(count and distinct == count and bottom == 0 and top == float(case["height"]) and not gaps and not invalid and case["source"] == "yes")
        elastic = "fail" if efail else "pass" if covered and not evidence and not eunknown else "unverified"
        plastic = "fail" if pfail else "pass" if covered and not punknown else "unverified"
        assert [elastic, plastic] == [case["elastic"], case["plastic"]], case["id"]
        output[case["id"]] = [elastic, plastic]
print(json.dumps(output, sort_keys=True))
