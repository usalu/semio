import assert from "node:assert/strict";
import {resolve} from "node:path";
const engine="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/";
const facade=engine+"📦️planar-volume/🦀️.rs", registry=engine+"🧠️native-registry/🦀️.rs";
const owner=engine+"🧠️native-registry/📦️measurement/🦀️.rs";
const prefix=globalThis.brepEngineOwnerPrefix;
const read=async p=>prefix?.get(p)??await Bun.file(p).text();
const [beforeFacade,beforeRegistry]=await Promise.all([facade,registry].map(read));
assert(!prefix?.has(owner)&&!await Bun.file(owner).exists());
assert(Buffer.byteLength(resolve(owner))<=256,owner);
function once(s,a,b){assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b);}
const inherited="use super::{Brep, Curve3, Entity, PersistentLabel, Pnt3};";
const lower=[
    "use super::{BrepRegistry, Entity};",
    "use semio_framework_3d_brep_curve::Curve3;",
    "use semio_framework_3d_brep_representation::topology::history::PersistentLabel;",
    "use semio_framework_3d_brep_vector::Pnt3;",
].join("\n");
let owned=once(beforeFacade,inherited,lower).replaceAll("impl Brep {","impl BrepRegistry {").replaceAll("self.native.","self.");
owned=owned.replace("//! 📦️ Engine ownership and retained grants for planar area and volume integration.","//! 📏️ Live registry custody for planar, solid and wire measurement.");
assert(!owned.includes("self.native.")&&!owned.includes("impl Brep {"));
const afterRegistry=beforeRegistry.trimEnd()+"\n\n#[path = \"📦️measurement/🦀️.rs\"]\nmod measurement;\npub use measurement::{PlanarMeasureJob, WireLengthJob};\n";
const wrappers=[
"//! 📏️ Shape measurement façade over the native registry’s owned, revision-bound jobs.",
"use super::Brep;",
"pub use semio_framework_3d_brep_native_registry::{PlanarMeasureJob, WireLengthJob};",
"use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetirementDemand, ValueError};",
"",
"impl Brep {",
"    /// 🎟️ Opens planar integration on a live solid or area face.",
"    pub fn plan_planar_measure(&self, handle:&str, measure_area:bool)->Result<PlanarMeasureJob,ValueError>{self.native.plan_planar_measure(handle,measure_area)}",
"    /// ⚖️ Opens signed planar center-of-mass traversal on the original shape.",
"    pub fn plan_planar_center_of_mass(&self, handle:&str)->Result<PlanarMeasureJob,ValueError>{self.native.plan_planar_center_of_mass(handle)}",
"    /// 📏️ Opens exact axis-range traversal over an original straight-sided solid.",
"    pub fn plan_planar_bounds(&self, handle:&str)->Result<PlanarMeasureJob,ValueError>{self.native.plan_planar_bounds(handle)}",
"    /// 🪙️ Quotes the bound source and the next original topology projection.",
"    pub fn planar_measure_demand(&self, handle:&str, job:&PlanarMeasureJob)->Result<RetirementDemand,ValueError>{self.native.planar_measure_demand(handle,job)}",
"    /// ⏱️ Integrates one original planar boundary step with the caller’s effect.",
"    pub fn step_planar_measure(&self, handle:&str, job:&mut PlanarMeasureJob, effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<f64>,Progress),ValueError>{self.native.step_planar_measure(handle,job,effect)}",
"    /// 🧮️ Opens the retained length cursor on an original curve, edge or wire.",
"    pub fn plan_wire_length(&self, handle:&str)->Result<Option<WireLengthJob>,ValueError>{self.native.plan_wire_length(handle)}",
"    /// 🥾️ Quotes one original wire row or bounded curved subdivision.",
"    pub fn wire_length_demand(&self, handle:&str, job:&WireLengthJob)->Result<RetirementDemand,ValueError>{self.native.wire_length_demand(handle,job)}",
"    /// 🧾️ Advances original retained length by one grant.",
"    pub fn step_wire_length(&self, handle:&str, job:&mut WireLengthJob,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<f64>,Progress),ValueError>{self.native.step_wire_length(handle,job,effect)}",
"}",
""].join("\n");
const methods=s=>[...s.matchAll(/^\s+pub fn (\w+)\(&self, ?handle/gmu)].map(item=>item[1]);
assert.deepEqual(methods(wrappers),methods(beforeFacade));
const rustfmt=process.env.SEMIO_DOVETAIL_RUSTFMT??Bun.which("rustfmt");
assert(rustfmt);
for(const value of [wrappers,afterRegistry,owned]){
    const result=Bun.spawnSync([rustfmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,result.stderr.toString());
}
export const plannedEdits=[[facade,beforeFacade,wrappers],[registry,beforeRegistry,afterRegistry],[owner,null,owned]];
console.log("Staged original measurement custody with an unchanged eight-method engine façade.");
