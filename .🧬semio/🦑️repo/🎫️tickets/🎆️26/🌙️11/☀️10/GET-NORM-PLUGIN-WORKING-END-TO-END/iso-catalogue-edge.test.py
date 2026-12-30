import pathlib, sqlite3, tomllib
r=pathlib.Path("/Users/ueli/Documents/semio")
p=r/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml"
d=tomllib.loads(p.read_text()); dep=d["dependencies"]["semio-s-artifact-norm-iso16757-model-catalogue"]
owner=(p.parent/dep["path"]/"Cargo.toml").resolve(); assert tomllib.loads(owner.read_text())["package"]["name"]=="semio-s-artifact-norm-iso16757-model-catalogue"
db=sqlite3.connect(":memory:"); db.execute("create table edge(consumer text, dependency text)"); db.execute("insert into edge values(?,?)",(d["package"]["name"],tomllib.loads(owner.read_text())["package"]["name"]))
assert db.execute("select count(*) from edge where consumer=? and dependency=?",("semio-s-artifact-norm-iso16757-model","semio-s-artifact-norm-iso16757-model-catalogue")).fetchone()[0]==1
print("ISO catalogue direct owner edge verified")
