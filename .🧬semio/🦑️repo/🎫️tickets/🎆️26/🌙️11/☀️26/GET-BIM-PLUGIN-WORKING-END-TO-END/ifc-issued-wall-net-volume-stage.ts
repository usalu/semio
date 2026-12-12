import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="sb",outStage="sd"]=process.argv.slice(2);
if(!/^[a-z0-9]{2}$/.test(baseStage)||!/^[a-z0-9]{2}$/.test(outStage))throw Error("stage name changed");
const from=join(gen,baseStage), out=join(gen,outStage);
if(existsSync(out))throw Error("candidate already exists");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
type Row={path:string;pre:string;post:string};
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8"));
const patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("upstream patch changed");
const rows:Row[]=desc.files;
const before=new Map<string,Uint8Array>(rows.map(row=>{
 const data=readFileSync(resolve(root,row.path));
 if(sha(data)!==row.pre)throw Error("preimage changed: "+row.path);
 return [row.path,data];
}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const upstream=applyToolingPatchImagesV1(before,patch);
for(const row of rows)if(sha(upstream.get(row.path)!)!==row.post)throw Error("upstream image changed: "+row.path);
const layout="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/";
const main=layout+"🦀️.rs", joins=layout+"🔗️joins/🦀️.rs";
const current=(path:string)=>Buffer.from(upstream.get(path)!).toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
const source=rows.map(row=>row.path).find(path=>path.endsWith("🧮️quantities/🦀️.rs")&&!path.includes("🚪️io"));
const tests=rows.map(row=>row.path).find(path=>path.endsWith("🧮️quantities/🧪️tests/🔬️unit/🦀️.rs"));
if(!source||!tests)throw Error("quantity candidate changed");
let data=current(source);
data=once(data,"wall_layout::{WallLayout, WallShape}","wall_layout::{OriginalWallShapes, WallLayout, WallShape}");
data=once(data,`pub struct WallNetVolume<'a> {
    axis: &'a Axis,
    layers: &'a [Layer],`,`pub struct WallNetVolume {`);
data=once(data,"impl<'a> WallNetVolume<'a> {","impl WallNetVolume {");
data=once(data,`    pub fn new(wall: &'a Wall, layers: &'a [Layer], section: WallVolumeSection, gross_volume: f64, thickness: f64, height: f64, cut_area: f64) -> Self {
        Self { axis: &wall.axis, layers, section,`,`    pub fn new(section: WallVolumeSection, gross_volume: f64, thickness: f64, height: f64, cut_area: f64) -> Self {
        Self { section,`);
data=once(data,"Borrows authored layers and receives the measured height and union of valid cuts.","Receives the measured height and union of valid cuts.");
data=once(data,"pub fn step(&mut self, paid: impl FnOnce() -> bool) -> Option<f64> {","pub fn step(&mut self, wall: &Wall, layers: &[Layer], paid: impl FnOnce() -> bool) -> Option<f64> {");
data=once(data,"if self.layers.is_empty() {","if layers.is_empty() {");
data=once(data,"let Some(layer) = self.layers.get(self.index) else {","let Some(layer) = layers.get(self.index) else {");
data=once(data,"layer_net_volume(self.axis, interfaces,","layer_net_volume(&wall.axis, interfaces,");
data=once(data,"/// ✂️ The area of the union of rectangles",readFileSync(resolve(import.meta.dir,"ifc-issued-wall-net-volume.rs.in"),"utf8")+"\n/// ✂️ The area of the union of rectangles");
let fixture=current(tests);
fixture=once(fixture,"WallNetVolume::new(wall, layers, WallVolumeSection::from_layout(layout)","WallNetVolume::new(WallVolumeSection::from_layout(layout)");
fixture=once(fixture,"cursor.step(|| false)","cursor.step(wall, layers, || false)");
fixture=once(fixture,"cursor.step(|| true)","cursor.step(wall, layers, || true)");
const changed=new Map([[source,data],[tests,fixture]]);
function section(path:string,old:string,output:string):string {
 if(!old.endsWith("\n")||!output.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=output.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const retained=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=retained+[...changed].map(([path,data])=>section(path,Buffer.from(before.get(path)!).toString("utf8"),data)).join("");
const verified=applyToolingPatchImagesV1(before,nextPatch);
const files=rows.map(row=>{
 const post=sha(verified.get(row.path)!);
 if(post!==(changed.has(row.path)?sha(changed.get(row.path)!):row.post))throw Error("unrelated image changed: "+row.path);
 return {...row,post};
});
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),nextPatch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),inputs:desc.inputs?.length??0}));
