import json
import sqlite3
import sys
from pathlib import Path

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
policy = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
blockers = json.loads(Path(sys.argv[3]).read_text(encoding="utf-8"))["blockingRefusals"]
db = sqlite3.connect(":memory:")
sql = '''
select id, coalesce(
    age >= 0 and age < :offline and origin = 'g1-peer' and version = 1
    and state = 'ready' and is_ready and platform = 'windows'
    and not (refreshing and age >= :refresh_limit)
    and (refusal is null or refusal not in (select value from json_each(:blockers)))
    and (withheld is null or withheld <> 'tools'), 0)
from (select json_extract(value,'$.id') id, json_extract(value,'$.ageMs') age,
    coalesce(json_extract(value,'$.recordOrigin'),'g1-peer') origin,
    coalesce(json_extract(value,'$.version'),1) version,
    coalesce(json_extract(value,'$.state'),'ready') state,
    coalesce(json_extract(value,'$.ready'),1) is_ready,
    coalesce(json_extract(value,'$.platform'),'windows') platform,
    coalesce(json_extract(value,'$.refreshing'),0) refreshing,
    json_extract(value,'$.refusal') refusal, json_extract(value,'$.withheld') withheld,
    key from json_each(:cases)) as v
order by v.key
'''
print(json.dumps({row[0]: bool(row[1]) for row in db.execute(sql, {
    "offline": policy["offlineMilliseconds"],
    "refresh_limit": policy["silentBeatsMaximum"] * policy["beatByState"]["running"],
    "blockers": json.dumps([*blockers, "status-invalid"]),
    "cases": json.dumps(cases),
})}))
