from pathlib import Path
import difflib,json,re,sys

ticket=Path(sys.argv[1])
ui=Path("🧰️framework/🔨️modules/🖱️ui")
scene=ui/"🎬️scene"
rust=scene/"🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs"
fixture_path=scene/"🧪️tests/🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json"
changes={}
def edit(path, replacements):
 old=path.read_text()
 new=changes.get(path,old)
 for before, after in replacements:
  assert new.count(before)==1,(str(path),before,new.count(before))
  new=new.replace(before,after,1)
 changes[path]=new
def wire_hash(payload):
 value=0xcbf29ce484222325
 for b in payload.encode():
  value=((value^b)*0x100000001b3)&0xffffffffffffffff
 return f"{value:016x}"

fixture=json.loads(fixture_path.read_text())
raster="rasterSources"
field="rasterSourcesJson"
key=fixture["laneKeyPrefix"]+raster
assert len(fixture["lanes"])==2 and field not in fixture["roundTrip"]["assembled"]
fixture["lanes"].append({"lane":raster,"field":field,"bodyKey":key,"optional":True})
data="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAACXBIWXMAAAPoAAAD6AG1e1JrAAAADUlEQVR4nGN4riX0HwAFQgIjzK06fwAAAABJRU5ErkJggg=="
payload=json.dumps([["asset:seal",data]],separators=(",",":"))
round_trip=fixture["roundTrip"]
layers=json.dumps([{"id":"seal","image":{"assetId":"asset:seal","width":1,"height":1}}],separators=(",",":"))
round_trip["assembled"]["layersJson"]=layers
layers_key=fixture["laneKeyPrefix"]+"layers"
round_trip["laneTexts"][layers_key]=layers
round_trip["spine"]["lanes"].append({"lane":"layers","bytes":len(layers.encode()),"hash":wire_hash(layers)})
round_trip["assembled"][field]=payload
round_trip["laneTexts"][key]=payload
round_trip["spine"]["lanes"].append({"lane":raster,"bytes":len(payload.encode()),"hash":wire_hash(payload)})
changes[fixture_path]=json.dumps(fixture,indent=2,ensure_ascii=False)+"\n"

edit(rust,[
 ("    pub tool_run_trace: Option<String>,","    pub tool_run_trace: Option<String>,\n    /// 📸️ Sources referenced by image asset ID in the retained layer payload.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub raster_sources_json: Option<String>,"),
 ("tool_run_trace: None, lanes: Vec::new()","tool_run_trace: None, raster_sources_json: None, lanes: Vec::new()"),
 ("    tool_run_trace: Option<String>,\n    #[serde(default)]","    tool_run_trace: Option<String>,\n    #[serde(default)]\n    raster_sources_json: Option<String>,\n    #[serde(default)]"),
 ("        value_push_option(&mut entries, \"toolRunTrace\", &self.tool_run_trace);","        value_push_option(&mut entries, \"toolRunTrace\", &self.tool_run_trace);\n        value_push_option(&mut entries, \"rasterSourcesJson\", &self.raster_sources_json);"),
 ("            tool_run_trace: value_decode_option(&entries, \"toolRunTrace\")?,","            tool_run_trace: value_decode_option(&entries, \"toolRunTrace\")?,\n            raster_sources_json: value_decode_option(&entries, \"rasterSourcesJson\")?,"),
 ("    Layers,\n}","    Layers,\n    RasterSources,\n}"),
 ('[&str; 2] = ["toolRunTrace", "layers"];','[&str; 3] = ["toolRunTrace", "layers", "rasterSources"];'),
 ('[&str; 2] = ["toolRunTrace", "layersJson"];','[&str; 3] = ["toolRunTrace", "layersJson", "rasterSourcesJson"];'),
 ('[&str; 2] = ["framework.scene.canvas2d.toolRunTrace", "framework.scene.canvas2d.layers"];','[&str; 3] = ["framework.scene.canvas2d.toolRunTrace", "framework.scene.canvas2d.layers", "framework.scene.canvas2d.rasterSources"];'),
 ("[bool; 2] = [true, false];","[bool; 3] = [true, false, true];"),
 ("[Self; 2] = [Self::ToolRunTrace, Self::Layers];","[Self; 3] = [Self::ToolRunTrace, Self::Layers, Self::RasterSources];"),
 ("            Self::ToolRunTrace => scene.tool_run_trace.take(),","            Self::ToolRunTrace => scene.tool_run_trace.take(),\n            Self::RasterSources => scene.raster_sources_json.take(),"),
 ("            Self::ToolRunTrace => scene.tool_run_trace = Some(payload),","            Self::ToolRunTrace => scene.tool_run_trace = Some(payload),\n            Self::RasterSources => scene.raster_sources_json = Some(payload),"),
])
edit(scene/"📄️documents/🟦️.ts",[
 ('  readonly toolRunTrace?: string | null;\n  /** 🚚️ The spine','  readonly toolRunTrace?: string | null;\n  readonly rasterSourcesJson?: string | null;\n  /** 🚚️ The spine'),
])
edit(scene/"🛤️lanes/🟦️.ts",[
 ('  { lane: "layers", field: "layersJson", bodyKey: "framework.scene.canvas2d.layers", optional: false },','  { lane: "layers", field: "layersJson", bodyKey: "framework.scene.canvas2d.layers", optional: false },\n  { lane: "rasterSources", field: "rasterSourcesJson", bodyKey: "framework.scene.canvas2d.rasterSources", optional: true },'),
])
edit(ui/"🧬️contract/🧵️retained/🎬️scene/🧾️typed/📇️catalog.json",[
 ('          "toolRunTrace",\n          "?text"\n        ]\n      ]\n    },\n    "World3dScene":','          "toolRunTrace",\n          "?text"\n        ],\n        [\n          "rasterSourcesJson",\n          "?text"\n        ]\n      ]\n    },\n    "World3dScene":'),
])
edit(ui/"🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs",[
 ('        ui_scene::Canvas2dSceneLane::ToolRunTrace => std::mem::swap(&mut scene.tool_run_trace, source),','        ui_scene::Canvas2dSceneLane::ToolRunTrace => std::mem::swap(&mut scene.tool_run_trace, source),\n        ui_scene::Canvas2dSceneLane::RasterSources => std::mem::swap(&mut scene.raster_sources_json, source),'),
])
roots=(Path("✏️s/🔌️plugins"),Path("🧰️framework"))
for root in roots:
 for path in root.rglob("🦀️.rs"):
  if path==rust:continue
  old=changes.get(path)
  if old is None:
   try: old=path.read_text()
   except OSError: continue
  new=re.sub(r"(Canvas2dScene\s*\{[^\n]*?\btool_run_trace\s*:\s*None,)(?=\s*lanes\s*:)",r"\1 raster_sources_json: None,",old)
  new=re.sub(r"(let authored = ui_scene::Canvas2dScene \{[^}]*?\n)(\s*)(lanes:)",r"\1\2raster_sources_json: None,\n\2\3",new)
  if new!=old: changes[path]=new
edit(ui/"🧪️tests/🌳️document-tree-reconcile/🦀️.rs",[
 ('snapshot: Some(local), tool_run_trace: None, lanes: Vec::new(),','snapshot: Some(local), tool_run_trace: None, raster_sources_json: None, lanes: Vec::new(),'),
])
parts=[]
for p, new in changes.items():
 old=p.read_text()
 assert old != new and len(str(p).encode("utf-16-le"))//2 < 256,p
 parts.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p),n=0 if "🖍️draw" in str(p) and "👁️viewer" in str(p) else 3))
(ticket/"editor-raster-source-schema.patch").write_text("".join(parts))
print("staged",len(changes),"files")
print(*changes,sep="\n")
