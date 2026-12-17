"""🧭 Stage checked ownership of desktop panel geometry inputs."""
from hashlib import sha256
import json
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-mounted-canvas-desktop-panel-config-candidate-dec13"
parent="wgpu-mounted-canvas-mobile-panel-paint-candidate-dec13"
expected="d4e233686ffaaf500e73c8ebe2c9db831315100fc871e06ac750d49497e0ee3a"
packed=generated/(parent+".zip")
capture=generated/(parent+"-desktop-config-dependencies-peer.zip")
paths=json.loads((ticket/"canvas-desktop-panel-config-paths-dec13.json").read_text())

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old)==1,(old,code.count(old))
    return code.replace(old,new,1)

assert sha(packed.read_bytes())==expected
assert sha(capture.read_bytes())=="3f4534d95de87bf4c5cefd5a74298764937c0cd295ea5efce5f9d03ff6e3a708"
edits={}
with ZipFile(packed) as source, ZipFile(capture) as peer:
    guard=json.loads(peer.read("manifest.json"))
    manifest=json.loads(source.read("stage.json"))
    assert not guard["guardFailures"]
    for path in paths:
        row=guard["effective"][path]
        assert row["operation"]=="put"
        base=row["sha256"]
        if path in manifest["bases"]:
            assert manifest["bases"][path]==base
            data=source.read("tree/"+path)
            assert sha(data)==manifest["outputs"][path]
        else:
            data=peer.read("peer/"+base)
            assert sha(data)==base
        code=data.decode()
        revised=re.sub(r'\.(panel_anchors|dock_tabs|dock_collapsed_branches)\b',r'.desktop_panels.\1',code)
        if path.endswith("⚓️dock/🧬️component/🦀️.rs"):
            revised=once(revised,"""    /// 🧭️ Every anchor's own open/size/active-path chrome, slotted by `PanelAnchor::index` — the
    /// wgpu twin of React's `panels[anchor]` reducer state.
    pub panel_anchors: [PanelAnchorState; 8],
    /// 🧭️ The live per-anchor tab trees, `apply_dock_skeleton(default_dock, dock_override)`.
    pub dock_tabs: ShellDock,
    /// 🗄️ The persisted arrangement override, `None` while the dock equals its computed default.
    pub dock_override: Option<DockSkeleton>,
    /// 🌳️ Branch ids folded shut in an anchor's tab bar, keyed `{anchor}/{branchId}`.
    pub dock_collapsed_branches: HashMap<String, bool>,""","""    /// 🧭️ Owns the anchor geometry inputs and their checked mutation publication.
    pub desktop_panels: TrackedDesktopPanels,
    /// 🗄️ The persisted arrangement override, `None` while the dock equals its computed default.
    pub dock_override: Option<DockSkeleton>,""")
            revised=once(revised,"""                panel_anchors: Default::default(),
                dock_tabs: ShellDock::default(),
                dock_override: None,
                dock_collapsed_branches: HashMap::new(),""","""                desktop_panels: TrackedDesktopPanels::default(),
                dock_override: None,""")
            revised=once(revised,"/// 📱 Owns the current mobile panel visibility and selection.","""/// 🧭️ Supplies each anchor's placement inputs, tab topology and folded branches.
#[derive(Default)]
pub struct DesktopPanelConfiguration {
    pub panel_anchors: [PanelAnchorState; 8],
    pub dock_tabs: ShellDock,
    pub dock_collapsed_branches: HashMap<String, bool>,
}

/// 🪪 Invalidates the panel configuration publication before granting mutable access.
pub struct TrackedDesktopPanels {
    value: DesktopPanelConfiguration,
    publication: Option<[u64; 2]>,
}

impl Default for TrackedDesktopPanels {
    fn default() -> Self {
        Self { value: DesktopPanelConfiguration::default(), publication: new_dock_view_issuer().map(|issuer| [issuer, 0]) }
    }
}

impl TrackedDesktopPanels {
    pub fn publication(&self) -> Option<[u64; 2]> { self.publication }
}

impl std::ops::Deref for TrackedDesktopPanels {
    type Target = DesktopPanelConfiguration;
    fn deref(&self) -> &Self::Target { &self.value }
}

impl std::ops::DerefMut for TrackedDesktopPanels {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.publication = self.publication.and_then(|[issuer, epoch]| epoch.checked_add(1).map(|epoch| [issuer, epoch]));
        &mut self.value
    }
}

/// 📱 Owns the current mobile panel visibility and selection.""")
        assert revised!=code,path
        edits[path]=revised.encode()
        manifest["bases"][path]=base
        manifest["outputs"][path]=sha(edits[path])
    manifest["id"]=name
    manifest["parent"]=dict(name=packed.name,sha256=expected)
    result=generated/(name+".zip")
    with ZipFile(result,"x") as archive:
        for record in source.namelist():
            if record=="stage.json":
                value=json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value=edits.pop(record.removeprefix("tree/"))
            else:
                value=source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
        for path,data in sorted(edits.items()):
            archive.writestr(ZipInfo("tree/"+path),data,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()))
