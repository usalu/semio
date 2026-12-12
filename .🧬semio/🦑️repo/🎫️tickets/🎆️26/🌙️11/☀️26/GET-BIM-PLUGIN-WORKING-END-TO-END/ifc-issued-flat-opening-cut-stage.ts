import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="sh",outStage="si"]=process.argv.slice(2);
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
const path=rows.map(row=>row.path).find(path=>path.endsWith("🪟️opening-frames/🦀️.rs")&&!path.includes("🚪️io"));
if(!path)throw Error("opening frames source changed");
let data=current(path);
data=once(data,"wall_layout::{face_ends, WallLayout}","wall_layout::{face_ends, shape_face_ends, OriginalWallShapes, WallLayout}");
data=once(data,"Point2, Profile, Swing};","Point2, Profile, Swing, TopConstraint};");
const a=data.indexOf("pub fn host_issues(cut:"),b=data.indexOf("//#endregion 🔖️Resolution",a);
if(a<0||b<=a)throw Error("opening host validity anchor changed");
data=data.slice(0,a)+`pub fn host_issues(cut: &OpeningCut, host: &HostExtent) -> Vec<OpeningIssue> {
    [OpeningIssue::OutsideHostExtent, OpeningIssue::BelowHostBase, OpeningIssue::AboveHostTop, OpeningIssue::OutsideTrimmedExtent]
        .into_iter().zip(wall_cut_checks(cut, host.length, host.limit(cut), host.trim))
        .filter_map(|(issue, failed)| failed.then_some(issue)).collect()
}

fn wall_cut_checks(cut: &OpeningCut, length: f64, limit: f64, trim: (f64, f64)) -> [bool; 4] {
    let beyond = cut.s_min < -LENGTH_EPS || cut.s_max > length + LENGTH_EPS;
    let above = cut.z_max > limit + LENGTH_EPS;
    let inside = cut.s_min > trim.0 + LENGTH_EPS && cut.s_max < trim.1 - LENGTH_EPS && cut.z_max < limit - LENGTH_EPS;
    [beyond, cut.z_min < -LENGTH_EPS, above, !beyond && !above && !inside]
}

`+readFileSync(resolve(import.meta.dir,"ifc-issued-flat-opening-cut.rs.in"),"utf8")+"\n"+data.slice(b);
const changed=new Map([[path,data]]);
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
