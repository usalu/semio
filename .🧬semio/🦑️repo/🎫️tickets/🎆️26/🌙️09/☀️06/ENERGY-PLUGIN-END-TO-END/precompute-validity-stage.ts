import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),parent=readPatchStageV1(root,resolve(import.meta.dir,"🗑️generated/precompute-custody"),readLandPolicyV1());parent.verify();
const base="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/";
const builder=base+"🧠️precompute/🏗️precompute-builder/🦀️.rs",records=base+"🧠️precompute/🧾️records-and-precomputed-model/🦀️.rs",retire=base+"🧠️precompute/♻️retirement/🧪️tests/🦀️.rs",schema=base+"🧠️precompute/♻️retirement/🧬️schema/🔣️.json",fixture=base+"🧠️precompute/♻️retirement/🧪️tests/🧫️fixtures/🔣️.json",state=base+"🧪️sim/🧱️state/🦀️.rs",simroot=base+"🧪️sim/🦀️.rs",run=base+"🧪️sim/🏃️run/🦀️.rs";
const callerPaths=[base+"🧪️sim/📡️wire/🧪️tests/🔬️unit/🦀️.rs",base+"🧠️precompute/🧪️tests/🔬️unit/🦀️.rs",base+"🌰️kernel/🧪️tests/🔬️unit/🦀️.rs",base+"🏛️bestest/🧪️tests/🔬️unit/🦀️.rs",base+"⚡️electrical/🧪️tests/🔆️pv-plane/🦀️.rs"];
const paths=[...new Set([...parent.changeset.bytes.keys(),schema,fixture,...callerPaths])], originals=paths.map(p=>readFileSync(p,"utf8")),updated=paths.map((p,i)=>{const bytes=parent.changeset.bytes.get(p);return bytes?new TextDecoder().decode(bytes):originals[i]});
const idx=(p:string)=>{const n=paths.indexOf(p);if(n<0)throw Error("path missing "+p);return n};
const once=(text:string,before:string,after:string)=>{if(text.split(before).length!==2)throw Error("preimage drift "+before.slice(0,120));return text.replace(before,after)};
let st=updated[idx(state)],first=st.indexOf("/// 🚦️ One terminal or resumable result"),last=st.indexOf("#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]\npub(super) struct ValidationWork",first);
if(first<0||last<0)throw Error("validator draft missing");
const cursor=st.slice(first,last).replaceAll("pub(super)","pub").replace("Borrows one immutable ring; every step visits at most one vertex or one edge pair.", "A bounded cursor; every step must receive the same immutable ring.");
updated[idx(state)]=st.slice(0,first)+st.slice(last);
updated[idx(simroot)]=once(updated[idx(simroot)],"use crate::precompute::{PrecomputeBuilder, PrecomputedModel};","use crate::precompute::{PlanarRingValidation, RingValidation, PrecomputeBuilder, PrecomputedModel};");
let b=updated[idx(builder)];
b=once(b,"// #region 🔖️PrecomputeBuilder",cursor+"\n// #region 🔖️PrecomputeBuilder");
b=once(b,"    projection_cursor: u8,\n}","    projection_cursor: u8,\n    ring: Option<PlanarRingValidation>,\n    geometry_refusal: Option<EntityId>,\n}");
b=once(b,"            projection_cursor: 0,\n        }","            projection_cursor: 0,\n            ring: None,\n            geometry_refusal: None,\n        }");
b=once(b,"    pub fn stage(&self) -> PrecomputeStage {\n        self.stage\n    }","    pub fn stage(&self) -> PrecomputeStage {\n        self.stage\n    }\n\n    pub fn geometry_refusal(&self) -> Option<EntityId> { self.geometry_refusal }");
const prior=["                if self.cursor < model.surfaces.len() {","                    self.step_surface(model);","                } else {","                    self.advance(PrecomputeStage::Thermostats);","                }"].join("\n");
const after=["                if let Some(surface) = model.surfaces.get(self.cursor) {","                    let validation = self.ring.get_or_insert_with(|| PlanarRingValidation::new(&surface.vertices_m, 1e-6));","                    match validation.step(&surface.vertices_m) {","                        RingValidation::Pending { .. } => {},","                        RingValidation::Valid { .. } => { self.ring = None; self.step_surface(model); },","                        _ => { self.geometry_refusal = Some(surface.id); self.stage = PrecomputeStage::Complete; },","                    }","                } else {","                    self.advance(PrecomputeStage::Thermostats);","                }"].join("\n");
b=once(b,prior,after);
b=once(b,"    /// 🛑️ Cancels future work while retaining the original for controlled retirement.","    /// 🚫️ The source surface refused by bounded geometry admission.\n    pub fn geometry_refusal(&self) -> Option<EntityId> { self.work.geometry_refusal() }\n    /// 🛑️ Cancels future work while retaining the original for controlled retirement.");
b=once(b,"if self.cancelled || !self.work.is_complete() || self.work.backing_rejected()","if self.cancelled || !self.work.is_complete() || self.work.backing_rejected() || self.work.geometry_refusal().is_some()");
const failure=[
"/// 🚫️ A refused synchronous build retains its partial work for controlled retirement.",
"#[derive(Debug, semio_framework_value::RetireOwned)]",
"pub struct PrecomputeRefusal { work: PrecomputeWork }",
"impl PrecomputeRefusal {",
"    /// 📐️ Source surface that failed planar admission, when present.",
"    pub fn geometry_refusal(&self) -> Option<EntityId> { self.work.geometry_refusal() }",
"    /// ⚠️ Whether precompute backing was refused.",
"    pub fn backing_rejected(&self) -> bool { self.work.backing_rejected() }",
"}",
"impl PrecomputeWork {",
"    pub(crate) fn outcome(self) -> Result<PrecomputedModel, PrecomputeRefusal> {",
"        if self.geometry_refusal().is_some() || self.backing_rejected() { return Err(PrecomputeRefusal { work: self }); }",
"        Ok(self.finish())",
"    }",
"}",""].join("\n");
b=once(b,"// #endregion 🔖️PrecomputeBuilder",failure+"\n// #endregion 🔖️PrecomputeBuilder");updated[idx(builder)]=b;
let rec=updated[idx(records)];
rec=once(rec,"pub fn build(model: &Model, zone_timestep_minutes: u32, system_timestep_minutes: u32) -> Self {","pub fn build(model: &Model, zone_timestep_minutes: u32, system_timestep_minutes: u32) -> Result<Self, PrecomputeRefusal> {");
rec=once(rec,"        builder.finish()\n    }","        builder.outcome()\n    }");updated[idx(records)]=rec;
let calls=0;
for(const p of callerPaths){const i=idx(p);updated[i]=updated[i].replace(/PrecomputedModel::build\(([^()]*)\)/gu,(_m,args)=>{calls++;return "PrecomputedModel::build("+args+").expect(\"valid precompute fixture\")"});}
if(calls<26)throw Error("synchronous caller census changed: "+calls);
let r=updated[idx(run)];
r=once(r,"                    builder.step();\n                    if builder.backing_rejected() {","                    builder.step();\n                    if let Some(entity) = builder.geometry_refusal() { self.validation.refuse(model::ModelRule::SurfaceInvalid, entity.0); return self.begin_fault(); }\n                    if builder.backing_rejected() {");updated[idx(run)]=r;
const doc=JSON.parse(updated[idx(schema)]);doc.required.push("planarCases");doc.properties.planarCases={type:"array",minItems:1,items:{type:"object",additionalProperties:false,required:["id","vertices","policy","area"],properties:{id:{type:"string"},vertices:{type:"array",minItems:3,items:{type:"array",minItems:3,maxItems:3,items:{type:"number"}}},policy:{enum:["accept","reject-topology","reject-nonplanar"]},area:{type:["number","null"]}}}};updated[idx(schema)]=JSON.stringify(doc,null,2)+"\n";
const data=JSON.parse(updated[idx(fixture)]),neutral=JSON.parse(readFileSync(resolve(import.meta.dir,"concave-integration.fixture.json"),"utf8"));data.planarCases=neutral.cases;updated[idx(fixture)]=JSON.stringify(data,null,2)+"\n";
updated[idx(retire)]+=[
"",
"#[test]",
"fn neutral_planar_refusals_retain_and_retire_the_original_builder() {",
"    let corpus: serde_json::Value = serde_json::from_str(include_str!(\"🧫️fixtures/🔣️.json\")).unwrap();",
"    for case in corpus[\"planarCases\"].as_array().unwrap() {",
"        let mut model = crate::model::test_model_single_zone();",
"        model.surfaces[0].vertices_m = serde_json::from_value(case[\"vertices\"].clone()).unwrap();",
"        let id = model.surfaces[0].id;",
"        let pointer = model.surfaces.as_ptr();",
"        let mut builder = PrecomputeBuilder::new(model, 60, 60);",
"        let mut steps = 0;",
"        while !builder.is_complete() { builder.step(); steps += 1; assert!(steps < 100_000); }",
"        if case[\"policy\"] == \"accept\" {",
"            let (model, pre) = builder.finish().unwrap();",
"            assert_eq!(model.surfaces.as_ptr(), pointer);",
"            let expected = case[\"area\"].as_f64().unwrap();",
"            assert!((pre.surfaces.get(&id).unwrap().gross_area_m2-expected).abs()<1e-10);",
"        } else {",
"            assert_eq!(builder.geometry_refusal(), Some(id));",
"            let builder = builder.finish().expect_err(\"invalid original remains owned\");",
"            assert_eq!(builder.model().surfaces.as_ptr(), pointer);",
"            let mut original = Some(builder);",
"            let mut close = RetainedCloneClose::default();",
"            let mut wallet = AuthoringWallet::self_funded();",
"            let mut turns = 0;",
"            while original.is_some() || !close.is_empty() {",
"                let demand = close.next_owner_demands::<PrecomputeBuilder>(original.is_some(), &None, 4096).unwrap();",
"                let mut denied = grant(demand); denied.maximum_items = 0;",
"                let before = original.as_ref().map(|owner| owner.retained_wire_signature());",
"                assert_eq!(turn(&mut close, &mut original, &mut wallet, denied).unwrap().progress(), RetainedCloneProgress::default());",
"                assert_eq!(before, original.as_ref().map(|owner| owner.retained_wire_signature()));",
"                let (outcome, alloc, freed) = observed(|| turn(&mut close, &mut original, &mut wallet, grant(demand)));",
"                let progress = outcome.unwrap().progress(); assert!(progress.fits(grant(demand)));",
"                assert!(alloc <= progress.retained_capacity_bytes && freed <= progress.released_bytes);",
"                turns += 1; assert!(turns < 100_000);",
"            }",
"        }",
"    }",
"}",""].join("\n");
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),rows:any[]=[],diffs:string[]=[];
for(let i=0;i<paths.length;i++){const p=paths[i],old=originals[i],next=updated[i];rows.push({path:p,pre:sha(old),post:sha(next)});diffs.push(createTwoFilesPatch("a/"+p,"b/"+p,old,next,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"))}
const stage=resolve(import.meta.dir,"🗑️generated/precompute-validity"),patch=diffs.join("");mkdirSync(stage,{recursive:true});writeFileSync(resolve(stage,"changes.patch"),patch);writeFileSync(resolve(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"concave",patch:"changes.patch",patchSha256:sha(patch),files:rows,inputs:[]},null,2)+"\n");
readPatchStageV1(root,stage,readLandPolicyV1()).verify();console.log(JSON.stringify({stage,patchSha256:sha(patch),files:rows.length,calls,ready:false}));
