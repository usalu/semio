import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="tt",outStage="tw"]=process.argv.slice(2);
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
const product="✏️s/🔌️plugins/🏙️bim";
const paths=[...new Bun.Glob("**/🏢️storey-levels/🦀️.rs").scanSync({cwd:product})];
if(paths.length!==1)throw Error("storey level source moved");
const levels=product+"/"+paths[0];
const issued=rows.map(row=>row.path).find(path=>path.endsWith("🎟️original-storeys/🦀️.rs"));
const graph=rows.map(row=>row.path).find(path=>path.endsWith("🕸️model-graph/🦀️.rs"));
const graphTest=rows.map(row=>row.path).find(path=>path.endsWith("🕸️model-graph/🧪️tests/🔬️unit/🦀️.rs"));
const attach=rows.map(row=>row.path).find(path=>path.endsWith("🧲️attach/🦀️.rs")&&!path.includes("🧪️tests"));
const attachTest=rows.map(row=>row.path).find(path=>path.endsWith("🧲️attach/🧪️tests/🔬️unit/🦀️.rs"));
const editor=rows.map(row=>row.path).find(path=>path.endsWith("📤️export-model/🦀️.rs")&&!path.includes("🧪️tests"));
const ifc=rows.map(row=>row.path).find(path=>path.endsWith("📤️export/🏗️ifc/🦀️.rs"));
const quantity=rows.map(row=>row.path).find(path=>path.endsWith("🧮️quantities/🦀️.rs")&&!path.includes("🚪️io"));
if(!issued||!graph||!graphTest||!attach||!attachTest||!editor||!ifc||!quantity)throw Error("storey authority roster changed");
if(rows.some(row=>row.path===levels))throw Error("storey level owning source is already staged");
const levelPreimage=readFileSync(resolve(root,levels));
const domain="semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels";
const previous="semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::original_storeys::OriginalStoreyLevels";
const quantityDomain="semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities";
const ownerModule=once(new TextDecoder().decode(levelPreimage),"//#region 🔖️Value",`#[path = "../🕸️model-graph/🎟️original-storeys/🦀️.rs"]
mod original;
pub use original::OriginalStoreyLevels;

//#region 🔖️Value`);
let issuer=once(current(issued),"use "+domain+"::{resolve, StoreyLevel};","use super::{resolve, StoreyLevel};");
issuer=once(issuer,"use protocol::{InferenceError, InferenceValues, InferenceWorkFailure};","use semio_os_kernel::{InferenceError, InferenceValues, InferenceWorkFailure};");
const getAnchor="    pub fn get(&self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, key: &str) -> Option<StoreyLevel> {";
issuer=once(issuer,getAnchor,`    pub fn get_in_scope(
        &self,
        read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>,
        key: &str,
        cx: &StepContext<'_>,
    ) -> Result<Option<StoreyLevel>, InferenceWorkFailure> {
        let Some(source) = self.source else { return Ok(None); };
        if source.operation != cx.operation() || source.generation != cx.generation()
            || source.parent != cx.original_source_parent()?.source_identity()?
        {
            return Err(ValueError::invariant("original storey reader changed").into());
        }
        Ok(self.get(read, key))
    }

`+getAnchor);
let a=once(current(attach),"use "+domain+"::StoreyLevel;","use "+domain+"::{OriginalStoreyLevels, StoreyLevel};");
a=once(a,"        roof_level: &StoreyLevel,","        roof_levels: &OriginalStoreyLevels,");
a=once(a,"        let (roof_id, _) = model.roofs.get_index(roof_ordinal)","        let (roof_id, roof) = model.roofs.get_index(roof_ordinal)");
a=once(a,"        let reference = roof_level.top_elevation + underside.base_offset;",`        let level = roof_levels.get_in_scope(read, &roof.storey, cx)?
            .ok_or_else(|| ValueError::invariant("original roof attachment level is unavailable"))?;
        let reference = level.top_elevation + underside.base_offset;`);
let at=once(current(attachTest),"    use std::sync::Arc;\n\n    let source = include_str!",`    use std::sync::Arc;
    use ${domain}::OriginalStoreyLevels;

    let source = include_str!`);
at=once(at,"    let mut roof_rows = roofs::OriginalGableUnderside::default();","    let mut roof_rows = roofs::OriginalGableUnderside::default();\n    let mut roof_levels = OriginalStoreyLevels::default();");
at=once(at,"    let mut compared = 0;",`    assert!((0..(1 << 16)).any(|_| caller.turn(grant, |cx| Ok(roof_levels.step(&read, revision, cx))).expect("roof storey turn").expect("issued storey progress")));
    let mut compared = 0;`);
at=once(at,"&shape_rows, &roof_rows, level, cx);","&shape_rows, &roof_rows, &roof_levels, cx);");
at=once(at,`        assert!(caller.turn(denied, |cx| Ok(make(cx))).expect("denied inline surface turn")`,`        assert!(caller.turn(grant, |cx| Ok(OriginalSampledAttachment::adopt_roof_top(
            &read, revision, wall_ordinal, roof_ordinal, &shape_rows, &roof_rows, &OriginalStoreyLevels::default(), cx)))
            .expect("missing issued roof storey turn").is_err());
        assert!(caller.turn(denied, |cx| Ok(make(cx))).expect("denied inline surface turn")`);
at=once(at,"    assert!(roof_rows.terminal_is_empty());\n    let mut owner",`    assert!(roof_rows.terminal_is_empty());
    for _ in 0..(1 << 16) {
        if roof_levels.terminal_is_empty() { break; }
        caller.retirement_turn(grant, |cx| Ok(roof_levels.close_step(cx))).expect("roof storeys close turn").expect("funded storey close");
    }
    assert!(roof_levels.terminal_is_empty());
    let mut owner`);
const f=current(ifc);
if(f.split(previous).length<2)throw Error("IFC storey import moved");
const changed=new Map([
 [levels,ownerModule],
 [issued,issuer],
 [graph,once(current(graph),'#[path = "🎟️original-storeys/🦀️.rs"]\npub mod original_storeys;\n',"")],
 [graphTest,once(current(graphTest),previous,domain+"::OriginalStoreyLevels")],
 [editor,once(current(editor),previous,domain+"::OriginalStoreyLevels")],
 [ifc,f.replaceAll(previous,quantityDomain+"::OriginalStoreyLevels")],
 [quantity,once(current(quantity),"pub use "+domain+"::vertical_of;","pub use "+domain+"::{vertical_of, OriginalStoreyLevels};")],
 [attach,a],
 [attachTest,at],
]);
before.set(levels,levelPreimage);
rows.push({path:levels,pre:sha(levelPreimage),post:sha(ownerModule)});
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
