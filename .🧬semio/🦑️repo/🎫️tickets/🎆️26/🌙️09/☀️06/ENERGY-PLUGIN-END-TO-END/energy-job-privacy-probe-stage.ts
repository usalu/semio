import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),path="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧱️state/🦀️.rs",before=readFileSync(resolve(root,path),"utf8");
const start=before.indexOf("pub struct EnergyJobAuthority {"),end=before.indexOf("\npub const ENERGY_ABANDONMENT_SLOTS",start);if(start<0||end<0)throw Error("authority owner drift");let block=before.slice(start,end);
for(const field of ["input_identity: EnergyInputIdentity","operation: Operation","model: Model","stage: EnergyJobStage","precompute: Option<PrecomputeBuilder>"]){const from=`    pub ${field},`,to=`    pub(super) ${field},`;if(block.split(from).length!==2)throw Error(`authority field drift: ${field}`);block=block.replace(from,to)}
let after=before.slice(0,start)+block+before.slice(end);
const marker="pub struct EnergyJob {";if(after.split(marker).length!==2)throw Error("job owner drift");
after=after.replace(marker,String.raw`/// 🔒️ The job owns its input, operation and original retirement slot.
///
/// ~~~no_run
/// use semio_s_plugin_energy_engine_sim::EnergyJob;
/// fn observe(job: &EnergyJob) { let _ = job.cursor(); }
/// ~~~
///
/// ~~~compile_fail
/// use semio_s_plugin_energy_engine_sim::EnergyJob;
/// fn replace_vertices(job: &mut EnergyJob) { job.model.surfaces.clear(); }
/// ~~~
///
/// ~~~compile_fail
/// use semio_s_plugin_energy_engine_sim::{EnergyJob, Operation};
/// fn replace_operation(job: &mut EnergyJob, op: Operation) { job.operation = op; }
/// ~~~
///
/// ~~~compile_fail
/// use semio_s_plugin_energy_engine_sim::EnergyJob;
/// fn exchange_originals(a: &mut EnergyJob, b: &mut EnergyJob) { std::mem::swap(&mut **a, &mut **b); }
/// ~~~
pub struct EnergyJob {`);
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),diff=createTwoFilesPatch(`a/${path}`,`b/${path}`,before,after,"","").replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"),stage=resolve(import.meta.dir,"🗑️generated/energy-job-privacy-probe");
mkdirSync(stage,{recursive:true});writeFileSync(resolve(stage,"changes.patch"),diff);writeFileSync(resolve(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"privacy-probe",patch:"changes.patch",patchSha256:sha(diff),files:[{path,pre:sha(before),post:sha(after)}],inputs:[]},null,2)+"\n");
const admitted=readPatchStageV1(root,stage,readLandPolicyV1());admitted.verify();console.log(JSON.stringify({stage,patchSha256:sha(diff),ready:false,expectedRed:"exchange_originals"}));
