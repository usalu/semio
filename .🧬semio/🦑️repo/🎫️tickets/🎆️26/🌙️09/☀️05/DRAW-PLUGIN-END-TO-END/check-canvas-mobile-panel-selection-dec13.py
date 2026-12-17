"""🧪 Exercise actual mobile selection publication and owned tab transfer."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=generated/"wgpu-mounted-canvas-mobile-panel-paint-candidate-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="d4e233686ffaaf500e73c8ebe2c9db831315100fc871e06ac750d49497e0ee3a"
paths=json.loads((ticket/"canvas-mobile-panel-ownership-paths-dec13.json").read_text())
with ZipFile(source) as archive:
    manifest=json.loads(archive.read("stage.json"))
    for path in manifest["outputs"]:
        data=archive.read("tree/"+path)
        assert sha256(data).hexdigest()==manifest["outputs"][path]
        if path.endswith(".rs"):
            assert b".mobile_panel_visible" not in data and b".mobile_panel_path" not in data, path
    component=archive.read("tree/"+paths[0]).decode()
    paint=archive.read("tree/"+paths[1]).decode()
    topology=archive.read("tree/"+paths[6]).decode()
    presenter_entry,=(n for n in archive.namelist() if n.endswith("🎬️present-step-inner/🦀️.rs"))
    presenter=archive.read(presenter_entry).decode()

assert paint.index("self.dock.mobile_panel.replace_path(path);") < paint.index("cursor.mobile_panel_publication = self.dock.mobile_panel.publication();")
assert "cursor.mobile_panel_publication.map(|publication|" in paint
assert "entry: PanelDocumentEntry::Mobile" in paint
assert "render_routed_ui_document_step(&mut cursor.document" in paint
assert "panels.matches_dock_canvas_viewport" in presenter
assert "panels.matches_mobile_canvas_viewport" not in presenter
assert "tabs.push(DockTabNode::leaf(FRAMEWORK_MOBILE_APP_TAB_ID" in topology

a=component.index("pub struct MobilePanelSelection")
selector=component[a:component.index("/// 🪪 Names an exact committed-Dock owner", a)]
a=component.index('#[cfg(target_has_atomic = "64")]\nfn new_dock_view_issuer')
allocator=component[a:component.index("struct ResolvedDockView {",a)]
flatten=next(line for line in topology.splitlines() if "std::mem::take(dock.tabs_mut(anchor))" in line)
cases=[
    ("set_visible",False,[],False), ("set_visible",True,[],True), ("set_visible",True,[],True),
    ("replace_path",True,["root","leaf"],True), ("replace_path",True,["root","leaf"],True),
    ("select",True,["root","leaf"],True), ("set_visible",False,["root","leaf"],False),
    ("select",True,["root","other"],True), ("replace_path",True,[],True), ("set_visible",False,[],False),
]
with sqlite3.connect(":memory:") as db:
    db.execute("create table selected(step, visible, path)")
    db.executemany("insert into selected values (?,?,?)",
      [(step,expected_visible,json.dumps(path)) for step,(_,_,path,expected_visible) in enumerate(cases,1)]+[(0,False,"[]")])
    epochs=db.execute("""with transitions as (
       select step, visible, path, lag(visible) over (order by step) old_visible, lag(path) over (order by step) old_path from selected
      ) select sum(case when visible=old_visible and path=old_path then 0 else 1 end) over (order by step)
      from transitions where step>0 order by step""").fetchall()

def rust_vec(values):
    if not values:
        return "Vec::<String>::new()"
    return "vec!["+",".join(json.dumps(value)+".to_owned()" for value in values)+"]"

steps=[]
for (operation,visible,path,expected_visible),(epoch,) in zip(cases,epochs,strict=True):
    arg=str(visible).lower() if operation=="set_visible" else rust_vec(path)
    steps.append(f"selection.{operation}({arg});")
    steps.append(f"assert_eq!(selection.visible(),{str(expected_visible).lower()});")
    steps.append(f"assert_eq!(selection.path().to_vec(),{rust_vec(path)});")
    steps.append(f"assert_eq!(selection.publication(),Some([issuer,{epoch}]));")
tests=r"""
#[test]
fn semantic_changes_advance_the_exact_selection_epoch() {
    let mut selection=MobilePanelSelection::default();
    let [issuer,epoch]=selection.publication().unwrap();
    assert_eq!(epoch,0);
    SQL_STEPS
}

#[test]
fn stale_and_exhausted_selection_stamps_cannot_reappear() {
    let mut selection=MobilePanelSelection::default();
    selection.select(vec!["first".into(),"leaf".into()]);
    let old=selection.publication().unwrap();
    assert_eq!(selection.path().last().unwrap(),"leaf");
    selection.select(vec!["first".into(),"other".into()]);
    selection.select(vec!["first".into(),"leaf".into()]);
    assert_ne!(selection.publication(),Some(old));
    let replacement=MobilePanelSelection::default();
    assert_ne!(replacement.publication().unwrap()[0],old[0]);
    selection.publication=Some([old[0],u64::MAX]);
    selection.set_visible(false);
    assert_eq!(selection.publication(),None);
    selection.set_visible(true);
    assert_eq!(selection.publication(),None);
    assert!(selection.visible());
}

#[derive(Debug,PartialEq,Eq)]
struct DockTabNode(u64);
struct PanelAnchor;
impl PanelAnchor {const ALL:[usize;8]=[0,1,2,3,4,5,6,7];}
struct FixtureDock([Vec<DockTabNode>;8]);
impl FixtureDock {fn tabs_mut(&mut self,anchor:usize)->&mut Vec<DockTabNode>{&mut self.0[anchor]}}
#[test]
fn flat_mobile_rows_move_the_default_tabs_in_authored_order() {
    let mut dock=FixtureDock(std::array::from_fn(|i|
        if i%2==0{vec![DockTabNode(i as u64),DockTabNode(i as u64+100)]}else{vec![]}));
    FLATTEN
    assert_eq!(tabs.into_iter().map(|n|n.0).collect::<Vec<_>>(),[0,100,2,102,4,104,6,106]);
    assert!(dock.0.iter().all(Vec::is_empty));
}
""".replace("SQL_STEPS","\n    ".join(steps)).replace("FLATTEN",flatten.replace("let mut tabs", "let tabs"))
out=generated/"mps"
out.mkdir(exist_ok=True)
entry=out/"check.rs"
entry.write_text(allocator+selector+tests)
binary=out/"check"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print(f"Mobile selection matched {len(cases)} independent SQLite transitions")
