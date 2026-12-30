from pathlib import Path
import json,sqlite3
root=Path(__file__).resolve().parents[7]
b=root/"🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫳️borrowed/🧵️cursor"
fixture=json.loads((b/"🧪️tests/tree-funding.json").read_text()); db=sqlite3.connect(":memory:")
for row in fixture["cases"]:
 assert bool(db.execute("select json_extract(?, '$.required')",(json.dumps(row),)).fetchone()[0])==row["expected"]
s=(b/"tree.rs").read_text(); start=s.index("impl FieldProjectionSource for PrefixSource");end=s.index("\n}",start);body="".join(s[start:end].split())
assert "fnprojection_requires_funding(&self)->bool{self.source.projection_requires_funding()}" in body
print("Prefix preserves original funding marker")
