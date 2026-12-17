import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {createTwoFilesPatch} from "diff";
import {build as aligned} from "./aligned-checkpoint-bundle.ts";
const full="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs";
const job="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs";
const expected=new Map([[full,"535fcb77b645779819d1cadb2b172d5ded83789bcca1ce9ddba28263adf8be5c"],[job,"6fd4244e152402f680aac70fc0692fc3d174bd9c96112bc389a499a33bfb90a0"]]);
const hash=(text:string)=>new Bun.CryptoHasher("sha256").update(text).digest("hex");
const once=(text:string,anchor:string,replacement:string)=>{assert.equal(text.split(anchor).length,2,"anchor: "+anchor);return text.replace(anchor,replacement)};
export async function buildProbe(useAligned=false){
 const base=new Map<string,string>();for(const [path,digest] of expected){const text=await readFile(path,"utf8");assert.equal(hash(text),digest,"live source changed: "+path);base.set(path,text);}
 const candidate=useAligned?(await aligned()).changed.get(job)!:base.get(job)!;
 let outer=base.get(full)!;
 outer=once(outer,"thread_local! { static LAST_PUBLICATION_WAIT:",(await readFile(join(import.meta.dir,"wand-poll-aggregate.rs"),"utf8"))+"\nthread_local! { static LAST_PUBLICATION_WAIT:");
 outer=once(outer,"    pub fn drive_worker_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {",
 `    pub fn drive_worker_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {
        let enabled=semio_framework_job::runtime_diagnostics_enabled()&&self.verb=="selectPixels";
        let key=(self.meta.instance_id,self.operation.operation.0,self.operation.generation.0);
        let result=self.drive_worker_step_diagnostic_inner(cx);
        if enabled { wand_poll_aggregate::drive(key,matches!(&result,Ok(PluginLifecycleStep::AwaitingInput{..})),result.is_err()||self.stage!=MountedTypedCommandFullOperationStage::Worker); }
        result
    }
    fn drive_worker_step_diagnostic_inner(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::OriginalTurnFailure> {`);
 outer=once(outer,"        match pumped {",
 `        if semio_framework_job::runtime_diagnostics_enabled()&&self.verb=="selectPixels" {
            use semio_framework_job_worker::WorkerJobPoll;
            let index=match &pumped { Ok(WorkerJobPoll::Submitted)=>0,Ok(WorkerJobPoll::Rejected)=>1,Ok(WorkerJobPoll::Outcome)=>2,Ok(WorkerJobPoll::Terminal)=>3,Ok(_)=>4,Err(_)=>5 };
            wand_poll_aggregate::poll((self.meta.instance_id,self.operation.operation.0,self.operation.generation.0),index);
        }
        match pumped {`);
 let inner=once(candidate,"use super::*;","use super::*;\n"+await readFile(join(import.meta.dir,"wand-app-work-aggregate.rs"),"utf8"));
 inner=once(inner,"                let step = work.step(&input, cx)?;",
 `                let diagnostic=semio_framework_job::runtime_diagnostics_enabled()&&work.tool_id()=="selectPixels";
                let result = work.step(&input, cx);
                if diagnostic {
                    let index=match &result { Ok(ArtifactCommandWorkStep::Pending{..})=>0,Ok(ArtifactCommandWorkStep::Replay{..})=>1,Ok(ArtifactCommandWorkStep::Progress{..})=>2,Ok(ArtifactCommandWorkStep::CompleteDownload{..}|ArtifactCommandWorkStep::Complete(_)|ArtifactCommandWorkStep::CompleteWithEphemeral{..})=>3,Err(_)=>4 };
                    wand_app_work_aggregate::record((operation.app_instance_id,operation.operation_id,operation.generation),index);
                }
                let step = result?;`);
 inner=once(inner,"    fn begin_close(&mut self) {\n        self.closing = true;",
 `    fn begin_close(&mut self) {
        if semio_framework_job::runtime_diagnostics_enabled()&&self.work.as_ref().is_some_and(|work|work.tool_id()=="selectPixels") { if let Some(operation)=self.operation.as_ref() { wand_app_work_aggregate::finish((operation.app_instance_id,operation.operation_id,operation.generation)); } }
        self.closing = true;`);
 return {base,changed:new Map([[full,outer],[job,inner]]),expected};
}
if(import.meta.main){const {base,changed}=await buildProbe(process.argv.includes("--aligned"));for(const [path,text] of changed){console.log(hash(text),path);if(process.argv.includes("--patch"))console.log(createTwoFilesPatch("a/"+path,"b/"+path,base.get(path)!,text));}console.log("in-memory diagnostics only; no source writes");}
