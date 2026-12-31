import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),parent=readPatchStageV1(root,resolve(import.meta.dir,"🗑️generated/concave-thermal"),readLandPolicyV1());parent.verify();
const base="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/";
const builder=base+"🧠️precompute/🏗️precompute-builder/🦀️.rs",records=base+"🧠️precompute/🧾️records-and-precomputed-model/🦀️.rs",pretests=base+"🧠️precompute/🧪️tests/🔬️unit/🦀️.rs",retire=base+"🧠️precompute/♻️retirement/🧪️tests/🦀️.rs",run=base+"🧪️sim/🏃️run/🦀️.rs",simtests=base+"🧪️sim/🧪️tests/🔬️unit/🦀️.rs",simroot=base+"🧪️sim/🦀️.rs";
const paths=[...new Set([...parent.changeset.bytes.keys(),records,retire])], originals=paths.map(p=>readFileSync(p,"utf8")),updated=paths.map((p,i)=>{const bytes=parent.changeset.bytes.get(p);return bytes?new TextDecoder().decode(bytes):originals[i]});
const idx=(p:string)=>{const n=paths.indexOf(p);if(n<0)throw Error("path missing "+p);return n};
const once=(text:string,before:string,after:string)=>{if(text.split(before).length!==2)throw Error("preimage drift "+before.slice(0,120));return text.replace(before,after)};
let b=updated[idx(builder)];
b=once(b,"pub struct PrecomputeBuilder {","pub(crate) struct PrecomputeWork {");
b=once(b,"impl PrecomputeBuilder {","impl PrecomputeWork {");
b=once(b,"    pub fn set_stage_for_gate(&mut self, stage: PrecomputeStage) {\n        self.stage = stage;\n    }\n\n","");
const wrapper=[
"/// 🏗️ A resumable precompute owner bound to one original immutable model.",
"#[derive(Debug, Serialize, semio_framework_value::RetireOwned)]",
"pub struct PrecomputeBuilder { model: Model, work: PrecomputeWork, cancelled: bool }",
"",
"impl PrecomputeBuilder {",
"    /// 🌱️ Takes custody of one model for the entire precompute operation.",
"    pub fn new(model: Model, zone_timestep_minutes: u32, system_timestep_minutes: u32) -> Self {",
"        Self { model, work: PrecomputeWork::new(zone_timestep_minutes, system_timestep_minutes), cancelled: false }",
"    }",
"    /// 📖️ Observes the same source retained by this owner.",
"    pub fn model(&self) -> &Model { &self.model }",
"    /// 🧭️ Current precompute stage.",
"    pub fn stage(&self) -> PrecomputeStage { self.work.stage() }",
"    /// 🔢️ Signature of the retained continuation.",
"    pub fn retained_wire_signature(&self) -> [u64; 8] { let mut signature = self.work.retained_wire_signature(); signature[0] |= (self.cancelled as u64) << 63; signature }",
"    /// ✅️ Whether the normal work reached its terminal stage.",
"    pub fn is_complete(&self) -> bool { self.work.is_complete() }",
"    /// 🚫️ Whether source work has been cancelled.",
"    pub fn is_cancelled(&self) -> bool { self.cancelled }",
"    /// 🛑️ Cancels future work while retaining the original for controlled retirement.",
"    pub fn cancel(&mut self) { self.cancelled = true; }",
"    /// ⚠️ Whether precompute backing was refused.",
"    pub fn backing_rejected(&self) -> bool { self.work.backing_rejected() }",
"    /// ➡️ Advances only the bound original source by one work unit.",
"    pub fn step(&mut self) { if !self.cancelled { self.work.step(&self.model); } }",
"    /// 📦️ Returns source and output only after successful completion; otherwise returns the intact owner.",
"    pub fn finish(self) -> Result<(Model, PrecomputedModel), Self> {",
"        if self.cancelled || !self.work.is_complete() || self.work.backing_rejected() { return Err(self); }",
"        Ok((self.model, self.work.finish()))",
"    }",
"}",""].join("\n");
b=once(b,"// #endregion 🔖️PrecomputeBuilder",wrapper+"\n// #endregion 🔖️PrecomputeBuilder");updated[idx(builder)]=b;
updated[idx(records)]=once(updated[idx(records)],"let mut builder = PrecomputeBuilder::new(zone_timestep_minutes, system_timestep_minutes);","let mut builder = PrecomputeWork::new(zone_timestep_minutes, system_timestep_minutes);");
updated[idx(pretests)]=updated[idx(pretests)].replaceAll("PrecomputeBuilder::new(60, 60)","PrecomputeBuilder::new(model, 60, 60)").replaceAll("builder.step(&model)","builder.step()").replaceAll("let pre = builder.finish();","let (_, pre) = builder.finish().unwrap();");
updated[idx(retire)]=updated[idx(retire)].replaceAll("PrecomputeBuilder::new(10,10)","PrecomputeBuilder::new(model,10,10)").replaceAll("builder.step(&model)","builder.step()");
let s=updated[idx(simtests)];
s=s.replaceAll("PrecomputeBuilder::new(10,10)","PrecomputeBuilder::new(model.clone(),10,10)").replaceAll("builder.step(&model)","builder.step()").replaceAll("install_precomputed_model(&mut job, builder.finish())","install_precomputed_model(&mut job, builder.finish().unwrap().1)");
s=once(s,"    let mut precompute_gated = false;","    let mut precompute_gated = false;\n    let mut precompute_seen = Vec::new();");
const gateStart=s.indexOf("        if !precompute_gated && precompute(&job).is_some() {"),gateEnd=s.indexOf("        if !timestep_builder_gated",gateStart);
if(gateStart<0||gateEnd<0)throw Error("sim test gate preimage drift");
s=s.slice(0,gateStart)+["        if let Some(stage) = precompute(&job).as_ref().map(PrecomputeBuilder::stage) {","            if !precompute_seen.contains(&stage) { assert_gates(&mut job, operation); precompute_seen.push(stage); }","            precompute_gated = P7C1_PRECOMPUTE_STAGES.iter().all(|stage| precompute_seen.contains(stage));","        }",""].join("\n")+s.slice(gateEnd);updated[idx(simtests)]=s;
let r=updated[idx(run)];
const old=["                if builder.is_complete() {","                    self.pre = self.precompute.take().map(PrecomputeBuilder::finish);","                    self.state = Some(SimulationModel::default());","                    self.initialize_cursor = 0;","                    self.set_stage(context, EnergyJobStage::InitializeZones);","                } else {","                    builder.step(&self.model);"].join("\n");
const next=["                if builder.is_complete() {","                    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Model>(), ..Default::default() };","                    if !receipt.fits(context.retained_grant()) { return EnergyRun::Yield; }","                    if context.consume_retained(receipt).is_err() { return self.begin_fault(); }","                    let (model, pre) = match self.precompute.take().expect(\"precompute owner\").finish() { Ok(result) => result, Err(owner) => { self.precompute = Some(owner); return self.begin_fault(); } };","                    self.model = model;","                    self.pre = Some(pre);","                    self.state = Some(SimulationModel::default());","                    self.initialize_cursor = 0;","                    self.set_stage(context, EnergyJobStage::InitializeZones);","                } else {","                    builder.step();"].join("\n");
r=once(r,old,next);
r=once(r,"        self.precompute = Some(PrecomputeBuilder::new(self.config.zone_timestep_minutes, self.config.system_timestep_minutes));",[
"        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Model>(), ..Default::default() };",
"        if !receipt.fits(context.retained_grant()) { return EnergyRun::Yield; }",
"        if context.consume_retained(receipt).is_err() { return self.begin_fault(); }",
"        let model = std::mem::take(&mut self.model);",
"        self.precompute = Some(PrecomputeBuilder::new(model, self.config.zone_timestep_minutes, self.config.system_timestep_minutes));"].join("\n"));updated[idx(run)]=r;
updated[idx(simroot)]=once(updated[idx(simroot)],"pub fn test_original_model(job: &super::EnergyJob) -> &super::Model { &job.model }","pub fn test_original_model(job: &super::EnergyJob) -> &super::Model { job.precompute.as_ref().map(super::PrecomputeBuilder::model).unwrap_or(&job.model) }");
updated[idx(retire)]=once(updated[idx(retire)],"  let mut original=Some(builder);",[
"   let pointer=builder.model().surfaces.as_ptr(); let mut builder=if builder.is_complete() { builder } else { builder.finish().expect_err(\"incomplete source remains owned\") }; assert_eq!(builder.model().surfaces.as_ptr(),pointer); builder.cancel(); let signature=builder.retained_wire_signature(); builder.step(); assert!(builder.is_cancelled()); assert_eq!(builder.retained_wire_signature(),signature); assert_eq!(builder.model().surfaces.as_ptr(),pointer);",
"   let builder=builder.finish().expect_err(\"cancelled source remains owned\"); assert_eq!(builder.model().surfaces.as_ptr(),pointer);",
"   let mut original=Some(builder);"].join("\n"));

updated[idx(pretests)]+=[
"",
"#[test]",
"fn owned_builder_returns_the_original_model_after_completion() {",
"    let model = crate::model::test_model_single_zone();",
"    let pointer = model.surfaces.as_ptr();",
"    let mut builder = PrecomputeBuilder::new(model, 60, 60);",
"    while !builder.is_complete() { builder.step(); }",
"    let (model, pre) = builder.finish().unwrap();",
"    assert_eq!(model.surfaces.as_ptr(), pointer);",
"    assert!(pre.surfaces.contains_key(&EntityId(30)));",
"}",""].join("\n");


updated[idx(simtests)]+=[
"",
"#[test]",
"fn original_model_survives_precompute_transfer_and_return() {",
"    let model = test_model_single_zone();",
"    let pointer = model.surfaces.as_ptr();",
"    let mut job = NativeEnergyJob::from_preborn(Engine::job(model, SimulationConfig::default()).unwrap());",
"    let mut seen_precompute = false;",
"    for _ in 0..1_000_000 {",
"        if job.stage() == EnergyJobStage::Precompute { seen_precompute = true; assert_eq!(test_original_model(&job).surfaces.as_ptr(), pointer); }",
"        if seen_precompute && job.stage() == EnergyJobStage::InitializeZones { break; }",
"        let result = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);",
"        assert!(!matches!(result, Seen::Fault));",
"    }",
"    assert!(seen_precompute);",
"    assert_eq!(job.stage(), EnergyJobStage::InitializeZones);",
"    assert_eq!(test_original_model(&job).surfaces.as_ptr(), pointer);",
"    close_owned_job(&mut job);",
"}",""].join("\n");

const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),rows:any[]=[],diffs:string[]=[];
for(let i=0;i<paths.length;i++){const p=paths[i],old=originals[i],next=updated[i];rows.push({path:p,pre:sha(old),post:sha(next)});diffs.push(createTwoFilesPatch("a/"+p,"b/"+p,old,next,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"))}
const stage=resolve(import.meta.dir,"🗑️generated/precompute-custody"),patch=diffs.join("");mkdirSync(stage,{recursive:true});writeFileSync(resolve(stage,"changes.patch"),patch);writeFileSync(resolve(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"concave",patch:"changes.patch",patchSha256:sha(patch),files:rows,inputs:[]},null,2)+"\n");
readPatchStageV1(root,stage,readLandPolicyV1()).verify();console.log(JSON.stringify({stage,patchSha256:sha(patch),files:rows.length,ready:false}));
