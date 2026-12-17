#!/usr/bin/env python3
"""🧷 Reconcile captured binding identities and funded JSON publication."""
from hashlib import sha256
from json import dumps, loads
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
root = ticket / "🗑️generated"
closure = root / "draw-artboard-paired-lane-dec12.zip"
capture = root / "artboard-paired-current-bases-dec12.zip"
assert sha256(closure.read_bytes()).hexdigest() == "3250bda6d26fee13570b08a433d0a843f0781c4d1cf58aacc01293ba8e36476d"
assert sha256(capture.read_bytes()).hexdigest() == "7896f5b817b1ac068a59fa47a88dad8f7061aba59ae0892d08471a52d847d77e"
with ZipFile(closure) as z:
    files = {name:z.read(name) for name in z.namelist()}
with ZipFile(capture) as z:
    data = loads(z.read("manifest.json"))
    heads = dict(data["entries"])
    for event in sorted(data["matches"], key=lambda row:row["hlc"]): heads[event["path"]] = event
manifest = loads(files["stage.json"])
def path(token):
    value, = (name for name in manifest["bases"] if token in name)
    return value
binding = path("🗺scene-bindings/🦀️.rs")
turn = path("✍scene-json-turn/🦀️.rs")
candidate = path("🧮candidate-json/🦀️.rs")
parent = path("🧵️mounted/🦀️.rs")
guards = {binding:"cd7c9b16464793352cd09496b869281ffc9f8ade52b1f76cc7757388f1e1643f",turn:"a6ba0e34165516ec36b53048b2b6d19aff685b8c64c06e6345e4be02b6bef8be",candidate:"797834158ab9481f7e60fe70b0cb90fc8ef1c60d901e669158ecb1d3f2f0f128",parent:"6445e8d64b9f63224087cbf96b7198a3067e0e8a7a844b0b5e71320d90150106"}
assert all(heads[p]["sha256"] == digest for p,digest in guards.items())
def mutate(path, changes):
    code = files["tree/"+path].decode()
    for old,new in changes:
        assert code.count(old) == 1, (path,old)
        code = code.replace(old,new)
    files["tree/"+path] = code.encode()

mutate(binding, [
 ('plan:usize,rows:Vec<SceneBinding>', 'plan:usize,nodes:usize,node_count:usize,assets:usize,asset_count:usize,rasters:usize,raster_count:usize,rows:Vec<SceneBinding>'),
 ('plan:&DocumentScenePlan,rows:Vec<SceneBinding>,grant:', 'plan:&DocumentScenePlan,images:&[RasterText],rows:Vec<SceneBinding>,grant:'),
 ('!rows.is_empty()||rows.capacity()', 'images.len()!=plan.assets.len()||!rows.is_empty()||rows.capacity()'),
 ('plan:std::ptr::from_ref(plan) as usize,rows,node:', 'plan:std::ptr::from_ref(plan) as usize,nodes:plan.nodes.as_ptr() as usize,node_count:plan.nodes.len(),assets:plan.assets.as_ptr() as usize,asset_count:plan.assets.len(),rasters:images.as_ptr() as usize,raster_count:images.len(),rows,node:'),
 ('self.plan==std::ptr::from_ref(plan) as usize&&images.len()==plan.assets.len()', 'self.plan==std::ptr::from_ref(plan) as usize&&self.nodes==plan.nodes.as_ptr() as usize&&self.node_count==plan.nodes.len()&&self.assets==plan.assets.as_ptr() as usize&&self.asset_count==plan.assets.len()&&self.rasters==images.as_ptr() as usize&&self.raster_count==images.len()&&images.len()==plan.assets.len()'),
])
mutate(turn, [(' if demand.copy_bytes>total.maximum_copy_bytes||demand.capacity_bytes>total.maximum_capacity_bytes||demand.release_bytes>total.maximum_release_bytes||demand.depth>total.maximum_depth{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"drawing scene JSON cannot fund its next phase").into())}', ' if demand.copy_bytes>total.maximum_copy_bytes||demand.capacity_bytes>total.maximum_capacity_bytes||demand.release_bytes>total.maximum_release_bytes||demand.depth>total.maximum_depth{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"drawing scene JSON cannot fund its next phase").into())}\n if !cx.admit_work_step(demand)?{return Ok(())}')])
stamp = '''#[derive(Clone,Copy,PartialEq,Eq)]
struct InputStamp{nodes:usize,node_count:usize,assets:usize,asset_count:usize,rasters:usize,raster_count:usize,frame:usize}
impl InputStamp{fn new(plan:&DocumentScenePlan,images:&[RasterText],frame:Option<&SceneFrame>)->Self{Self{nodes:plan.nodes.as_ptr() as usize,node_count:plan.nodes.len(),assets:plan.assets.as_ptr() as usize,asset_count:plan.assets.len(),rasters:images.as_ptr() as usize,raster_count:images.len(),frame:frame.map_or(0,|value|std::ptr::from_ref(value) as usize)}}}
'''
mutate(candidate, [
 ("struct RasterSources<'a>", stamp+"struct RasterSources<'a>"),
 ('asset_sources:bool,spare:', 'asset_sources:bool,input:Option<InputStamp>,roster:usize,spare:'),
 ('asset_sources,spare:', 'asset_sources,input:None,roster:0,spare:'),
 (' pub fn ready(&self)->bool', ' pub fn inputs_match(&self,plan:&DocumentScenePlan,images:&[RasterText],frame:Option<&SceneFrame>)->bool{self.input.is_none_or(|stamp|stamp==InputStamp::new(plan,images,frame))}\n pub fn ready(&self)->bool'),
 ('  if !self.valid(source,build,plan){return Err(invalid().into())}if self.ready(){return Ok(true)}if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}', '''  if !self.valid(source,build,plan)||!self.inputs_match(plan,images,frame)||images.len()!=plan.assets.len(){return Err(invalid().into())}if self.ready(){return Ok(true)}if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  if self.input.is_none(){let g=cx.retained_grant();let bytes=std::mem::size_of::<Option<InputStamp>>();if g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}self.input=Some(InputStamp::new(plan,images,frame));cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
  if self.roster<images.len(){let g=cx.retained_grant();let bytes=std::mem::size_of::<usize>();if g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes{return Ok(false)}let i=self.roster;let image=&images[i];if !image.source.matches(source)||image.index!=i||!image.uri.matches_asset(source,i,&plan.assets[i]){return Err(invalid().into())}self.roster+=1;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(false)}'''),
 ('SceneBindings::admit(source,build,plan,rows,child)', 'SceneBindings::admit(source,build,plan,images,rows,child)'),
])
mutate(parent, [
 ('if !stage.ready(){stage.advance(self.identity,self.job,plan,state.assets.as_deref().unwrap_or(&[]),state.frame.as_ref(),cx)?;return Ok(false)}', 'if !stage.inputs_match(plan,state.assets.as_deref().unwrap_or(&[]),state.frame.as_ref()){return Err(ValueError::invariant("drawing.viewer.json-input-changed").into())}\n    if !stage.ready(){stage.advance(self.identity,self.job,plan,state.assets.as_deref().unwrap_or(&[]),state.frame.as_ref(),cx)?;return Ok(false)}'),
 ('let grant=cx.retained_grant();let extra=std::mem::size_of::<Option<SceneLaneBytes>>();if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items<2', 'let grant=cx.retained_grant();let extra=std::mem::size_of::<Option<SceneLaneBytes>>();if cx.should_yield()||cx.fuel_remaining()<2||grant.maximum_items<2'),
 ('state.json=Some(json);p.copied_items+=1;p.copied_bytes+=extra;cx.consume_retained(p)?;cx.consume_fuel(1);Ok(false)', 'state.json=Some(json);p.copied_items+=1;p.copied_bytes+=extra;cx.consume_retained(p)?;cx.consume_fuel(2);Ok(false)'),
])
manifest["id"] = "draw-scene-binding-turn-peer-dec12"
manifest["title"] = "Bind Scene JSON Inputs and Fund Publication"
for path,digest in guards.items(): manifest["bases"][path] = digest
files["stage.json"] = dumps(manifest,ensure_ascii=False).encode()
for name, extra in (("draw-scene-binding-turn-peer-dec12",b""),("draw-scene-binding-turn-peer-test-dec12",(ticket/"scene-bindings-peer-test-dec12.rs").read_bytes())):
    out = dict(files)
    out["tree/"+binding] += b"\n" + extra
    stage = loads(out["stage.json"]); stage["id"] = name
    out["stage.json"] = dumps(stage,ensure_ascii=False).encode()
    target = root/(name+".zip")
    with ZipFile(target,"x") as z:
        for path,body in out.items(): z.writestr(ZipInfo(path),body,compress_type=ZIP_DEFLATED)
    print(name,sha256(target.read_bytes()).hexdigest())
