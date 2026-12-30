import {applyPatch,createTwoFilesPatch,parsePatch} from "diff";
import {readdir} from "node:fs/promises";
const root="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/", overlay=new Map<string,string>(), original=new Map<string,string>();
async function get(path:string){if(!original.has(path))original.set(path,await Bun.file(path).text());return overlay.get(path)??original.get(path)!}
async function set(path:string,text:string){await get(path);overlay.set(path,text)}
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)}
for(const patch of parsePatch(await Bun.file(new URL("./projection-shaded-refusal.patch",import.meta.url)).text())){const path=patch.newFileName!.slice(2),next=applyPatch(await get(path),patch,{fuzzFactor:0});if(next===false)throw Error("preimage");await set(path,next)}
const refusal=root+"🔋️model/🚫️refusal/🦀️.rs";
let v=await get(refusal);
v=one(v,"positive(self.area_m2) && positive(self.height_m) && positive(self.u_value_w_m2k) && fraction(self.shgc)","positive(self.area_m2) && positive(self.height_m) && positive(self.u_value_w_m2k) && fraction(self.shgc) && [self.overhang_depth_m, self.overhang_offset_m, self.fin_depth_m, self.fin_offset_m].into_iter().all(|value| value.is_finite() && value >= 0.0)");
v=one(v,"self.vertices_m.len() != 3 || !(self.overhang_depth_m > 0.0 || self.fin_depth_m > 0.0)","self.vertices_m.is_empty() || self.vertices_m.len() >= 4 || !(self.overhang_depth_m > 0.0 || self.fin_depth_m > 0.0)");
v=v.replace("Scalar projection geometry is unavailable for an explicit triangular aperture.","Scalar projection geometry requires at least four explicit aperture vertices.");
await set(refusal,v);
const aggregate=root+"🔋️model/🧬️model-aggregate-and-fixtures/🦀️.rs";v=await get(aggregate);v=one(v,"needs a positive area, height and U-value and an SHGC within 0..1","needs valid area, height, U-value, SHGC and finite nonnegative shade dimensions");await set(aggregate,v);
const precomputeRoot=root+"🧠️precompute/🦀️.rs";v=await get(precomputeRoot);
v=one(v,"use crate::model::{EntityId, FixedTable, Model, OutsideBoundary, SurfaceClass};","pub use crate::model::{ModelRefusal, ModelRule};\nuse crate::model::{EntityId, FixedTable, Model, OutsideBoundary, SurfaceClass};");await set(precomputeRoot,v);
const builder=root+"🧠️precompute/🏗️precompute-builder/🦀️.rs";v=await get(builder);
v=one(v,"    pub fn step(&mut self, model: &Model) {",`    pub fn step(&mut self, model: &Model) -> Result<(), model::ModelRefusal> {
        if self.stage == PrecomputeStage::Projections {
            if let Some(fenestration) = model.fenestrations.get(self.cursor) {
                if !fenestration.has_valid_properties() {
                    return Err(model::ModelRefusal { rule: model::ModelRule::FenestrationProperties, entity: fenestration.id.0 });
                }
                if let Some(window) = self.output.windows.get(&fenestration.id) {
                    if window.polygon.len() < 4 && (fenestration.overhang_depth_m > 0.0 || fenestration.fin_depth_m > 0.0) {
                        return Err(model::ModelRefusal { rule: model::ModelRule::UnsupportedFenestrationProjection, entity: fenestration.id.0 });
                    }
                }
            }
        }
        self.step_validated(model);
        Ok(())
    }

    fn step_validated(&mut self, model: &Model) {`);
await set(builder,v);
const record=root+"🧠️precompute/🧾️records-and-precomputed-model/🦀️.rs";v=await get(record);
v=one(v,"pub fn build(model: &Model, zone_timestep_minutes: u32, system_timestep_minutes: u32) -> Self {","pub fn build(model: &Model, zone_timestep_minutes: u32, system_timestep_minutes: u32) -> Result<Self, model::ModelRefusal> {");
v=one(v,"            builder.step(model);\n        }\n        builder.finish()","            builder.step(model)?;\n        }\n        Ok(builder.finish())");await set(record,v);
const run=root+"🧪️sim/🏃️run/🦀️.rs";v=await get(run);v=one(v,"                    builder.step(&self.model);\n                    if builder.backing_rejected() {",`                    if let Err(refusal) = builder.step(&self.model) {
                        self.validation.refuse(refusal.rule, refusal.entity);
                        return self.begin_fault();
                    }
                    if builder.backing_rejected() {`);await set(run,v);
let calls=0;async function scan(dir:string){for(const e of await readdir(dir,{withFileTypes:true})){const p=dir+"/"+e.name;if(e.isDirectory()){if(!["node_modules","target"].includes(e.name))await scan(p)}else if(e.name.endsWith(".rs")&&p.includes("🧪️tests")){const s=await get(p);let n=0;const next=s.replace(/PrecomputedModel::build\(([^()]*)\)/gu,(whole,args)=>{n++;return whole+".expect(\"valid precompute input\")"});if(n){calls+=n;await set(p,next)}}}}await scan("✏️s/🔌️plugins/🔋️energy");if(calls!==26)throw Error("unexpected direct helper call count "+calls);
for(const p of [root+"🧠️precompute/🧪️tests/🔬️unit/🦀️.rs",root+"🧠️precompute/♻️retirement/🧪️tests/🦀️.rs",root+"🧪️sim/🧪️tests/🔬️unit/🦀️.rs"]){let t=await get(p);const n=(t.match(/builder\.step\(&model\);/gu)??[]).length;if(!n)throw Error("builder test calls missing "+p);t=t.replaceAll("builder.step(&model);","builder.step(&model).expect(\"valid precompute input\");");await set(p,t)}
const unit=root+"🧠️precompute/🧪️tests/🔬️unit/🦀️.rs";v=await get(unit);
v+=`
#[test]
fn scalar_shaded_triangle_is_a_typed_direct_precompute_refusal() {
    let mut model = crate::model::test_model_single_zone();
    model.fenestrations.push(Fenestration {
        id: EntityId(31), name: "shaded-triangle".into(), surface_id: EntityId(30),
        u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 1.0, height_m: 1.0, sill_height_m: 1.0,
        frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0, overhang_depth_m: 0.5,
        overhang_offset_m: 0.0, fin_depth_m: 0.0, fin_offset_m: 0.0, glazing_construction_id: None,
        vertices_m: vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[1.0,0.0,2.0]],
    });
    for axis in 0..4 {
        for invalid in [-1.0, f64::NAN, f64::INFINITY] {
            let mut bad = model.clone();
            let fen = &mut bad.fenestrations[0];
            match axis { 0 => fen.overhang_depth_m = invalid, 1 => fen.overhang_offset_m = invalid, 2 => fen.fin_depth_m = invalid, _ => fen.fin_offset_m = invalid }
            assert!(!fen.has_valid_properties());
            assert!(matches!(PrecomputedModel::build(&bad, 60, 60), Err(error) if error.rule == model::ModelRule::FenestrationProperties));
        }
    }
    let expected = model::ModelRefusal { rule: model::ModelRule::UnsupportedFenestrationProjection, entity: 31 };
    let mut builder = PrecomputeBuilder::new(60, 60);
    for _ in 0..10_000 {
        if builder.stage() == PrecomputeStage::Projections { break; }
        builder.step(&model).unwrap();
    }
    assert_eq!(builder.stage(), PrecomputeStage::Projections);
    let before = builder.retained_wire_signature();
    assert_eq!(builder.step(&model), Err(expected));
    assert_eq!(builder.retained_wire_signature(), before);
    assert!(!builder.backing_rejected());
    assert!(matches!(PrecomputedModel::build(&model, 60, 60), Err(error) if error == expected));
}
`;
await set(unit,v);
const retirement=root+"🧠️precompute/♻️retirement/🧪️tests/🦀️.rs";v=await get(retirement);
v+=`
#[test]
fn refused_projection_builder_keeps_its_funded_retirement_owner() {
 let mut model=crate::model::test_model_single_zone();
 model.fenestrations.push(crate::model::Fenestration {
  id:crate::model::EntityId(31),name:"shaded-triangle".into(),surface_id:crate::model::EntityId(30),
  u_value_w_m2k:2.0,shgc:0.5,vlt:0.5,area_m2:1.0,height_m:1.0,sill_height_m:1.0,
  frame_conductance_w_k:0.0,divider_conductance_w_k:0.0,overhang_depth_m:0.5,overhang_offset_m:0.0,
  fin_depth_m:0.0,fin_offset_m:0.0,glazing_construction_id:None,
  vertices_m:vec![[1.0,0.0,1.0],[3.0,0.0,1.0],[1.0,0.0,2.0]],
 });
 let mut builder=PrecomputeBuilder::new(60,60);
 for _ in 0..10_000{if builder.stage()==PrecomputeStage::Projections{break}builder.step(&model).unwrap();}
 assert_eq!(builder.stage(),PrecomputeStage::Projections);
 assert_eq!(builder.step(&model).unwrap_err().rule,crate::model::ModelRule::UnsupportedFenestrationProjection);
 let mut original=Some(builder);let mut close=RetainedCloneClose::default();let mut wallet=AuthoringWallet::self_funded();
 for index in 0..100_000 {
  if original.is_none()&&close.is_empty(){break}
  let demand=close.next_owner_demands::<PrecomputeBuilder>(original.is_some(),&None,4096).unwrap();let full=grant(demand);
  let denied=RetainedCloneGrant{maximum_items:0,..full};let before=original.as_ref().map(|value|value.retained_wire_signature());
  let(result,alloc,freed)=observed(||turn(&mut close,&mut original,&mut wallet,denied));
  assert_eq!(result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!((alloc,freed),(0,0));
  assert_eq!(original.as_ref().map(|value|value.retained_wire_signature()),before);
  let(result,alloc,freed)=observed(||turn(&mut close,&mut original,&mut wallet,full));let progress=result.unwrap().progress();
  assert!(progress.fits(full));assert!(alloc<=progress.retained_capacity_bytes);assert!(freed<=progress.released_bytes);
  assert!(index<99_999);
 }
 assert!(original.is_none()&&close.is_empty());
}
`;await set(retirement,v);
let patch="";for(const [p,s] of overlay){const before=original.get(p)!;if(s===before)continue;patch+=createTwoFilesPatch("a/"+p,"b/"+p,before,s,"","",{context:3})}
await Bun.write(new URL("./projection-shaded-full.patch",import.meta.url),patch);const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");console.log(JSON.stringify({files:overlay.size,buildCalls:calls,changed:[...overlay].filter(([p,s])=>s!==original.get(p)).map(([p,s])=>({path:p,pre:hash(original.get(p)!),post:hash(s)}))},null,2));
