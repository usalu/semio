"""🧪️ Check scoped exact-tool registry decisions using SQLite JSON queries."""

from copy import deepcopy
import json
from pathlib import Path
import sqlite3

tools = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools")
compiled = json.loads((tools / "🔣️.json").read_text())
cases = json.loads((tools / "🧪️tests/📖️registry/query-observation.json").read_text())
database = sqlite3.connect(":memory:")
def wire(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
def owner(document, command):
    row = database.execute("""
        select candidate.value
        from json_each(?1,'$.tools') candidate
        where json_extract(candidate.value,'$.id')=?2
           or exists(select 1 from json_each(candidate.value,'$.commands') where value=?2)
        order by (json_extract(candidate.value,'$.id')=?2) desc, candidate.key
        limit 1
    """, (wire(document), command)).fetchone()
    return json.loads(row[0]) if row else None

for title, edit, name, arguments, expected in cases:
    live = deepcopy(compiled)
    by_id = {entry["id"]: entry for entry in live["tools"]}
    if edit == "remove-other":
        live["tools"].remove(by_id["ffmpeg"])
    elif edit == "reverse":
        live["tools"].reverse()
    elif edit in ("other-environment", "owner-environment"):
        by_id["git" if edit == "other-environment" else "cargo"]["environment"].setdefault("set", {})["FIXTURE_QUERY"] = "changed"
    elif edit == "global-environment":
        live["environment"]["base"].append("FIXTURE_QUERY")
    elif edit == "owner-capacity":
        by_id["cargo"]["capacity"]["rules"][0]["lightExempt"] = True
        live["tools"].reverse()
    elif edit == "owner-id":
        by_id["git"]["id"] = "rustc"
    elif edit == "duplicate":
        live["tools"].append(live["tools"][0])
    else:
        raise AssertionError(edit)
    (unique_ids, unique_commands) = database.execute("""
        select
          (select count(*)=count(distinct json_extract(value,'$.id')) from json_each(?1,'$.tools')),
          (select count(*)=count(distinct command.value)
           from json_each(?1,'$.tools') entry, json_each(entry.value,'$.commands') command)
    """, (wire(live),)).fetchone()
    authority = owner(compiled, name)
    chosen = owner(live, name)
    command = authority["commands"][0] if authority["id"] == name else name
    (exact,) = database.execute("""
        select exists(select 1 from json_each(?1,'$.capacity.rules') policy
          where json_extract(policy.value,'$.command')=?2
            and json_extract(policy.value,'$.exactArguments') is true
            and json_extract(policy.value,'$.lightExempt') is true
            and json_extract(policy.value,'$.operation')='tool-query'
            and json_extract(policy.value,'$.kind')='script'
            and json_extract(policy.value,'$.argumentsPrefix')=json(?3))
    """, (wire(authority), command, wire(arguments))).fetchone()
    (same_owner,) = database.execute("""
        select json_remove(?1,'$.summary')=json_remove(?2,'$.summary')
    """, (wire(authority), wire(chosen))).fetchone()
    (same_global,) = database.execute("""
        select json_remove(?1,'$.tools','$.messages.execUsage')
             = json_remove(?2,'$.tools','$.messages.execUsage')
    """, (wire(compiled), wire(live))).fetchone()
    observed = all((unique_ids, unique_commands, exact, same_owner, same_global))
    assert observed == expected, title
print(len(cases), "SQLite scoped registry decisions passed")
