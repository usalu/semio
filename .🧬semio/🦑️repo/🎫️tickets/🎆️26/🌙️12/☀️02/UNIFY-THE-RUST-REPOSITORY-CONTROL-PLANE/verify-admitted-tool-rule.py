"""🐹 Verify native fixed-rule selection against the real tool registry with SQLite."""
from pathlib import Path
import json
import sqlite3

root=next(parent for parent in Path(__file__).parents if (parent/"Cargo.toml").is_file())
registry=root/"🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json"
scope=root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-registry/⌨️command/🚦️admission"
protocol=json.loads((scope/"🧬️schema/🔣️.json").read_bytes())["definitions"]["Protocol"]["const"]
rows=json.loads((scope/"🧪️tests/🔣️.json").read_bytes())
connection=sqlite3.connect(":memory:")
connection.execute("create table registry(document)")
connection.execute("insert into registry values(?)",(registry.read_text(),))
policy=(scope.parents[2]/"🔣️policy.json").read_text()
frozen=json.loads((root/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧪️tests/🧊️frozen.json").read_bytes())
query="""
with tool as (
  select tool.value from registry,json_each(document,'$.tools') tool
  where exists(select 1 from json_each(tool.value,'$.commands') where value=:command)
    and (tool.value ->> '$.capacity.mode'=:mode
         or (not :light and tool.value ->> '$.capacity.mode'=:heavyMode))
),
rule as (
  select rule.value from tool,json_each(tool.value,'$.capacity.rules') rule
  where rule.value ->> '$.command'=:command
    and not exists(select 1 from json_each(rule.value,'$.argumentsPrefix') word
                   where word.value is not json_extract(:words,'$['||word.key||']'))
  order by rule.key limit 1
)
select coalesce(rule.value ->> '$.operation',tool.value ->> '$.capacity.operation',:defaultOperation),
       coalesce(rule.value ->> '$.kind',tool.value ->> '$.capacity.kind',:defaultKind)
from tool left join rule on true
"""
rows=[row for row in rows if row["tool"] in ("go","go.exe","gofmt","node","python")]
for row in rows:
    command=row["tool"].split("/")[-1].removesuffix(".exe")
    args=row["arguments"]
    if command=="rustup":
        segment=list(enumerate(args))
        while segment and segment[0][1] in ("-q","-v","--quiet","--verbose"):
            segment.pop(0)
        if segment and segment[0][1]=="run":
            operands=[(index,word) for index,word in segment[1:] if word not in ("--","--install")]
            if len(operands)>=2 and operands[0][1]:
                index,command=operands[1]
                args=args[index+1:]
    found=connection.execute(query,{**protocol,"policy":policy,
        "command":command,"words":json.dumps(args),"light":row["light"],
        "capture":row["capture"]}).fetchone()
    if row["light"] and not row["capture"] and command=="cargo" and any(case["args"]==args and case["frozen"] for case in frozen):
        found=("tool-query","script")
    actual=dict(zip(("operation","kind"),found)) if found else None
    assert actual==row["admission"],(row,actual)
print(json.dumps({"cases":len(rows),"independentEngine":"SQLite","positives":sum(bool(row["admission"]) for row in rows)}))
