import json,pathlib,sqlite3
r=pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any")
schema=json.loads((r/"🧬️schema/🧬️mutations/🔓️remove-selection-constraint/🧬️schema/🔣️.json").read_text());assert "expectedId" in schema["required"] and schema["properties"]["expectedId"]["type"]=="string"
for m in r.glob("🧪️tests/🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/*/🔣️.mutation.json"):
 b=json.loads(m.with_name("🔣️.before.json").read_text());v=json.loads(m.read_text())["RemoveSelectionConstraint"];assert v["expectedId"]==b["selection"]["constraints"][v["index"]]["id"]
t=(r/"🚪️io/📝️text/🧬️mutations/🦀️.rs").read_text();b=(r/"🚪️io/💾️binary/🧬️mutations/🦀️.rs").read_text();assert 'enc_str(&p.expected_id)' in t and 'expected_id: dec_str(' in t;assert 'write_str_bin(&mut out, &p.expected_id)' in b and 'expected_id: read_str_bin(&mut reader)' in b
db=sqlite3.connect(":memory:");db.execute("create table candidates(idx integer, expected text, actual text, count integer)");db.executemany("insert into candidates values(?,?,?,?)",[(0,"a","a",1),(0,"a","b",1),(1,"a","a",2),(0,"","",1)]);assert [x[0] for x in db.execute("select expected<>\"\" and expected=actual and count=1 from candidates")]==[1,0,0,0];print("ISO identity schema, wire owners and SQLite decisions verified")
