import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"q5"), out=join(gen,"q6"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("q5 changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("q5 postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", ifc=base+"🚪️io/📤️export/🏗️ifc/🦀️.rs", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(images.get(ifc)!).toString("utf8"),b=Buffer.from(images.get(editor)!).toString("utf8");
a=once(a,"#[derive(Clone, Debug, PartialEq)]\npub struct IfcExportArtifact {","#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq)]\npub struct IfcExportArtifact {");
b=once(b,`    if format == "bcf" { return issues_output(model, &artifact); }
    artifact_output(&stem(&model.project.name), artifact)`,`    if format == "bcf" {
        let mut output = issues_output(model, &artifact)?;
        output.ifc_artifact = Some(artifact);
        return Ok(output);
    }
    artifact_output(&stem(&model.project.name), artifact)`);
b=once(b,"    writer: Option<ControlledRetirement<StagedExport>>,\n    snapshot_read:","    writer: Option<ControlledRetirement<StagedExport>>,\n    artifact: Option<ControlledRetirement<IfcExportArtifact>>,\n    snapshot_read:");
b=once(b,"cold_column_refusal: None, writer: None, snapshot_read: None, complete: false","cold_column_refusal: None, writer: None, artifact: None, snapshot_read: None, complete: false");
b=once(b,"        if let Some(writer) = self.writer.as_ref() { return writer.selected_demand(bytes); }\n        if !self.original_storeys.terminal_is_empty()", "        if let Some(writer) = self.writer.as_ref() { return writer.selected_demand(bytes); }\n        if let Some(artifact) = self.artifact.as_ref() { return artifact.selected_demand(bytes); }\n        if !self.original_storeys.terminal_is_empty()");
b=once(b,`        if !self.original_storeys.terminal_is_empty() {
            let before = cx.retained_progress();`,`        if let Some(artifact) = self.artifact.as_mut() {
            let bytes = cx.retained_grant().maximum_copy_bytes;
            let demand = artifact.selected_demand(bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| artifact.step(bytes, effect))?;
            if artifact.terminal_is_empty() {
                self.artifact = None;
                if !self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() }); }
            }
            return Ok(step);
        }
        if !self.original_storeys.terminal_is_empty() {
            let before = cx.retained_progress();`);
b=once(b,"self.writer.is_none() && self.access.terminal_is_empty() && self.original_storeys.terminal_is_empty() && self.snapshot_read.is_none()","self.writer.is_none() && self.artifact.is_none() && self.access.terminal_is_empty() && self.original_storeys.terminal_is_empty() && self.snapshot_read.is_none()");
b=once(b,`            let output = export_artifact_output(format, snapshot, artifact.map_err(|error| failed(format, error))?)?;
            self.complete = true;`,`            let mut output = export_artifact_output(format, snapshot, artifact.map_err(|error| failed(format, error))?)?;
            self.artifact = output.ifc_artifact.take().map(ControlledRetirement::retain);
            self.complete = true;`);
b=once(b,`        if let Some(output) = output.transpose()?.flatten() {
            self.complete = true;`,`        if let Some(mut output) = output.transpose()?.flatten() {
            self.artifact = output.ifc_artifact.take().map(ControlledRetirement::retain);
            self.complete = true;`);
const modified=new Map([[ifc,a],[editor,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));
