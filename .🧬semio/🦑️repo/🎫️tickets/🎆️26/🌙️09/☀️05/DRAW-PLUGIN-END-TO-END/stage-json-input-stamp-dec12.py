#!/usr/bin/env python3
"""🧷 Bind staged JSON turns to the plan, raster roster and frame they began with."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root = Path(__file__).parent / "🗑️generated"
source = root / "draw-mounted-composite-dec12.zip"
capture = root / "draw-json-peer-fresh-dec12.zip"
assert sha256(source.read_bytes()).hexdigest() == "622f9757d9bb78c0a2e9653785eaa6c33d70108aaf148386880cc11d41d960f5"
assert sha256(capture.read_bytes()).hexdigest() == "d4b3dd708bf8d8977d187e26ffaa425ec7f20b4d494d7428025ce07f2cdefe34"
with ZipFile(source) as archive:
    files = {path: archive.read(path) for path in archive.namelist()}
with ZipFile(capture) as archive:
    evidence = loads(archive.read("manifest.json"))
heads = dict(evidence["entries"])
for event in sorted(evidence["matches"], key=lambda row: row["hlc"]):
    heads[event["path"]] = event
manifest = loads(files["stage.json"])
candidate, = (p for p in manifest["bases"] if p.endswith("/🧮candidate-json/🦀️.rs"))
parent, = (p for p in manifest["bases"] if p.endswith("/🧵️mounted/🦀️.rs"))
assert heads[candidate]["sha256"] == "797834158ab9481f7e60fe70b0cb90fc8ef1c60d901e669158ecb1d3f2f0f128"
assert heads[parent]["sha256"] == "6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106"
code = files["tree/" + candidate].decode()
def replace(old, new):
    global code
    assert code.count(old) == 1, old
    code = code.replace(old, new)

replace('struct RasterSources<\'a>', '''#[derive(Clone,Copy,PartialEq,Eq)]
struct InputStamp{nodes:usize,node_count:usize,assets:usize,asset_count:usize,images:usize,image_count:usize,frame:usize}
impl InputStamp{
 fn new(plan:&DocumentScenePlan,images:&[RasterText],frame:Option<&SceneFrame>)->Self{Self{nodes:plan.nodes.as_ptr() as usize,node_count:plan.nodes.len(),assets:plan.assets.as_ptr() as usize,asset_count:plan.assets.len(),images:images.as_ptr() as usize,image_count:images.len(),frame:frame.map_or(0,|f|std::ptr::from_ref(f) as usize)}}
}
struct RasterSources<'a>''')
replace('asset_sources:bool,spare:', 'asset_sources:bool,input:Option<InputStamp>,spare:')
replace('asset_sources,spare:', 'asset_sources,input:None,spare:')
replace(' pub fn ready(&self)->bool', ' pub fn inputs_match(&self,plan:&DocumentScenePlan,images:&[RasterText],frame:Option<&SceneFrame>)->bool{self.input.is_none_or(|stamp|stamp==InputStamp::new(plan,images,frame))}\n pub fn ready(&self)->bool')
replace('  if !self.valid(source,build,plan){return Err(invalid().into())}if self.ready(){return Ok(true)}if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}', '''  if !self.valid(source,build,plan)||!self.inputs_match(plan,images,frame){return Err(invalid().into())}if self.ready(){return Ok(true)}if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  if self.input.is_none(){let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<InputStamp>>();if g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}self.input=Some(InputStamp::new(plan,images,frame));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}''')
files["tree/" + candidate] = code.encode()
code = files["tree/" + parent].decode()
old = '   if !stage.ready(){stage.advance(self.identity,self.job,plan,state.assets.as_deref().unwrap_or(&[]),state.frame.as_ref(),cx)?;return Ok(false)}'
new = '   if !stage.inputs_match(plan,state.assets.as_deref().unwrap_or(&[]),state.frame.as_ref()){return Err(ValueError::invariant("drawing.viewer.json-input-changed").into())}\n' + old
assert code.count(old) == 1
files["tree/" + parent] = code.replace(old, new).encode()
manifest["id"] = "draw-mounted-json-input-stamp-dec12"
manifest["title"] = "Bind Mounted JSON Projection Inputs"
manifest["bases"][candidate] = heads[candidate]["sha256"]
manifest["bases"][parent] = heads[parent]["sha256"]
files["stage.json"] = dumps(manifest, ensure_ascii=False).encode()
target = root / "draw-mounted-json-input-stamp-dec12.zip"
with ZipFile(target, "x") as archive:
    for path, content in files.items():
        archive.writestr(ZipInfo(path), content, compress_type=ZIP_DEFLATED)
print(sha256(target.read_bytes()).hexdigest())
