import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { spawnSync } from "node:child_process";
import sharp from "sharp";
const root = dirname(import.meta.path);
const fixture = JSON.parse(readFileSync(resolve(root, "referenced-assets.fixture.json"), "utf8"));
const rust = (s: string) => JSON.stringify(s);
const mask = (m: any) => m?.imageKey ? `Some(Mask{image_key:Some(${rust(m.imageKey)}.into())})` : "None";
const node = (n: any): string => n.kind === "pixel" ? `RasterLayerNode::Pixel{image_key:${n.imageKey ? `Some(${rust(n.imageKey)}.into())` : "None"},mask:${mask(n.mask)}}` : n.kind === "group" ? `RasterLayerNode::Group{mask:${mask(n.mask)},children:vec![${n.children.map(node).join(",")}]}` : "RasterLayerNode::Adjustment{}";
const source = `extern crate self as semio_s_artifact_raster_raster_model;
pub struct Mask {pub image_key:Option<String>}
pub enum RasterLayerNode {Pixel{image_key:Option<String>,mask:Option<Mask>},Group{mask:Option<Mask>,children:Vec<RasterLayerNode>},Adjustment{}}
#[path=${rust(resolve(root, "referenced-assets-candidate.rs"))}] mod candidate;
fn main(){let mut deep=vec![RasterLayerNode::Adjustment{}];for _ in 0..34 {deep=vec![RasterLayerNode::Group{mask:None,children:deep}]}assert!(candidate::asset_is_referenced(&deep,"unknown"));assert!(!candidate::asset_is_referenced(&[],"unknown"));let layers=vec![${fixture.layers.map(node).join(",")}];for k in std::env::args().skip(1){if candidate::asset_is_referenced(&layers,&k){println!("{}",k)}}}
`;
const generated=resolve(root,"🗑️generated");
mkdirSync(generated,{recursive:true});
const src=resolve(generated,"referenced-assets-test.rs"), bin=resolve(generated,"referenced-assets-test");
writeFileSync(src,source);
let selected:string[];
if(process.env.RASTER_PROJECTION_INDEPENDENT_ONLY === "1"){
 const refs=new Set<string>();
 const visit=(nodes:any[])=>nodes.forEach(n=>{if(n.kind==="pixel"&&n.imageKey)refs.add(n.imageKey);if((n.kind==="pixel"||n.kind==="group")&&n.mask?.imageKey)refs.add(n.mask.imageKey);if(n.kind==="group")visit(n.children)});
 visit(fixture.layers);
 selected=Object.keys(fixture.assets).filter(k=>refs.has(k)).sort();
}else{
 const compiler=process.env.RASTER_RUSTC;
 if(!compiler)throw new Error("Set RASTER_RUSTC to repo-managed rustc binary");
 const compile=spawnSync("repo",["capacity","run","--memory=256","--",compiler,src,"-o",bin],{encoding:"utf8"});
 if(compile.status!==0) throw new Error(compile.stderr+compile.stdout);
 const keys=[...Object.keys(fixture.assets),fixture.missingKey];
 const run=spawnSync(bin,keys,{encoding:"utf8"});
 if(run.status!==0)throw new Error(run.stderr);
 selected=run.stdout.trim().split("\n").filter(Boolean).sort();
}
if(JSON.stringify(selected)!==JSON.stringify(fixture.expectedKeys))throw new Error("selection mismatch "+JSON.stringify(selected));
const rgba=(v:number[])=>Buffer.from(v);
async function render(assets:Record<string,number[]>,layers:any[]):Promise<Buffer>{
 let out=Buffer.from([0,0,0,0]);
 for(const layer of layers){
  if(layer.visible===false) continue;
  let input:Buffer;
  if(layer.kind==="group") input=await render(assets,layer.children);
  else if(layer.kind==="pixel") input=rgba(assets[layer.imageKey] ?? [0,0,0,0]);
  else continue;
  if(layer.mask?.enabled){const m=rgba(assets[layer.mask.imageKey] ?? [0,0,0,0]);input=await sharp(input,{raw:{width:1,height:1,channels:4}}).composite([{input:m,raw:{width:1,height:1,channels:4},blend:"dest-in"}]).raw().toBuffer();}
  out=await sharp(out,{raw:{width:1,height:1,channels:4}}).composite([{input,raw:{width:1,height:1,channels:4},blend:"over"}]).raw().toBuffer();
 }
 return out;
}
const filtered=Object.fromEntries(selected.map((key:string)=>[key,fixture.assets[key]]));
for(const layers of [fixture.layers,fixture.layers.map((x:any)=>x.kind==="group"?{...x,visible:true,mask:{...x.mask,enabled:true},children:x.children.map((c:any)=>({...c,visible:true}))}:x)]){
 const full=await render(fixture.assets,layers), small=await render(filtered,layers);
 if(!full.equals(small)) throw new Error("Sharp render changed");
}
if(Object.keys(fixture.assets).length!==5||selected.length!==4)throw new Error("unexpected asset counts");
console.log(JSON.stringify({fixtureAssets:5,projectedAssets:4,selected,sharpComparisons:2,rustCandidateTested:process.env.RASTER_PROJECTION_INDEPENDENT_ONLY !== "1"}));
