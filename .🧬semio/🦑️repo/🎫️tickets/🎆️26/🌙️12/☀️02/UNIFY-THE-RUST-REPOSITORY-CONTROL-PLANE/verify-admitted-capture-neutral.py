"""📊 Check capture scope ordering and Go probe environment using independent SQLite projections."""
from pathlib import Path
import json
import sqlite3

root=next(parent for parent in Path(__file__).parents if (parent/"Cargo.toml").is_file())
module="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
capture=root/module/"🏗️build/🧰️tool-registry/⌨️command/📥️capture"
scope=root/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧒️child/🧪️tests"
db=sqlite3.connect(":memory:")
protocol=json.loads((capture/"🔣️.json").read_bytes())["definitions"]["ProbeEnvironment"]["const"]
environment=json.loads((capture/"🧪️tests/admission.json").read_bytes())
scoped=json.loads((scope/"capture-scope.json").read_bytes())
for row in environment:
    variable=protocol.get(row["tool"])
    actual,=db.execute("select case when ? is not null and ? then cast(? as text) else ? end",
                       (variable,row["expectedProbe"],row["jobs"],row["inherited"])).fetchone()
    assert actual==row["expected"],(row,actual)
for row in scoped:
    stages,settled=db.execute("""with steps(id) as (values(1),(2))
        select count(*) filter(where id < coalesce(:boundary,4)),coalesce(:fault,'completed')
        from steps""",row).fetchone()
    assert (stages,settled)==(row["stages"],row["settled"]),(row,stages,settled)
print(json.dumps({"environment":len(environment),"scope":len(scoped),"oracle":"SQLite"}))
