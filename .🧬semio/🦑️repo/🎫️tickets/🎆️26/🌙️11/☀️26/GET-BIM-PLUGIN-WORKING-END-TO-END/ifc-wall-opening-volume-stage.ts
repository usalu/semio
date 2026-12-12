import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="sg",outStage="sh"]=process.argv.slice(2);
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
const path=rows.map(row=>row.path).find(path=>path.endsWith("🧮️quantities/🦀️.rs")&&!path.includes("🚪️io"));
if(!path)throw Error("quantity source changed");
const importPath="semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences";
let data=once(current(path),"pub use "+importPath+"::wall_layout::{OriginalWallShapes, WallShape};","pub use "+importPath+"::wall_layout::{OriginalWallShapes, WallShape};\npub use "+importPath+"::opening_frames::{OriginalFlatOpeningCuts, OriginalHostCutUnion};");
data=once(data,"    /// 🧾️ Retires the fixed slot only under its issuing lease and Original parent.\n    pub fn close_slot(",`    /// 📏️ Checks source-bound opening measures before advancing the wall volume.
    pub fn step_openings_for(
        &mut self,
        read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>,
        ordinal: usize,
        gross: f64,
        height: f64,
        rows: &OriginalFlatOpeningCuts,
        union: &OriginalHostCutUnion,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<Option<f64>, semio_os_kernel::InferenceWorkFailure> {
        use semio_framework_value::ValueError;
        let area = union.area(rows, read, ordinal).ok_or_else(|| ValueError::invariant("original wall opening union unavailable"))?;
        if self.volume.gross_volume.to_bits() != gross.to_bits() || self.volume.height.to_bits() != height.to_bits() || self.volume.cut_area.to_bits() != area.to_bits() {
            return Err(ValueError::invariant("original wall opening measures changed").into());
        }
        self.step_for(read, ordinal, cx)
    }

    /// 🧾️ Retires the fixed slot only under its issuing lease and Original parent.
    pub fn close_slot(`);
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
