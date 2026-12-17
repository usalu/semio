"""🧪 Exercise actual desktop panel configuration custody."""
from hashlib import sha256
import json
from pathlib import Path
import re
import sqlite3
import subprocess
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=generated/"wgpu-mounted-canvas-desktop-panel-config-candidate-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="0f03f7f0658482b4e3a451062ee1d85baae2d463a3122908281e126e0f960f49"
with ZipFile(source) as archive:
    manifest=json.loads(archive.read("stage.json"))
    for path in manifest["outputs"]:
        data=archive.read("tree/"+path)
        assert sha256(data).hexdigest()==manifest["outputs"][path]
        if path.endswith(".rs"):
            assert not re.search(r'(?<!\.desktop_panels)\.(?:panel_anchors|dock_tabs|dock_collapsed_branches)\b',data.decode()), path
    def load(suffix):
        entry,=(n for n in archive.namelist() if n.endswith(suffix))
        return archive.read(entry).decode()
    component=load("⚓️dock/🧬️component/🦀️.rs")
    settings=load("⚓️dock/⚙️settings-and-dock-persistence/🦀️.rs")
    render=load("🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs")
    layout=load("⚓️dock/🖼️chrome-frame-and-main-window/🦀️.rs")

assert "pub desktop_panels: TrackedDesktopPanels" in component
assert "desktop_panels: TrackedDesktopPanels::default()," in component
assert "desktop_panels.dock_tabs" in render
owner_start=component.index("#[derive(Default)]\npub struct DesktopPanelConfiguration")
owner=component[owner_start:component.index("/// 📱 Owns the current mobile panel visibility",owner_start)]
allocator_start=component.index('#[cfg(target_has_atomic = "64")]\nfn new_dock_view_issuer')
allocator=component[allocator_start:component.index("struct ResolvedDockView {",allocator_start)]

def method(name):
    start=settings.index("    pub fn "+name+"(")
    end=settings.index("\n    }",start)+7
    return settings[start:end]

methods="\n".join(map(method,["anchor_state","anchor_state_mut","anchor_open","dock_branch_collapsed","toggle_dock_branch"]))
row_start=layout.index("    pub fn anchor_tab_rows(")
methods+="\n"+layout[row_start:layout.index("    /// 🧭️ The box the anchor's active leaf",row_start)]

events=[
    ("let _=shell.anchor_state(anchor);","read"), ("assert!(!shell.anchor_open(anchor));","read"),
    ("shell.anchor_state_mut(anchor).visible=true;","write"),
    ("shell.desktop_panels.dock_tabs.0[2].push(DockTabNode::leaf(\"tab\"));","write"),
    ("assert!(shell.anchor_open(anchor));","read"),
    ('shell.toggle_dock_branch(anchor,"branch");',"write"),
    ('assert!(shell.dock_branch_collapsed(anchor,"branch"));',"read"),
    ("shell.anchor_state_mut(anchor).path=vec![\"tab\".into()];","write"),
    ("shell.desktop_panels.dock_tabs=ShellDock::default();","write"),
    ("assert!(!shell.anchor_open(anchor));","read"),
    ("let _=&mut shell.desktop_panels.panel_anchors[0];","write"),
]
with sqlite3.connect(":memory:") as db:
    db.execute("create table actions(step,access)")
    db.executemany("insert into actions values (?,?)",[(i,event[1]) for i,event in enumerate(events)])
    epochs=db.execute("select sum(access='write') over (order by step) from actions order by step").fetchall()

steps="\n".join(f"{line}\nassert_eq!(shell.desktop_panels.publication(),Some([issuer,{epoch}]));"
    for (line,_),(epoch,) in zip(events,epochs,strict=True))
header=r"""
use std::collections::HashMap;
#[derive(Clone,Copy)] struct PanelAnchor(usize);
impl PanelAnchor { fn index(self)->usize{self.0} fn as_str(self)->&'static str{"top-right"} fn vertical(self)->&'static str{"top"} }
#[derive(Default)] pub struct PanelAnchorState {visible:bool,path:Vec<String>}
#[derive(Clone)] pub struct DockTabNode {id:String,children:Vec<Self>}
impl DockTabNode {
    fn leaf(id:&str)->Self{Self{id:id.into(),children:vec![]}}
    fn is_branch(&self)->bool{!self.children.is_empty()}
}
#[derive(Default)] pub struct ShellDock([Vec<DockTabNode>;8]);
impl ShellDock {fn tabs(&self,a:PanelAnchor)->&[DockTabNode]{&self.0[a.index()]}}
struct Theme {control_height:f32}
"""
test=r"""
struct ShellDockState{desktop_panels:TrackedDesktopPanels}
impl ShellDockState {
    METHODS
}

#[test]
fn shell_reads_preserve_and_mutable_access_revokes_the_publication() {
    let mut shell=ShellDockState{desktop_panels:TrackedDesktopPanels::default()};
    let [issuer,epoch]=shell.desktop_panels.publication().unwrap();
    assert_eq!(epoch,0);
    let anchor=PanelAnchor(2);
    STEPS
}

#[test]
fn the_actual_desktop_tab_geometry_only_borrows_configuration() {
    let mut shell=ShellDockState{desktop_panels:TrackedDesktopPanels::default()};
    let anchor=PanelAnchor(2);
    shell.desktop_panels.dock_tabs.0[2].push(DockTabNode{id:"branch".into(),children:vec![DockTabNode::leaf("tab")]});
    shell.anchor_state_mut(anchor).path=vec!["branch".into(),"tab".into()];
    let theme=Theme{control_height:23.};
    let old=shell.desktop_panels.publication();
    assert_eq!(shell.anchor_tab_bar_height(anchor,&theme),23.);
    assert_eq!(shell.desktop_panels.publication(),old);
    shell.toggle_dock_branch(anchor,"branch");
    let folded=shell.desktop_panels.publication();
    assert_ne!(folded,old);
    assert_eq!(shell.anchor_tab_bar_height(anchor,&theme),0.);
    assert_eq!(shell.desktop_panels.publication(),folded);
}

#[test]
fn replacement_and_overflow_cannot_reuse_a_publication() {
    let mut panels=TrackedDesktopPanels::default();
    let new=TrackedDesktopPanels::default();
    let [issuer,_]=panels.publication().unwrap();
    assert_ne!(panels.publication(),new.publication());
    panels.publication=Some([issuer,u64::MAX]);
    panels.panel_anchors[0].visible=true;
    assert_eq!(panels.publication(),None);
    panels.dock_collapsed_branches.insert("top/branch".into(),true);
    assert_eq!(panels.publication(),None);
    assert!(panels.panel_anchors[0].visible);
}
"""
out=generated/"dpc"
out.mkdir(exist_ok=True)
entry=out/"check.rs"
entry.write_text(header+allocator+owner+test.replace("METHODS",methods).replace("STEPS",steps))
binary=out/"check"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-Awarnings","--test",
                "-C","debuginfo=0",str(entry),"-o",str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print(f"Desktop configuration compared with {len(events)} SQLite accesses")
