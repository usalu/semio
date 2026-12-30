from pathlib import Path
import json, sqlite3, subprocess
root=Path(__file__).parent
source=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧵️instance-root/🦀️.rs").read_text()
builder=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs").read_text()
energy=Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs").read_text()
gltf=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🧩️surface/🌲️panels/🦀️.rs").read_text()
assert "pub fn selected<I:" not in builder and "pub fn highlighted<I:" not in builder
assert "selected_ids: Option<UiFixedList" not in builder and "highlighted_ids: Option<UiFixedList" not in builder
assert "item.selected(true)" in energy and ".interaction_domain(controller, DOMAIN)?" in gltf
assert "selected.iter().filter(|id| entity_index(id, \"node\")" not in gltf
assert "selected_presence_key(&selection.ids, table, key)" in source

def extract(name):
    start=source.index("fn "+name+"(")
    begin=source.index("{",start); i=begin+1; depth=1
    while depth:
        depth+=(source[i]=="{")-(source[i]=="}"); i+=1
    return source[start:i]
rows=json.loads((root/"panel-presence.json").read_text())["cases"]
code=["struct TableCellPick<'a> { table:&'a str, scope:&'a str }", "impl<'a> TableCellPick<'a> { fn parse(_: &'a str)->Option<Self> { None } }",extract("matches_presence_key"),extract("selected_presence_key"),"#[test] fn wide_selection() {"]
db=sqlite3.connect(":memory:")
db.execute("create table selected(id text primary key)")
for row in rows:
    db.execute("delete from selected")
    db.executemany("insert into selected values (?)",((f"node:{i}",) for i in range(row["count"])))
    assert bool(db.execute("select exists(select 1 from selected where id=?)",(row["key"],)).fetchone()[0])==row["selected"]
    code.append("let ids:Vec<String>=(0.."+str(row["count"])+").map(|i|format!(\"node:{}\",i)).collect(); assert_eq!(selected_presence_key(&ids,None,"+json.dumps(row["key"])+"),"+str(row["selected"]).lower()+");")
code.append("}")
out=root/"🗑️generated";out.mkdir(exist_ok=True)
src=out/"panel-presence.rs";binary=out/"panel-presence";src.write_text("\n".join(code))
subprocess.run(["rustc","--edition=2021","--test",str(src),"-o",str(binary)],check=True)
subprocess.run([str(binary.resolve())],check=True)
print(f"{len(rows)} exact visible-row presence cases matched SQLite; energy's explicit row selection remains")
