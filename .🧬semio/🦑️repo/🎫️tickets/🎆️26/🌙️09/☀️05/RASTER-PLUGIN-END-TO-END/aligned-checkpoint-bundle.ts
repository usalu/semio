import assert from "node:assert/strict";
import {homedir} from "node:os";
import {join} from "node:path";
const job="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs";
const producer="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🏭️producer/🦀️.rs";
const base="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const routes=base+"🧵️retained-commands/🦀️.rs";
const fixture=base+"🎮️commands/🎯️select-pixels/🧪️tests/execution.json";
const test=base+"🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs";
const expected=new Map([[job,"6fd4244e152402f680aac70fc0692fc3d174bd9c96112bc389a499a33bfb90a0"],[producer,"42844dc2eb82508815d135c88c5f6b55a6274ecf9cf782fd4f96da2f9ed28c3f"],[routes,"fc838d912d9efabe1b7e1023002cd8fcb9dbfa388ac0a0e836e786fe8c837649"],[fixture,"c080fe86e4b39953f368827c9cece77bf0e3127ce122dfc88109448dd0063e7c"],[test,"b6742f9bdf48452241044158130250540cc90eca1541b637f1009f7f6e491c9f"]]);
const hash=(v:Uint8Array|string)=>new Bun.CryptoHasher("sha256").update(v).digest("hex");
function replaceOnce(s:string,a:string,b:string){assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)}
export async function build(){
 const liveJob=Buffer.from(await Bun.file(job).arrayBuffer());
 let originalJob=liveJob;
 if(hash(liveJob)!==expected.get(job)){
  const recovery=await Bun.file(join(homedir(),"Library/Application Support/semio/replica-recovery/RASTER-PLUGIN-END-TO-END/raster-selection-prefix-release-source.json")).json();
  const record=recovery.files.find((row:{path:string})=>row.path===job);assert(record);assert.equal(record.oldSHA256,expected.get(job));originalJob=Buffer.from(record.bytes,"base64");
 }
 const originals=new Map<string,string>();
 for(const [path,digest] of expected){const bytes=path===job?originalJob:Buffer.from(await Bun.file(path).arrayBuffer());assert.equal(hash(bytes),digest,"source changed: "+path);originals.set(path,bytes.toString())}
 const changed=new Map(originals);
 let s=originals.get(job)!;
 s=replaceOnce(s,"    pub(super) work_progress: u64,","    pub(super) work_progress: u64,\n    pub(super) aligned_checkpoint_steps: Option<u32>,");
 s=replaceOnce(s,"            work_progress: 0,","            work_progress: 0,\n            aligned_checkpoint_steps: None,");
 s=replaceOnce(s,"self.work_progress = self.work_progress.saturating_add(1); self.checkpoint_due(); self.preview(preview);","self.work_progress = self.work_progress.saturating_add(1); if self.aligned_checkpoint_steps.is_none_or(|steps| self.work_progress == u64::MAX || self.work_progress % u64::from(steps) == 0) { self.checkpoint_due(); } self.preview(preview);");
 changed.set(job,s);
 s=originals.get(producer)!;
 s=replaceOnce(s,"payload_schema_id,contract:_,decoded_items:_","payload_schema_id,contract,decoded_items:_");
 s=replaceOnce(s,"  job.source_binding=Some(scope.identity().source_binding());","  job.aligned_checkpoint_steps=(contract.checkpoint_every_steps > 1 && contract.checkpoint_every_steps == contract.progress_every_steps).then_some(contract.checkpoint_every_steps);\n  job.source_binding=Some(scope.identity().source_binding());");
 changed.set(producer,s);
 s=originals.get(routes)!;
 s=replaceOnce(s,"RASTER_SELECT_PIXELS_OUTPUT_BYTES,7500,64,RASTER_SELECT_PIXELS_PROGRESS_EVERY_STEPS)","RASTER_SELECT_PIXELS_OUTPUT_BYTES,7500,RASTER_SELECT_PIXELS_PROGRESS_EVERY_STEPS,RASTER_SELECT_PIXELS_PROGRESS_EVERY_STEPS)");
 changed.set(routes,s);
 s=originals.get(fixture)!;s=replaceOnce(s,"\"progressEverySteps\":16","\"checkpointEverySteps\":16,\"progressEverySteps\":16");changed.set(fixture,s);
 s=originals.get(test)!;s=replaceOnce(s,"assert_eq!(selection.progress_every_steps,selection_execution[\"progressEverySteps\"].as_u64().unwrap()as u32);","assert_eq!(selection.checkpoint_every_steps,selection_execution[\"checkpointEverySteps\"].as_u64().unwrap()as u32);assert_eq!(selection.progress_every_steps,selection_execution[\"progressEverySteps\"].as_u64().unwrap()as u32);");changed.set(test,s);
 return {originals,changed,expected};
}
if(import.meta.main){const {changed}=await build();for(const [path,bytes] of changed)console.log(hash(bytes),path);console.log("In-memory candidate only; no source files written")}
