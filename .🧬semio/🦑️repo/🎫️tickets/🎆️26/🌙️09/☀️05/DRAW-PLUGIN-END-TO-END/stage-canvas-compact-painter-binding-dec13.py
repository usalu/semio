"""🖌️ Bind a compact scope owner to the sixteen-stage Canvas painter."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json,difflib

p=Path(__file__).parent;g=p/"🗑️generated"
inputs=[("wgpu-sixteen-stage-composed-dec13","8e2d9d6d9068b50b87dd7623f918588e4e16b8218031208173e6970cf17672f9"),("wgpu-canvas-compact-scope-original-turn-dec13","6f3ed5ceeed39156b12f2a1290556c1562679b24ad56b9eb04add5c7d9c729ff"),("wgpu-group-scopes-dec13","26fadea7a8b6da76e5bea98c296dcc4a8ddcb45a861b7ad09170a1d88814a5a5")]
archives={}
for name,h in inputs:
 f=g/(name+".zip");assert sha256(f.read_bytes()).hexdigest()==h
 archives[name]=ZipFile(f)
def staged(name,suffix):
 z=archives[name];m=json.loads(z.read("stage.json"));paths=[k for k in m["bases"] if k.endswith(suffix)]
 assert len(paths)==1,(name,suffix,paths)
 k=paths[0];b=z.read("tree/"+k);return k,m["bases"][k],b
def rep(s,a,b,n=1):
 assert s.count(a)==n,(a,s.count(a),n)
 return s.replace(a,b)
base16=inputs[0][0];scope=inputs[1][0];groups=inputs[2][0]
painter,paint_base,paint_raw=staged(base16,"🔷️shape-fills-and-render/🦀️.rs")
root,root_base,root_raw=staged(scope,"🎨️scene-canvas2d/🦀️.rs")
stack,stack_base,stack_raw=staged(scope,"📚️compact-scope-stack/🦀️.rs")
wire,wire_base,wire_raw=staged(groups,"✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs")
host,host_base,host_raw=staged(groups,"📐️Canvas2dHost/🎯️targets/🧊️wgpu/🦀️.rs")
state,state_base,state_raw=staged(groups,"🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs")
cargo,cargo_base,cargo_raw=staged(groups,"🎭️scene-state/📦️packages/🦀️rust/Cargo.toml")
scene_input,scene_input_base,scene_input_raw=staged(groups,"⌨️scene-input/🦀️.rs")
with ZipFile(g/"canvas-compact-binding-peer-dec13.zip") as z:
 q=json.loads(z.read("manifest.json"))
 def peer(path):
  rows=[q["entries"][path]]+[x for x in q["matches"] if x["path"]==path]
  row=max(rows,key=lambda x:x["hlc"]);h=row["sha256"];body=z.read("peer/"+h);assert sha256(body).hexdigest()==h;return h,body.decode()
 for k,b in [(wire,wire_base),(state,state_base),(cargo,cargo_base)]:
  assert peer(k)[0]==b
 host_current,host_peer=peer(host)
 assert host_current==host_base
 canvas=str(Path(painter).parent.parent/"🦀️.rs")
 packet=str(Path(painter).parent.parent/"🪣️packet-image-and-blend/🦀️.rs")
 canvas_base,canvas_peer=peer(canvas);packet_base,packet_peer=peer(packet)

s=paint_raw.decode()
s=rep(s,"    ops: Vec<semio_renderer_wgpu_scene_state::CanvasScopeOp>,","    ops: crate::compact_scope_buffer::CanvasCompactScopeBuffer,")
s=rep(s,"    stack: [Option<(usize, semio_ui_draw_contract::GroupMark)>; semio_ui_draw_contract::GROUP_ALPHA_DEPTH],","    stack: crate::compact_scope_stack::CanvasCompactScopeStack,")
s=rep(s,"ops: Vec<semio_renderer_wgpu_scene_state::CanvasScopeOp>, sources:","ops: crate::compact_scope_buffer::CanvasCompactScopeBuffer, sources:")
s=rep(s,"stack: [None; semio_ui_draw_contract::GROUP_ALPHA_DEPTH]", "stack: crate::compact_scope_stack::CanvasCompactScopeStack::default()")
s=rep(s,"        use semio_renderer_wgpu_scene_state::{CanvasScopeIdentity, CanvasScopeOp};","        use crate::indexed_scope_planner::CanvasCompactScopeOp;\n        if !self.ops.matches_input(&self.layers) { return Err(CanvasCandidatePaintError::InvalidPlan); }")
s=rep(s,"if self.stack.iter().any(Option::is_some) { return Err(CanvasCandidatePaintError::InvalidPlan); }","if !self.stack.is_empty() { return Err(CanvasCandidatePaintError::InvalidPlan); }")
needle="semio_renderer_wgpu_canvas2d_host::paint(scene, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);"
assert s.count(needle)==3
at=s.rfind(needle);s=s[:at]+s[at:].replace(needle,needle.replace("::paint(scene, inner","::paint_layers(scene, &self.layers, inner"),1)
a=s.index("        match &self.ops[self.index] {");b=s.index("                let sources = &self.sources;",a)
dispatch="""        let operation = self.ops.get(self.index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
        match operation {
            op @ (CanvasCompactScopeOp::BeginGroup(_) | CanvasCompactScopeOp::BeginLayer(_)) => {
                if !self.stack.can_begin() { return Err(CanvasCandidatePaintError::InvalidPlan); }
                let (opacity, mode) = match op {
                    CanvasCompactScopeOp::BeginGroup(reference) => {
                        let group = self.layers.get(reference.layer).and_then(|layer| layer.groups.get(reference.depth)).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                        (group.opacity, group.blend_mode.as_str())
                    }
                    CanvasCompactScopeOp::BeginLayer(index) => {
                        let layer = self.layers.get(index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                        (layer.opacity.unwrap_or(1.0), layer.blend_mode.as_deref().unwrap_or("normal"))
                    }
                    _ => return Err(CanvasCandidatePaintError::InvalidPlan),
                };
                let serial = self.serial.checked_add(1).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let blend = canvas_group_blend(mode).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let mark = ctx.draw.begin_group(inner, opacity, blend, true, serial).map_err(CanvasCandidatePaintError::Group)?;
                if !self.stack.begin(op, mark) { return Err(CanvasCandidatePaintError::InvalidPlan); }
                self.serial = serial;
            }
            op @ (CanvasCompactScopeOp::EndGroup(_) | CanvasCompactScopeOp::EndLayer(_)) => {
                let mark = self.stack.peek_end(op).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                ctx.draw.end_group(mark).map_err(CanvasCandidatePaintError::Group)?;
                self.stack.end(op).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
            }
            CanvasCompactScopeOp::Paint(index) => {
                let isolated_node = self.stack.isolates(index);
                let layer = self.layers.get(index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
"""
s=s[:a]+dispatch+s[b:]
s=rep(s,"let plan = crate::scope_retirement::CanvasScopePlanRetirement::new(std::mem::take(&mut painter.ops));","let plan = std::mem::take(&mut painter.ops);")
s=rep(s,"""        Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Advances one admitted unit""","""        if !self.painter.stack.is_empty() { return Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() }); }
        Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Advances one admitted unit""")
s=rep(s,"""        if self.painter.layers.capacity() != 0 { drop(std::mem::take(&mut self.painter.layers)); }
        else {""","""        if self.painter.layers.capacity() != 0 { drop(std::mem::take(&mut self.painter.layers)); }
        else if !self.painter.stack.is_empty() { self.painter.stack.clear(); }
        else {""")
# Read the exact current scene-node and input peers.
with ZipFile(g/"canvas-compact-extra-peer-dec13.zip") as z:
 q2=json.loads(z.read("manifest.json"))
 node=str(Path(painter).parent.parent/"🖼️scene-nodes-and-image-upload/🦀️.rs")
 def extra_peer(path):
  rows=[q2["entries"][path]]+[x for x in q2["matches"] if x["path"]==path]
  row=max(rows,key=lambda x:x["hlc"]);h=row["sha256"];body=z.read("peer/"+h);assert sha256(body).hexdigest()==h;return h,body.decode()
 node_base,node_peer=extra_peer(node)
 assert extra_peer(scene_input)[0]==scene_input_base
def apply_node_patch(original):
 import re
 patch=(p/"canvas-raster-requests-dec13.guarded.patch").read_text().splitlines(keepends=True)
 tag="--- a/"+node+"\n";assert patch.count(tag)==1
 start=patch.index(tag)+2
 lines=original.splitlines(keepends=True);result=[];cursor=0
 while start<len(patch) and not patch[start].startswith("--- "):
  match=re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@",patch[start]);assert match,patch[start]
  pos=int(match.group(1))-1;assert pos>=cursor;result.extend(lines[cursor:pos]);cursor=pos;start+=1
  while start<len(patch) and patch[start][:1] in (" ","+","-"):
   op=patch[start][0];text=patch[start][1:]
   if op!="+":
    assert cursor<len(lines) and lines[cursor]==text,(cursor,text)
    cursor+=1
   if op!="-":result.append(text)
   start+=1
 result.extend(lines[cursor:])
 return "".join(result)
node_out=apply_node_patch(node_peer)

# Validate end ordering before the draw operation consumes the group.
stack_source=stack_raw.decode()
stack_source=rep(stack_source,"    pub fn end(&mut self, op: CanvasCompactScopeOp) -> Option<GroupMark> {","    pub fn peek_end(&self, op: CanvasCompactScopeOp) -> Option<GroupMark> {")
stack_source=rep(stack_source,"""        self.entries[index] = None; self.len = index; Some(mark)
    }
    /// 🫥 Reports""","""        Some(mark)
    }
    /// 📤 Removes a scope after its draw operation has succeeded.
    pub fn end(&mut self, op: CanvasCompactScopeOp) -> Option<GroupMark> {
        let mark = self.peek_end(op)?;
        let index = self.len.checked_sub(1)?;
        self.entries[index] = None; self.len = index; Some(mark)
    }
    /// 🫥 Reports""")

# Exact typed wire required by the independently staged typed projection.
w=rep(wire_raw.decode(),"    pub gumball: Option<serde_json::Value>,\n","    pub gumball: CanvasGumballValue,\n")
w+="\n"+(p/"typed-canvas-gumball-dec13.rs").read_text().split("\n",1)[1]
w+="\n"+(p/"canvas-layer-retirement-typed-gumball-dec13.rs").read_text().split("\n",1)[1]
assert sha256(w.encode()).hexdigest()=="2ae9d6d5f37b35b47cce45f56685b1d97be25b42f3bb91abd9d10546d49eb57c"
h=host_raw.decode();a=h.index("/// 🧿️ The `gumball` record of a `meta:gumball` layer.");b=h.index("#[derive(Deserialize)]\nstruct MetaLayer",a)
h=h[:a]+"pub use semio_renderer_wgpu_scene_state::GumballMeta;\n\n"+h[b:]
a=h.index("fn meta_from_layers(");b=h.index("\npub fn publish(",a)
h=h[:a]+"""fn meta_from_layers(layers: &[semio_renderer_wgpu_scene_state::CanvasLayer]) -> Option<&GumballMeta> {
    use semio_renderer_wgpu_scene_state::CanvasGumballValue;
    let mut selected = None;
    for layer in layers {
        match &layer.gumball {
            CanvasGumballValue::Invalid => return None,
            CanvasGumballValue::Valid(meta) if selected.is_none() && layer.role.as_deref() == Some("meta") && meta.active => selected = Some(meta),
            _ => {}
        }
    }
    selected
}
"""+h[b:]
h=h.replace("handle_at(&meta, &view, local_x, local_y)","handle_at(meta, &view, local_x, local_y)").replace("gesture: begin(&meta, kind, local_x, local_y)","gesture: begin(meta, kind, local_x, local_y)")
h=rep(h,"pub fn paint(scene: &UiComponentSceneNode, layers: &[semio_renderer_wgpu_scene_state::CanvasLayer],","pub fn paint_layers(scene: &UiComponentSceneNode, layers: &[semio_renderer_wgpu_scene_state::CanvasLayer],")
anchor="/// 🎨️ Paints the armed gumball of `scene`"
pos=h.index(anchor)
wrapper="""/// 🎨 Paints the scene's authored gumball on the immediate scene route.
pub fn paint(scene: &UiComponentSceneNode, inner: Rect, camera: (f64, f64, f64), theme: &semio_ui_theme::Theme, draw: &mut semio_ui_draw_contract::DrawList) {
    let Some(canvas) = scene.canvas_2d.as_ref() else { return };
    let Ok(layers) = serde_json::from_str::<Vec<semio_renderer_wgpu_scene_state::CanvasLayer>>(&canvas.folded_layers_json()) else { return };
    paint_layers(scene, &layers, inner, camera, theme, draw);
}

"""
h=h[:pos]+wrapper+h[pos:]
st=rep(state_raw.decode(),"    GumballConfig, GumballGesture, GumballGestureActions, GumballHandle,\n","    CanvasGumballValue, GumballMeta, CanvasLayerRetirement, CanvasLayerRetirementBlocker, GumballConfig, GumballGesture, GumballGestureActions, GumballHandle,\n")
c=rep(cargo_raw.decode(),'serde_json = "1.0.140"','serde_json = { version = "1.0.140", features = ["raw_value"] }',2)
# Both duplicate entries need the same feature declaration to keep TOML consistency.
r=root_raw.decode()
newmods=[("group_retirement","♻️groups","canvas-group-list-retirement-dec13.rs"),("source_retirement","♻️source","canvas-source-list-retirement-dec13.rs"),("field_retirement","♻️field","canvas-layer-field-retirement-dec13.rs"),("parts_retirement","♻️parts","canvas-compact-retirement-parts-dec13.rs")]
files={}
for name,folder,file in newmods:
 r+=f'\n#[path = "{folder}/🦀️.rs"]\nmod {name};\n'
 path=str(Path(root).parent/folder/"🦀️.rs")
 files[path]=(None,(p/file).read_bytes())
r+='\nmod raster_retirement { pub use crate::canvas2d::raster_retirement::*; }\n'
helper=(p/"canvas-raster-requests-dec13.rs").read_text()
helper=helper.replace("#[derive(Default)]", "#[derive(Default, semio_framework_value::RetireOwned)]")
helper=helper.replace("struct CanvasRasterRequest {", "#[derive(semio_framework_value::RetireOwned)]\npub struct CanvasRasterRequest {")
helper=helper.replace("    pub fn publish_next(&mut self)", "    pub fn restore_next_owned(&mut self, request: CanvasRasterRequest) {\n        self.source_bytes += request.surface_id.len() + request.layer_id.len() + request.source.len();\n        self.requests.push_front(request);\n    }\n\n    pub fn publish_next(&mut self)")
helper=helper.replace("    pub fn publish_next(&mut self)", "    pub fn has_requests(&self) -> bool { !self.requests.is_empty() }\n\n    pub fn publish_next(&mut self)")
helper=helper.replace("    pub fn publish_next(&mut self)", "    pub fn take_next_owned(&mut self) -> Option<CanvasRasterRequest> {\n        let request = self.requests.pop_front()?;\n        self.source_bytes -= request.surface_id.len() + request.layer_id.len() + request.source.len();\n        Some(request)\n    }\n\n    pub fn publish_next(&mut self)")
packet_out=rep(packet_peer,"pub fn draw_checkerboard(",helper+"\npub fn draw_checkerboard(")
packet_out+="\npub(crate) mod raster_retirement {\nuse super::*;\n"+(p/"canvas-raster-requests-retirement-dec13.rs").read_text().split("\n",1)[1]+"\n}\n"
canvas_out=rep(canvas_peer,"    CANVAS2D_SELECTION_GLOW, CANVAS2D_SELECTION_RING,","    CanvasRasterRequests, CanvasRasterRequest, CanvasRasterRequestError, CANVAS2D_SELECTION_GLOW, CANVAS2D_SELECTION_RING,")
canvas_out=rep(canvas_out,"    render_canvas_shape_fill,","    render_canvas_shape_fill, CanvasGroupPainter, CanvasCandidatePaintError, CanvasPainterClose, CanvasPainterCloseError, CanvasPainterCloseStep,")
canvas_out+="\npub(crate) use packet_image_and_blend::raster_retirement;\n"
files.update({stack:(stack_base,stack_source.encode()),painter:(paint_base,s.encode()),root:(root_base,r.encode()),wire:(wire_base,w.encode()),host:(host_current,h.encode()),state:(state_base,st.encode()),cargo:(cargo_base,c.encode()),canvas:(canvas_base,canvas_out.encode()),packet:(packet_base,packet_out.encode()),node:(node_base,node_out.encode()),scene_input:(scene_input_base,scene_input_raw)})
deps={stack:{"stage":scope,"sha256":sha256(stack_raw).hexdigest()},painter:{"stage":base16,"sha256":sha256(paint_raw).hexdigest()},root:{"stage":scope,"sha256":sha256(root_raw).hexdigest()},**{k:{"stage":groups,"sha256":sha256(v).hexdigest()} for k,v in [(wire,wire_raw),(host,host_raw),(state,state_raw),(cargo,cargo_raw),(scene_input,scene_input_raw)]}}
assert all(len(str(Path(k).resolve()))<=256 for k in files)
manifest={"version":1,"id":"wgpu-canvas-compact-painter-binding-dec13","lane":"agent","title":"Bind Compact Canvas Scope To Retained Painter","bases":{k:v[0] for k,v in files.items()},"dependencies":deps,"typed_wire":sha256(w.encode()).hexdigest(),"pending_dependencies":{n:sha256((p/n).read_bytes()).hexdigest() for n in ("binary-source-preallocated-bound-dec13.guarded.patch","canvas-raster-conversion-preallocated-bound-dec13.guarded.patch")}}
entries={"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),**{"tree/"+k:v[1] for k,v in files.items()}}
out=g/"wgpu-canvas-compact-painter-binding-dec13.zip"
with ZipFile(out,"w",ZIP_DEFLATED) as z:
 for k,v in sorted(entries.items()):z.writestr(ZipInfo(k),v,compress_type=ZIP_DEFLATED)
with ZipFile(out) as z:assert z.testzip() is None
print(json.dumps({"sha256":sha256(out.read_bytes()).hexdigest(),"paths":len(files),"wire":sha256(w.encode()).hexdigest()},ensure_ascii=False))
