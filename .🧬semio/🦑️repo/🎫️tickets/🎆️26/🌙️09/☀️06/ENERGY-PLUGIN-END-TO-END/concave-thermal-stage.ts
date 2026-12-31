import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const base="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/";
const paths=[base+"🧪️sim/🧱️state/🦀️.rs",base+"🧪️sim/🔍️pipeline/🦀️.rs",base+"🧠️precompute/🏗️precompute-builder/🦀️.rs",base+"🧠️precompute/🧪️tests/🔬️unit/🦀️.rs",base+"🧪️sim/🧪️tests/🔬️unit/🦀️.rs",base+"🧪️sim/🦀️.rs",base+"🧪️sim/♻️restore/🦀️.rs",base+"🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs",base+"🧪️sim/🏃️run/🦀️.rs"];
const originals=paths.map(p=>readFileSync(p,"utf8")),updated=[...originals];
const once=(text:string,before:string,after:string)=>{if(text.split(before).length!==2)throw Error("preimage drift: "+before.slice(0,100));return text.replace(before,after)};
const draft=readFileSync(resolve(import.meta.dir,"planar-validator-stage.ts"),"utf8"), tick=String.fromCharCode(96), prefix="const implementation=String.raw"+tick;
let code=draft.slice(draft.indexOf(prefix)+prefix.length,draft.indexOf(tick+";\nconst extra="));
if(!code.includes("struct PlanarRingValidation"))throw Error("missing original validator draft");
const extraDerives=", Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned";
code=code.replaceAll("#[derive(Clone, Copy, Debug, PartialEq)]","#[derive(Clone, Copy, Debug, PartialEq"+extraDerives+")]").replaceAll("#[derive(Clone, Copy, Debug, PartialEq, Eq)]","#[derive(Clone, Copy, Debug, PartialEq, Eq"+extraDerives+")]");
code=code.replace("pub enum RingValidation","pub(super) enum RingValidation").replace("pub enum RingInvalid","pub(super) enum RingInvalid").replace("enum RingPhase","pub(super) enum RingPhase");
code=code.replace("pub struct PlanarRingValidation<'a> {","#[derive(Clone, Debug"+extraDerives+")]\npub(super) struct PlanarRingValidation {").replace("    vertices: &'a [[f64; 3]], tolerance_m: f64,","    tolerance_m: f64,");
code=code.replace("impl<'a> PlanarRingValidation<'a> {","impl PlanarRingValidation {").replace("pub fn new(vertices: &'a [[f64; 3]]","pub(super) fn new(vertices: &[[f64; 3]]").replace("Self { vertices, tolerance_m,","Self { tolerance_m,");
code=code.replace("pub fn cancel(","pub(super) fn cancel(").replace("fn project(&self, index: usize)","fn project(&self, vertices: &[[f64; 3]], index: usize)").replace("pub fn step(&mut self)","pub(super) fn step(&mut self, vertices: &[[f64; 3]])");
code=code.replaceAll("self.vertices","vertices").replaceAll("self.project(i)","self.project(vertices, i)").replaceAll("self.project((i+1)%n)","self.project(vertices, (i+1)%n)").replaceAll("self.project(j)","self.project(vertices, j)").replaceAll("self.project((j+1)%n)","self.project(vertices, (j+1)%n)");
updated[0]=once(updated[0],"#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]\npub(super) struct ValidationWork",code+"\n#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]\npub(super) struct ValidationWork");
updated[0]=once(updated[0],"    pub(super) fatal_code: u8,","    pub(super) ring: Option<PlanarRingValidation>,\n    pub(super) fatal_code: u8,");
updated[0]=once(updated[0],"            fatal_code: 0,","            ring: None,\n            fatal_code: 0,");
const start=updated[1].indexOf("            ValidationStage::CheckSurfaces => {"),end=updated[1].indexOf("            ValidationStage::CheckFenestrations => {",start);
if(start<0||end<0)throw Error("surface validation preimage drift");
const branch=[
"            ValidationStage::CheckSurfaces => {",
"                if let Some(surface) = self.model.surfaces.get(work.cursor) {",
"                    if !work.zone_ids.contains_key(&surface.zone_id) || !work.construction_ids.contains_key(&surface.construction_id) {",
"                        work.refuse(model::ModelRule::SurfaceInvalid, surface.id.0);",
"                    } else {",
"                        let validation = work.ring.get_or_insert_with(|| PlanarRingValidation::new(&surface.vertices_m, 1e-6));",
"                        match validation.step(&surface.vertices_m) {",
"                            RingValidation::Pending { .. } => return false,",
"                            RingValidation::Valid { .. } => {",
"                                if let model::OutsideBoundary::Interzone(other) = surface.outside_boundary_condition {",
"                                    if !work.surface_ids.contains_key(&other) { work.refuse(model::ModelRule::InterzoneMissing, surface.id.0); }",
"                                }",
"                                work.ring = None;",
"                                work.cursor += 1;",
"                            }",
"                            _ => work.refuse(model::ModelRule::SurfaceInvalid, surface.id.0),",
"                        }",
"                    }",
"                } else {",
"                    advance_validation(work, ValidationStage::CheckFenestrations);",
"                }",
"            }",""].join("\n");
updated[1]=updated[1].slice(0,start)+branch+updated[1].slice(end);
const area=[
"/// 📏️ Area of a previously admitted planar simple ring in original coordinates.",
"fn admitted_planar_area(vertices: &[[f64; 3]]) -> f64 {",
"    if vertices.len() < 3 { return 0.0; }",
"    let origin = vertices[0];",
"    let mut sum = [0.0_f64; 3];",
"    for i in 1..vertices.len()-1 {",
"        let a = [vertices[i][0]-origin[0], vertices[i][1]-origin[1], vertices[i][2]-origin[2]];",
"        let b = [vertices[i+1][0]-origin[0], vertices[i+1][1]-origin[1], vertices[i+1][2]-origin[2]];",
"        sum[0] += a[1]*b[2]-a[2]*b[1];",
"        sum[1] += a[2]*b[0]-a[0]*b[2];",
"        sum[2] += a[0]*b[1]-a[1]*b[0];",
"    }",
"    0.5*sum[0].hypot(sum[1]).hypot(sum[2])",
"}",""].join("\n");
updated[2]=once(updated[2],"// #region 🔖️PrecomputeBuilder",area+"\n// #region 🔖️PrecomputeBuilder");
updated[2]=once(updated[2],"let gross = surface_area_m2(&polygon);","let gross = admitted_planar_area(&surface.vertices_m);");
updated[3]+=["","#[test]","fn concave_gross_area_is_independent_of_cyclic_index_and_winding() {","    let ring = [[0.0,0.0,0.0],[4.0,0.0,0.0],[4.0,4.0,0.0],[2.0,1.0,0.0],[0.0,4.0,0.0]];","    for offset in 0..ring.len() {","        let shifted: Vec<_> = (0..ring.len()).map(|i| ring[(i+offset)%ring.len()]).collect();","        for vertices in [shifted.clone(), shifted.into_iter().rev().collect()] {","            let mut model = crate::model::test_model_single_zone();","            model.surfaces[0].vertices_m = vertices;","            let pre = PrecomputedModel::build(&model, 60, 60);","            assert!((pre.surfaces.get(&EntityId(30)).unwrap().gross_area_m2-10.0).abs()<1e-12);","        }","    }","}",""].join("\n");

updated[4]+=["","#[test]","fn surface_ring_admission_runs_before_precompute() {","    for (vertices, valid) in [","        (vec![[0.0,0.0,0.0],[4.0,0.0,0.0],[4.0,4.0,0.0],[2.0,1.0,0.0],[0.0,4.0,0.0]], true),","        (vec![[0.0,0.0,0.0],[4.0,4.0,0.0],[0.0,3.0,0.0],[3.0,0.0,0.0]], false),","        (vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,1.0],[0.0,1.0,0.0]], false),","    ] {","        let mut model = test_model_single_zone();","        model.surfaces[0].vertices_m = vertices;","        let id = model.surfaces[0].id.0;","        let mut job = NativeEnergyJob::from_preborn(Engine::job(model, SimulationConfig::default()).unwrap());","        for _ in 0..1_000_000 {","            if job.refusal().is_some() || job.stage() != EnergyJobStage::Validate { break; }","            let _ = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);","        }","        if valid { assert!(job.refusal().is_none()); assert_ne!(job.stage(), EnergyJobStage::Validate); }","        else { let refusal = job.refusal().unwrap(); assert_eq!((refusal.rule, refusal.entity), (crate::model::ModelRule::SurfaceInvalid, id)); assert_eq!(job.stage(), EnergyJobStage::Validate); }","        close_owned_job(&mut job);","    }","}",""].join("\n");


const authorityStart=updated[0].indexOf("pub struct EnergyJobAuthority {"),authorityEnd=updated[0].indexOf("\n}\n",authorityStart); if(authorityStart<0||authorityEnd<0)throw Error("authority preimage drift"); let authority=updated[0].slice(authorityStart,authorityEnd); for(const field of ["input_identity: EnergyInputIdentity","operation: Operation","model: Model","stage: EnergyJobStage","precompute: Option<PrecomputeBuilder>"]) authority=once(authority,"    pub "+field+",","    pub(super) "+field+","); updated[0]=updated[0].slice(0,authorityStart)+authority+updated[0].slice(authorityEnd);
updated[0]=once(updated[0],"impl Deref for EnergyJob {",[
"impl EnergyJobAuthority {",
"    /// 🪪️ Original operation identity of this job.",
"    pub fn operation(&self) -> Operation { self.operation }",
"    /// 🧬️ Immutable original input identity.",
"    pub fn input_identity(&self) -> &EnergyInputIdentity { &self.input_identity }",
"}",
"",
"impl Deref for EnergyJob {",""].join("\n"));
updated[5]=once(updated[5],"    pub fn configuration(job: &super::EnergyJob) -> &super::SimulationConfig { &job.config }",[
"    pub fn configuration(job: &super::EnergyJob) -> &super::SimulationConfig { &job.config }",
"    pub fn test_original_model(job: &super::EnergyJob) -> &super::Model { &job.model }",
"    pub fn set_job_stage(job: &mut super::EnergyJob, stage: super::EnergyJobStage) { job.stage = stage; }",
"    pub fn input_identity_mut(job: &mut super::EnergyJob) -> &mut super::EnergyInputIdentity { &mut job.input_identity }",
"    pub fn precompute(job: &super::EnergyJob) -> &Option<super::PrecomputeBuilder> { &job.precompute }",
"    pub fn precompute_mut(job: &mut super::EnergyJob) -> &mut Option<super::PrecomputeBuilder> { &mut job.precompute }",""].join("\n"));
updated[4]=updated[4].replaceAll("job.operation.operation","job.operation().operation").replaceAll("job.operation.generation","job.operation().generation").replaceAll("let operation=job.operation;","let operation=job.operation();").replaceAll("let operation = job.operation;","let operation = job.operation();");
updated[4]=updated[4].replaceAll("&job.model as*const Model","test_original_model(&job) as*const Model").replaceAll("job.model.zones","test_original_model(&job).zones");
updated[4]=updated[4].replaceAll("job.stage = EnergyJobStage::Complete;","set_job_stage(&mut job, EnergyJobStage::Complete);").replaceAll("job.stage=EnergyJobStage::ResolveWeather;","set_job_stage(&mut job, EnergyJobStage::ResolveWeather);").replaceAll("job.stage = stage;","set_job_stage(&mut job, stage);").replaceAll("job.stage!=EnergyJobStage::ResolveWeather","job.stage()!=EnergyJobStage::ResolveWeather").replaceAll("assert_eq!(job.stage,EnergyJobStage::Precompute)","assert_eq!(job.stage(),EnergyJobStage::Precompute)");
updated[4]=updated[4].replaceAll("job.precompute=Some(builder)","*precompute_mut(&mut job)=Some(builder)").replaceAll("job.precompute.as_mut()","precompute_mut(&mut job).as_mut()").replaceAll("job.precompute.as_ref()","precompute(&job).as_ref()").replaceAll("job.precompute.is_some()","precompute(&job).is_some()");
updated[4]=updated[4].replaceAll("job.input_identity.close_step(","input_identity_mut(&mut job).close_step(").replaceAll("job.input_identity.","job.input_identity().");
updated[6]=updated[6].replaceAll("rebuild.input_identity.","rebuild.input_identity().").replaceAll("job.input_identity.","job.input_identity().").replaceAll("rebuild.stage == expected.0","rebuild.stage() == expected.0");
updated[7]=updated[7].replaceAll("job.operation.generation","job.operation().generation").replaceAll("job.operation.operation","job.operation().operation");

updated[8]=once(updated[8],"    pub fn run(&mut self, context: &mut StepContext<'_>) -> EnergyRun {","    pub fn run(&mut self, context: &mut StepContext<'_>) -> EnergyRun {\n        if self.closing { return Self::fault(); }");

updated[0]+=[
"",
"#[cfg(test)]",
"mod planar_ring_tests {",
"    use super::*;",
"    #[test]",
"    fn every_prefix_cancels_and_cannot_resume() {",
"        let vertices = [[0.0,0.0,0.0],[4.0,0.0,0.0],[4.0,4.0,0.0],[2.0,1.0,0.0],[0.0,4.0,0.0]];",
"        let mut finished = PlanarRingValidation::new(&vertices, 1e-6);",
"        let mut turns = 0;",
"        loop { turns += 1; match finished.step(&vertices) { RingValidation::Pending { .. } => {}, RingValidation::Valid { area_m2, .. } => { assert!((area_m2-10.0).abs()<1e-12); break; }, result => panic!(\"unexpected {result:?}\") } }",
"        for prefix in 0..turns {",
"            let mut work = PlanarRingValidation::new(&vertices, 1e-6);",
"            for _ in 0..prefix { assert!(matches!(work.step(&vertices), RingValidation::Pending { .. })); }",
"            let cancelled = work.cancel();",
"            assert!(matches!(cancelled, RingValidation::Cancelled { .. }));",
"            assert_eq!(work.step(&vertices), cancelled);",
"        }",
"    }",
"}",""].join("\n");


for(let i of [4,6,7]) for(const [line,text] of updated[i].split("\n").entries()) if(/\b(?:job|rebuild)\.(?:model|operation|stage|input_identity|precompute)\b(?!\s*\()/.test(text)) console.log(JSON.stringify({path:paths[i],line:line+1,text:text.slice(0,200)}));

const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),rows:any[]=[],diffs:string[]=[];
for(let i=0;i<paths.length;i++){const p=paths[i],old=originals[i],next=updated[i];rows.push({path:p,pre:sha(old),post:sha(next)});diffs.push(createTwoFilesPatch("a/"+p,"b/"+p,old,next,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"))}
const stage=resolve(import.meta.dir,"🗑️generated/concave-thermal"),patch=diffs.join("");mkdirSync(stage,{recursive:true});writeFileSync(resolve(stage,"changes.patch"),patch);writeFileSync(resolve(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"concave",patch:"changes.patch",patchSha256:sha(patch),files:rows,inputs:[]},null,2)+"\n");
readPatchStageV1(process.cwd(),stage,readLandPolicyV1()).verify();console.log(JSON.stringify({stage,patchSha256:sha(patch),files:rows.length,ready:false}));
