import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="rf",outStage="rg"]=process.argv.slice(2);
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
const graph=layout.replace("🧱️wall-layout/","🕸️model-graph/");
const computePath=graph+"🧮️compute/🦀️.rs", sessionPath=graph+"📡️session/🦀️.rs";
for(const path of [computePath,sessionPath]){
 if(before.has(path))throw Error("duplicate checked graph stage path");
 const bytes=readFileSync(resolve(root,path));
 before.set(path,bytes);
 rows.push({path,pre:sha(bytes),post:sha(bytes)});
}
let compute=Buffer.from(before.get(computePath)!).toString("utf8"), session=Buffer.from(before.get(sessionPath)!).toString("utf8");
const anchor="pub fn value(snapshot: &ModelSnapshot, key: &ModelNode, parents: &[ModelValue]) -> ModelValue {";
compute=once(compute,anchor,anchor+`
    match value_checked(snapshot, key, parents, &mut || Ok::<_, std::convert::Infallible>(())) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

/// 🛑️ Computes a graph node without publishing results after a caller checkpoint refuses work.
pub fn value_checked<E>(
    snapshot: &ModelSnapshot,
    key: &ModelNode,
    parents: &[ModelValue],
    checkpoint: &mut impl FnMut() -> Result<(), E>,
) -> Result<ModelValue, E> {`);
const at=compute.indexOf("        ModelNode::Surface(id) => Data::Surface");
const after=compute.indexOf("\n",at);
if(at<0||after<=at)throw Error("surface graph arm changed");
compute=compute.slice(0,at)+`        ModelNode::Surface(id) => {
            use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::attach::surface_of_checked;
            let surface = match semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::authored::references::storey_of(snapshot, id) {
                Some(storey) => surface_of_checked(snapshot, id, &index.level(storey), checkpoint)?,
                None => AttachSurface::default(),
            };
            Data::Surface(Arc::new(surface))
        },`+compute.slice(after);
compute=once(compute,"    wrap(key, data)\n}","    Ok(wrap(key, data))\n}");
session=once(session,"use protocol::os_inference::step_field_cold;","use protocol::os_inference::{step_field_cold, step_field_cold_with};");
const probe="match step_field_cold::<ModelSnapshot, ModelGraph<WANT>>(snapshot, &mut self.cache, &mut update, 16) {";
session=once(session,probe,`match step_field_cold_with::<ModelSnapshot, ModelGraph<WANT>, _>(snapshot, &mut self.cache, &mut update, 16, |snapshot, key, parents| {
                crate::standards::v1::subsets::any::schema::inferences::model_graph::compute::value_checked(snapshot, key, parents, &mut checkpoint)
            })? {`);
const changed=new Map([[computePath,compute],[sessionPath,session]]);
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
