import pathlib,sqlite3,tomllib
r=pathlib.Path("/Users/ueli/Documents/semio"); a=r/"✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface"
m=(a/"🏭️command-and-tool-job-macros/🦀️.rs").read_text();w=(a/"🫧️live-lanes/🎛️editor-wiring/🦀️.rs").read_text()
assert "$crate::EvaluateUnitsArguments::from_action(args)" in m and "units_json:" not in m
assert "payload.units.as_ref().is_none_or(|units| !units.is_empty())" in w
p=r/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml";d=tomllib.loads(p.read_text());owner=(p.parent/d["dependencies"]["semio-s-artifact-norm-din4108-spec-trace"]["path"]/"Cargo.toml").resolve();assert tomllib.loads(owner.read_text())["package"]["name"]=="semio-s-artifact-norm-din4108-spec-trace"
unit=(a/"⌨️command-args-and-dispatch/🧪️tests/🔬️unit/🦀️.rs").read_text();assert "evaluation_has_units(" not in unit
db=sqlite3.connect(":memory:");db.execute("create table cases(units text, expected integer)");db.executemany("insert into cases values(?,?)",[(None,1),("[]",0),("[\"a\"]",1)]);assert all(a==b for a,b in db.execute("select expected,case when units is null then 1 when json_array_length(units)>0 then 1 else 0 end from cases"));print("evaluation selection and DIN trace owner verified")
