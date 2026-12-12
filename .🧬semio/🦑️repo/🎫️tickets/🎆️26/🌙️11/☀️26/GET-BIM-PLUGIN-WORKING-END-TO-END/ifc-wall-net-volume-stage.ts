import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="rz",outStage="sa"]=process.argv.slice(2);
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
const home="✏️s/🔌️plugins/🏙️bim";
const paths=[...new Bun.Glob("**/🧮️quantities/🦀️.rs").scanSync({cwd:home})].filter(path=>path.includes("💡️inferences")&&!path.includes("🚪️io"));
if(paths.length!==1)throw Error("quantity source changed");
const source=home+"/"+paths[0], tests=source.replace("quantities/🦀️.rs","quantities/🧪️tests/🔬️unit/🦀️.rs");
const newPaths=[source,tests];
const shaSources=new Map(newPaths.map(path=>{
 if(rows.some(row=>row.path===path))throw Error("quantity source already staged");
 return [path,readFileSync(resolve(root,path))];
}));
let data=Buffer.from(shaSources.get(source)!).toString("utf8");
data=once(data,"use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::WallLayout;","use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{WallLayout, WallShape};");
data=once(data,"::schema::snapshot::values::{Infill, Layer", "::schema::snapshot::values::{Axis, Infill, Layer");
const begin=data.indexOf("fn face_length("),end=data.indexOf("/// ✂️ The area of the union of rectangles",begin);
if(begin<0||end<=begin)throw Error("wall volume math moved");
data=data.slice(0,begin)+readFileSync(resolve(import.meta.dir,"ifc-wall-net-volume.rs.in"),"utf8")+"\n"+data.slice(end);
const a=data.indexOf("    let ratio = |index: usize|"),b=data.indexOf("    let rows = layer_rows(snapshot, layers, &areas, &volumes);",a);
if(a<0||b<=a)throw Error("warm wall math moved");
data=data.slice(0,a)+`    let section = WallVolumeSection::from_layout(layout);
    let interfaces = |index: usize| [index, index + 1].map(|i| layout.layer_offsets.get(i).copied().unwrap_or(0.0));
    let raw: Vec<f64> = layers.iter().enumerate().map(|(index, layer)| section.layer_area(interfaces(index), layer.thickness)).collect();
    let normal = section.factor(raw.iter().sum());
    let areas: Vec<f64> = raw.iter().map(|area| area * normal).collect();
    let height = if layout.top_profile.is_empty() && layout.base_profile.is_empty() || layout.footprint_area <= 0.0 { layout.height } else { layout.volume / layout.footprint_area };
    let volumes: Vec<f64> = layers.iter().enumerate().map(|(index, layer)| layer_net_volume(&wall.axis, interfaces(index), areas[index], height, opening_area, layer.thickness)).collect();
`+data.slice(b);
const changed=new Map([[source,data],[tests,Buffer.from(shaSources.get(tests)!).toString("utf8")+readFileSync(resolve(import.meta.dir,"ifc-wall-net-volume-test.rs.in"),"utf8")]]);
for(const [path,bytes] of shaSources){before.set(path,bytes);rows.push({path,pre:sha(bytes),post:sha(changed.get(path)!)});}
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
