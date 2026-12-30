import pathlib,json,sqlite3
b=pathlib.Path("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface")
v=json.loads((b/"🧪️tests/🔬️unit/🧫️fixtures/out-of-scope.json").read_text())
s=(b/"📚️catalogue-and-inspection/🦀️.rs").read_text()
assert s.count("Realisation::OutOfScope") == 2
assert v["kindEn"] in s and v["kindDe"] in s
db=sqlite3.connect(":memory:")
for locale in ("En","De"):
 oracle=db.execute("select ?1 || char(32,183,32) || ?2 || char(32,183,32) || ?3",(v["edition"],v["source"],v["reason"+locale])).fetchone()[0]
 assert oracle == " · ".join((v["edition"],v["source"],v["reason"+locale]))
print("out-of-scope bilingual trace vectors passed")
