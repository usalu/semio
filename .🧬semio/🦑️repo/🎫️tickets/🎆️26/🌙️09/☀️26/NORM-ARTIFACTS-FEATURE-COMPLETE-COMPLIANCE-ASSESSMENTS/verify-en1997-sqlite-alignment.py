from pathlib import Path
import re, sqlite3, struct

root = next(Path(".").glob("*s/*plugins/*norm/*artifacts/*en1997/*standards/*1/*subsets/*any"))
snap = next(root.glob("*io/*sqlite/*snapshot"))
source = (snap / "🦀️.rs").read_text()
borrowed = (snap / "🛂️admission/🦀️.rs").read_text()
model = (root / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
contract = next(Path(".").glob("*s/*plugins/*norm/*registry/*contract/*sqlite/*admission/🦀️.rs")).read_text()
for name, fields in {
    "SpreadFoundation": ["id", "width", "length", "embedment", "base_inclination_deg", "settlement_limit", "base_interface_friction_deg", "base_interface_reference", "load_cases"],
    "FoundationLoadCase": ["id", "design_situation", "vertical_permanent", "vertical_variable", "horizontal_permanent", "horizontal_variable", "moment_permanent", "moment_variable", "precaution_reference", "precaution_assessment", "precaution_conclusion"],
}.items():
    body = model.split("pub struct " + name + " {", 1)[1].split("\n}", 1)[0]
    assert re.findall(r"pub (\w+):", body) == fields
typed = source.split("for(n,v)in self.footings.iter().enumerate(){",1)[1].split("\n",1)[0]
foot_order = ["&v.id", "v.width", "v.length", "v.embedment", "v.base_inclination_deg", "v.settlement_limit", "v.base_interface_friction_deg", "v.base_interface_reference"]
load_order = ["&a.id", "a.design_situation", "a.vertical_permanent", "a.vertical_variable", "a.horizontal_permanent", "a.horizontal_variable", "a.moment_permanent", "a.moment_variable", "a.precaution_reference", "a.precaution_assessment", "a.precaution_conclusion"]
for fields in (foot_order, load_order):
    positions = [typed.index(field) for field in fields]
    assert positions == sorted(positions)
assert "OptionalReal(6),OptionalText(7)" in borrowed
assert "n::field(v,8)?" in borrowed
assert "OptionalText(8),OptionalText(9),OptionalText(10)" in borrowed
assert "Column::OptionalReal(id)=>match field(root,id)?{F::Absent=>Cell::Null,value=>Cell::Real(real(value)?)}" in contract
assert "base_interface_friction_deg:if v.is_null(9)?{None}else{Some(v.real(9)?)}" in source
assert "base_interface_reference:optional_text(v,10,c)?" in source
for i, name in enumerate(("precaution_reference", "precaution_assessment", "precaution_conclusion"), 11):
    assert f"{name}:optional_text(a,{i},c)?" in source
for x in ("entities(d,\"en1997_footing\",11,FOOTING,c)?", "entities(d,\"en1997_foundation_load_case\",14,LOAD,c)?", "(8,8)", "En1997Snapshot::SQLITE_SCHEMA,23,76,count(root)?"):
    assert x in source + borrowed
assert "b.repeated(v.base_interface_reference.as_deref().unwrap_or(\"\").len(),24)?" in source
for name in ("precaution_reference", "precaution_assessment", "precaution_conclusion"):
    assert f"a.{name}.as_deref().unwrap_or(\"\")" in source

db = sqlite3.connect(":memory:")
db.executescript((snap / "🗄️.sql").read_text())
tables = db.execute("select count(*) from sqlite_master where type=\"table\"").fetchone()[0]
assert tables == 23
for table, expected in {
 "en1997_footing": ["id","document_id","ordinal","logical_id","width","length","embedment","base_inclination_deg","settlement_limit","base_interface_friction_deg","base_interface_reference"],
 "en1997_foundation_load_case": ["id","footing_id","ordinal","logical_id","design_situation","vertical_permanent","vertical_variable","horizontal_permanent","horizontal_variable","moment_permanent","moment_variable","precaution_reference","precaution_assessment","precaution_conclusion"],
}.items():
    assert [r[1] for r in db.execute("pragma table_info(" + table + ")")][:len(expected)] == expected
assert max(len(db.execute("pragma table_info(" + row[0] + ")").fetchall()) for row in db.execute("select name from sqlite_master where type=\"table\"").fetchall()) <= 76
bits = lambda x: struct.unpack(">q", struct.pack(">d", x))[0]
for index, (annex, friction, reference, notes) in enumerate([
 ("En", None, None, (None, None, None)),
 ("De", 31.25, "Prüfung Ä", ("Bericht", "", "Maßnahme")),
 ("En", -0.0, "", ("", None, "Conclusion")),
], 1):
    values = [1,index-1,annex,2.,3.,1.,0.,0.025,friction,reference]
    floats = [2.,3.,1.,0.,0.025,friction]
    extras = [v for x in floats for v in ((None,None) if x is None else (bits(x),"finite"))]
    db.execute("insert into en1997_footing values (" + ",".join("?" for _ in range(1+len(values)+len(extras))) + ")", [index,*values,*extras])
    loads = [index,0,annex,"persistent",1.,2.,3.,4.,5.,6.,*notes]
    extra_load = [v for x in (1.,2.,3.,4.,5.,6.) for v in (bits(x),"finite")]
    db.execute("insert into en1997_foundation_load_case values (" + ",".join("?" for _ in range(1+len(loads)+len(extra_load))) + ")", [index,*loads,*extra_load])
    got = db.execute("select base_interface_friction_deg,base_interface_reference,base_interface_friction_deg_ieee754_bits from en1997_footing where id=?", (index,)).fetchone()
    assert got == (friction, reference, None if friction is None else bits(friction))
    assert db.execute("select precaution_reference,precaution_assessment,precaution_conclusion from en1997_foundation_load_case where id=?", (index,)).fetchone() == notes
print("PASS: model, typed and borrowed mappings; 23 tables, 76-column ceiling; 3 SQLite round trips incl null, Unicode, empty and signed-zero bits")
