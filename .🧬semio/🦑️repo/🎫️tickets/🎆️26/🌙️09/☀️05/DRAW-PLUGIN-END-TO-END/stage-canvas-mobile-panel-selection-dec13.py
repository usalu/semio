"""📱 Stage owned mobile panel selection and carry its paint-time identity."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-mounted-canvas-mobile-panel-paint-candidate-dec13"
parent="wgpu-mounted-canvas-panel-row-geometry-candidate-dec13"
expected="6e88d4fef44e5078459ee127e76eea859046d8e0603f0ed737a041ac0b5ed6d8"
packed=generated/(parent+".zip")
capture=generated/(parent+"-mobile-ownership-dependencies-peer.zip")
paths=json.loads((ticket/"canvas-mobile-panel-ownership-paths-dec13.json").read_text())

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old)==1,(old,code.count(old))
    return code.replace(old,new,1)

assert sha(packed.read_bytes())==expected
assert sha(capture.read_bytes())=="25d620cc4b7e3cd05f357a1dcfc3563f21e426ceae8f54aff672b3ec4fc917fb"
with ZipFile(packed) as source, ZipFile(capture) as peer:
    guard=json.loads(peer.read("manifest.json"))
    manifest=json.loads(source.read("stage.json"))
    assert not guard["guardFailures"]
    inputs={}
    for index,path in enumerate(paths):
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
        inputs[index]=(path,base,data.decode())
    edits={}

    def write(index,text):
        path,base,before=inputs[index]
        assert before!=text
        edits[path]=text.encode()
        manifest["bases"][path]=base
        manifest["outputs"][path]=sha(edits[path])

    code=inputs[0][2]
    code=once(code,"    pub mobile_panel_visible: bool,\n    pub mobile_panel_path: Vec<String>,",
      "    pub mobile_panel: MobilePanelSelection,")
    code=once(code,"                mobile_panel_visible: false,\n                mobile_panel_path: Vec::new(),",
      "                mobile_panel: MobilePanelSelection::default(),")
    code=once(code,"/// 🪪 Names an exact committed-Dock owner", """/// 📱 Owns the current mobile panel visibility and selection.
pub struct MobilePanelSelection {
    visible: bool,
    path: Vec<String>,
    publication: Option<[u64; 2]>,
}

impl Default for MobilePanelSelection {
    fn default() -> Self {
        Self { visible: false, path: Vec::new(), publication: new_dock_view_issuer().map(|issuer| [issuer, 0]) }
    }
}

impl MobilePanelSelection {
    pub fn visible(&self) -> bool { self.visible }

    pub fn path(&self) -> &[String] { &self.path }

    /// 🪪 Quotes the selection publication for the retained paint cursor.
    pub fn publication(&self) -> Option<[u64; 2]> { self.publication }

    pub fn set_visible(&mut self, visible: bool) { self.update(visible, None); }

    pub fn replace_path(&mut self, path: Vec<String>) { self.update(self.visible, Some(path)); }

    pub fn select(&mut self, path: Vec<String>) { self.update(true, Some(path)); }

    fn update(&mut self, visible: bool, path: Option<Vec<String>>) {
        if self.visible == visible && path.as_deref().is_none_or(|path| path == self.path.as_slice()) {
            return;
        }
        self.publication = self.publication.and_then(|[issuer, epoch]| epoch.checked_add(1).map(|epoch| [issuer, epoch]));
        self.visible = visible;
        if let Some(path) = path {
            self.path = path;
        }
    }
}

/// 🪪 Names an exact committed-Dock owner""")
    write(0,code)

    code=inputs[1][2]
    code=once(code,"    pub window: Option<UiText>,","    pub window: Option<UiText>,\n    pub mobile_panel_publication: Option<[u64; 2]>,")
    code=once(code,"        if !self.dock.mobile_panel_visible || tabs.is_empty() {","        if !self.dock.mobile_panel.visible() || tabs.is_empty() {")
    code=once(code,"""                let path = self.dock.mobile_panel_path.clone();
                let path = mobile_panel_reconcile_path(&tabs, &path);
                self.dock.mobile_panel_path = path.clone();
                cursor.rect = Some(body);
                cursor.window = path.last().and_then(|id| UiText::try_from_str(id));""","""                let path = mobile_panel_reconcile_path(&tabs, self.dock.mobile_panel.path());
                cursor.rect = Some(body);
                cursor.window = path.last().and_then(|id| UiText::try_from_str(id));
                self.dock.mobile_panel.replace_path(path);
                cursor.mobile_panel_publication = self.dock.mobile_panel.publication();""")
    code=once(code,"""                    render_ui_document_step(&mut cursor.document, &document, content, semio_ui_theme::Level::Panel, &mut ctx, window.as_str(), controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, Some(frame_effects), cx)""",
      """                    use semio_renderer_wgpu_ui_engine::retained_document_consumer::{PanelDocumentEntry, PanelDocumentRoute, SceneDocumentRoute, render_routed_ui_document_step};
                    let route = cursor.mobile_panel_publication.map(|publication|
                        SceneDocumentRoute::Panel(PanelDocumentRoute { publication, entry: PanelDocumentEntry::Mobile }));
                    render_routed_ui_document_step(&mut cursor.document, &document, content, semio_ui_theme::Level::Panel, &mut ctx, window.as_str(), controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, Some(frame_effects), route, cx)""")
    code=once(code,"let active = self.dock.mobile_panel_path.first().cloned().unwrap_or_default();",
       "let active = self.dock.mobile_panel.path().first().map(String::as_str).unwrap_or_default();")
    write(1,code)

    code=inputs[2][2]
    assert code.count("self.dock.mobile_panel_visible")==3
    write(2,code.replace("self.dock.mobile_panel_visible","self.dock.mobile_panel.visible()"))
    assert "dock: ShellDockState::default()," in inputs[3][2]

    code=inputs[4][2]
    code=once(code,"""                self.dock.mobile_panel_path = mobile_panel_reconcile_path(&tabs, &[tab_id.clone()]);
                self.dock.mobile_panel_visible = true;
                self.arm_tool_for_panel_tab(&self.dock.mobile_panel_path.clone()).await?;""",
      """                let path = mobile_panel_reconcile_path(&tabs, &[tab_id.clone()]);
                self.dock.mobile_panel.select(path);
                self.arm_tool_for_panel_tab(&self.dock.mobile_panel.path().to_vec()).await?;""")
    code=once(code,"self.dock.mobile_panel_visible = !self.dock.mobile_panel_visible;",
      "self.dock.mobile_panel.set_visible(!self.dock.mobile_panel.visible());")
    write(4,code)

    code=inputs[5][2]
    code=once(code,"""        self.dock.mobile_panel_path = mobile_panel_reconcile_path(&self.mobile_panel_tabs(), &path);
        self.dock.mobile_panel_visible = true;""","""        let selected = mobile_panel_reconcile_path(&self.mobile_panel_tabs(), &path);
        self.dock.mobile_panel.select(selected);""")
    write(5,code)

    code=inputs[6][2]
    code=once(code,"let dock = self.default_dock();\r\n        let mut tabs: Vec<DockTabNode> = PanelAnchor::ALL.into_iter().flat_map(|anchor| dock.tabs(anchor).to_vec()).collect();",
      "let mut dock = self.default_dock();\r\n        let mut tabs: Vec<DockTabNode> = PanelAnchor::ALL.into_iter().flat_map(|anchor| std::mem::take(dock.tabs_mut(anchor))).collect();")
    write(6,code)

    code=inputs[7][2]
    code=once(code,"""    shell.dock.mobile_panel_visible = true;
    shell.dock.mobile_panel_path = vec![contract["activeId"].as_str().unwrap().into()];""",
      """    shell.dock.mobile_panel.select(vec![contract["activeId"].as_str().unwrap().into()]);""")
    write(7,code)

    code=inputs[9][2]
    assert code.count(".mobile_panel_visible")==3 and code.count(".mobile_panel_path")==1
    write(9,code.replace(".mobile_panel_visible",".mobile_panel.visible()").replace(".mobile_panel_path",".mobile_panel.path()"))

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
