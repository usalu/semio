"""🧪 Compare borrowed panel row geometry with the prior code and SQLite."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "wgpu-mounted-canvas-panel-row-geometry-candidate-dec13.zip"
peer = generated / "wgpu-mounted-canvas-document-route-candidate-dec13-selection-dependencies-peer.zip"
assert sha256(source.read_bytes()).hexdigest() == "6e88d4fef44e5078459ee127e76eea859046d8e0603f0ed737a041ac0b5ed6d8"
path = json.loads((ticket/"canvas-panel-selection-authority-paths-dec13.json").read_text())[0]

def extract(code):
    a=code.index("    pub fn anchor_tab_rows(")
    b=code.index("    /// 🧭️ The box the anchor's active leaf",a)
    return code[a:b]

with ZipFile(source) as a, ZipFile(peer) as b:
    bases=json.loads(a.read("stage.json"))["bases"]
    baseline=extract(b.read("peer/"+bases[path]).decode())
    candidate=extract(a.read("tree/"+path).decode())

for method in ("anchor_tab_rows","anchor_panel_tab_rows","anchor_tab_bar_height"):
    baseline=baseline.replace(method+"(",method+"_old(")

cases=[
    (["a","b","leaf"], [], "top"), (["a","b","leaf"], [], "middle"), (["a","b","leaf"], ["b"], "bottom"),
    (["a","b","leaf"], ["a"], "middle"), (["a","missing","leaf"], [], "top"), ([], [], "middle"),
    (["leaf"], [], "bottom"), (["c"], [], "middle"),
]

def vec(values):
    return "vec!["+",".join(json.dumps(s)+".to_owned()" for s in values)+"]"

rows="\n".join(f'run({vec(ids)},{vec(collapsed)},PanelAnchor::{anchor.title()});' for ids,collapsed,anchor in cases)
rust=r"""
use std::cell::Cell;
thread_local!{static CLONES:Cell<usize>=const{Cell::new(0)};}
#[derive(Debug)]
struct DockTabNode{id:String,children:Vec<Self>}
impl Clone for DockTabNode {
    fn clone(&self)->Self{CLONES.with(|count|count.set(count.get()+1));Self{id:self.id.clone(),children:self.children.clone()}}
}
impl DockTabNode {fn is_branch(&self)->bool{!self.children.is_empty()}}
fn node(id:&str,children:Vec<DockTabNode>)->DockTabNode{DockTabNode{id:id.into(),children}}

#[derive(Clone,Copy)] enum PanelAnchor{Top,Middle,Bottom}
impl PanelAnchor{
    fn vertical(self)->&'static str{match self{Self::Top=>"top",Self::Middle=>"middle",Self::Bottom=>"bottom"}}
}
struct Theme{control_height:f32}
struct DockTabs(Vec<DockTabNode>);
impl DockTabs{fn tabs(&self,_:PanelAnchor)->&[DockTabNode]{&self.0}}
struct AnchorState{path:Vec<String>}
struct ShellDockState{dock_tabs:DockTabs,state:AnchorState,collapsed:Vec<String>}
impl ShellDockState {
    fn anchor_state(&self,_:PanelAnchor)->&AnchorState{&self.state}
    fn dock_branch_collapsed(&self,_:PanelAnchor,id:&str)->bool{self.collapsed.iter().any(|key|key==id)}
    METHODS
}
fn ids(rows:Vec<Vec<DockTabNode>>)->Vec<Vec<String>>{rows.into_iter().map(|r|r.into_iter().map(|n|n.id).collect()).collect()}
fn run(path:Vec<String>,collapsed:Vec<String>,anchor:PanelAnchor){
    let dock=ShellDockState{dock_tabs:DockTabs(vec![
        node("a",vec![node("b",vec![node("leaf",vec![])]),node("c",vec![])]), node("x",vec![])]),
        state:AnchorState{path},collapsed};
    let theme=Theme{control_height:23.};
    assert_eq!(ids(dock.anchor_tab_rows(anchor)),ids(dock.anchor_tab_rows_old(anchor)));
    assert_eq!(ids(dock.anchor_panel_tab_rows(anchor)),ids(dock.anchor_panel_tab_rows_old(anchor)));
    CLONES.with(|count|count.set(0));
    let height=dock.anchor_tab_bar_height(anchor,&theme);
    assert_eq!(CLONES.with(Cell::get),0);
    assert_eq!(height,dock.anchor_tab_bar_height_old(anchor,&theme));
    println!("{}",height as u32);
}
fn main(){
    CASES
    let mut dock=ShellDockState{dock_tabs:DockTabs(vec![node("a",(0..512).map(|i|node(&i.to_string(),vec![])).collect())]),
        state:AnchorState{path:vec!["a".into()]},collapsed:vec![]};
    let theme=Theme{control_height:23.};
    CLONES.with(|count|count.set(0));
    let before=dock.anchor_tab_bar_height_old(PanelAnchor::Middle,&theme);
    let cloned=CLONES.with(Cell::get);
    CLONES.with(|count|count.set(0));
    let after=dock.anchor_tab_bar_height(PanelAnchor::Middle,&theme);
    assert_eq!(before,after);
    assert_eq!(CLONES.with(Cell::get),0);
    assert_eq!(dock.anchor_panel_tab_rows(PanelAnchor::Middle).len(),2);
    dock.state.path.clear();
    assert_eq!(dock.anchor_tab_bar_height(PanelAnchor::Middle,&theme),23.);
    println!("baseline copied {cloned} tab nodes to measure a 512-child panel");
}
"""
out=generated/"prg"
out.mkdir(exist_ok=True)
entry=out/"check.rs"
entry.write_text(rust.replace("METHODS",baseline+candidate).replace("CASES",rows))
binary=out/"check"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-Awarnings","-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
run=subprocess.run([binary],capture_output=True,text=True,check=True)
actual=run.stdout.splitlines()
with sqlite3.connect(":memory:") as db:
    db.executescript("""create table nodes(id,parent,branch);
        insert into nodes values ('a','',1),('x','',0),('b','a',1),('c','a',0),('leaf','b',0);
        create table chosen(depth,id);
        create table folded(id);""")
    for result,(ids,collapsed,anchor) in zip(actual[:-1],cases,strict=True):
        db.executescript("delete from chosen; delete from folded;")
        db.executemany("insert into chosen values (?,?)",enumerate(ids))
        db.executemany("insert into folded values (?)",[(s,) for s in collapsed])
        oracle=db.execute("""with recursive visible(depth,parent) as (
            select 0,'' union all select visible.depth+1,n.id from visible
            join chosen on chosen.depth=visible.depth join nodes n on n.id=chosen.id and n.parent=visible.parent
            where n.branch=1 and not exists(select id from folded where id=n.id))
            select (count(*)-?)*23 from visible""",[int(anchor in {"top","bottom"})]).fetchone()[0]
        assert int(result)==oracle
print(actual[-1])
print(f"Borrowed row geometry matched the prior implementation and SQLite in {len(cases)} cases")
