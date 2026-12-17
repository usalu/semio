import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { dirname } from "node:path";
const k="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/", native=k+"🧠️native-registry/", files=[];
async function edit(f, change){
  const before=await readFile(f,"utf8");
  files.push([f,before,change(before)]);
}
function replace(s,a,z){assert.equal(s.split(a).length,2,a);return s.replace(a,z);}
const job=k+"⏱️operation-jobs/🦀️.rs", original=await readFile(job,"utf8");
const once="// #region 🔖️OneShot", header=original.indexOf("use super::*;"), boundary=original.indexOf(once);
assert(header>=0&&boundary>header);
const scope=k+"🔀️boolean-transform-and-copy/🦀️.rs", source=await readFile(scope,"utf8");
const scopeStart=source.indexOf("    /// 🔒️ Resolves unique selected edges"), scopeEnd=source.indexOf("\n}\n// #endregion",scopeStart);
assert(scopeStart>=0&&scopeEnd>scopeStart);
const scoped=source.slice(scopeStart,scopeEnd).replace("pub(super) fn","fn");
const labels=k+"🏷️validation-gate-and-labels/🦀️.rs", gate=await readFile(labels,"utf8");
const allStart=gate.indexOf("pub(super) fn all_edges"), allEnd=gate.indexOf("// #endregion",allStart);
assert(allStart>=0&&allEnd>allStart);
const all=gate.slice(allStart,allEnd).replace("pub(super) fn","fn");
let port=original.slice(0,boundary).replaceAll("[`Brep::","[`BrepRegistry::").replaceAll("impl Brep {","impl BrepRegistry {")
  .replaceAll("self.native.","self.").replace("pub(super) fn boundary_face_sync","pub fn boundary_face_sync");
const portImport=`use super::{BrepError, BrepRegistry, EdgeId, Entity, FaceId, GeometryHandle, SolidId, entity_roots, pnt, require_direction, require_finite_scalar, require_finite_vector, require_positive_size, vec3};
use semio_framework_3d_brep_kernel_contract::{BrepOperation, map_err};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_representation::topology::{Body, Wire};
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_vector::matrix::Affine3;
use std::collections::HashMap;`;
port=replace(port,"use super::*;",portImport);
port=replace(port,"make_curve_wire, planar_wire_support, ConvexHullJob","make_curve_wire, make_planar_face_from_wire, planar_wire_support, ConvexHullJob");
port=replace(port,"impl BrepRegistry {\n    /// 🔒️ Copies exactly",all+"\nimpl BrepRegistry {\n"+scoped.replaceAll("self.native.","self.")+"\n\n    /// 🔒️ Copies exactly");
const singleStart=port.indexOf("    /// ♾️ [`BrepRegistry::run_operation_sync`]");
const singleEnd=port.indexOf("\n}\n\n// #endregion",singleStart);
assert(singleStart>=0&&singleEnd>singleStart);
port=port.slice(0,singleStart)+port.slice(singleEnd+1);
const newJob=native+"⏱️operation-jobs/🦀️.rs";
assert(!(await Bun.file(newJob).exists()),newJob);
files.push([newJob,null,port]);
const facade=`//! ⏱️ Session entry points for private, cancellable B-Rep operation jobs.

use super::*;
pub use semio_framework_3d_brep_native_registry::{BrepOperationAdmission, BrepOperationJob, BrepOperationProgress, BrepOperationStep};

impl Brep {
    /// ⏱️ Admits a private operation against the current session inputs.
    pub fn operation_job_sync(&self, operation: BrepOperation) -> Result<BrepOperationAdmission, BrepError> {
        self.native.operation_job_sync(operation)
    }

    /// 🛠️ Gives a retained operation a bounded turn and publishes its terminal result.
    pub fn step_operation_job_sync(&mut self, job: &mut BrepOperationJob, budget: usize) -> Result<BrepOperationStep, BrepError> {
        self.native.step_operation_job_sync(job, budget)
    }

    /// ♾️ Runs a private operation to completion and returns its live result handles.
    pub fn run_operation_sync(&mut self, operation: BrepOperation) -> Result<Vec<GeometryHandle>, BrepError> {
        self.native.run_operation_sync(operation)
    }

    pub(super) fn boundary_face_sync(&mut self, handle: &GeometryHandle, xy_only: bool) -> Result<GeometryHandle, BrepError> {
        self.native.boundary_face_sync(handle, xy_only)
    }

    fn run_single(&mut self, operation: BrepOperation) -> Result<GeometryHandle, BrepError> {
        self.run_operation_sync(operation)?.into_iter().next().ok_or_else(|| BrepError::Operation("operation produced no result".into()))
    }
}

`;
await edit(job,s=>{assert.equal(s,original);return facade+original.slice(boundary);});
await edit(scope,s=>{assert.equal(s,source);return s.slice(0,scopeStart)+s.slice(scopeEnd+1);});
await edit(labels,s=>{assert.equal(s,gate);return s.slice(0,allStart)+s.slice(allEnd);});
await edit(k+"🦀️.rs",s=>replace(s,"use validation_gate_and_labels::all_edges;\n",""));
await edit(native+"🦀️.rs",s=>s+`\n#[path = "⏱️operation-jobs/🦀️.rs"]
mod operation_jobs;
pub use operation_jobs::{BrepOperationAdmission, BrepOperationJob, BrepOperationProgress, BrepOperationStep};
`);
const deps=["semio-framework-3d-brep-offset","semio-framework-3d-brep-sweep"];
await edit(k+"📦️packages/🦀️rust/Cargo.toml",s=>deps.reduce((text,dep)=>replace(text,dep+".workspace = true\n",""),s));
await edit(native+"📦️packages/🦀️rust/Cargo.toml",s=>replace(replace(s,"semio-framework-3d-brep-mesh-io.workspace = true\n","semio-framework-3d-brep-mesh-io.workspace = true\n"+deps[0]+".workspace = true\n"),"semio-framework-3d-brep-surface.workspace = true\n","semio-framework-3d-brep-surface.workspace = true\n"+deps[1]+".workspace = true\n"));
const find=Bun.spawn(["git","-c","core.quotepath=false","grep","-l","name = \"semio-framework-3d-brep-native-registry\"","--","**/Cargo.lock","Cargo.lock"],{stdout:"pipe"});
const locks=(await new Response(find.stdout).text()).trim().split("\n");
assert.equal(await find.exited,0);
for(const lock of locks)await edit(lock,s=>{
  const blocks=s.split("[[package]]");
  const engine=blocks.findIndex(b=>b.includes('name = "semio-framework-3d-brep-engine"'));
  const registry=blocks.findIndex(b=>b.includes('name = "semio-framework-3d-brep-native-registry"'));
  assert(engine>0&&registry>0,lock);
  const dependency=dep=>' "'+dep+'",\n';
  for(const [dep,preceding] of [[deps[0],"semio-framework-3d-brep-mesh-io"],[deps[1],"semio-framework-3d-brep-surface"]]){
    blocks[engine]=replace(blocks[engine],dependency(dep),"");
    blocks[registry]=replace(blocks[registry],dependency(preceding),dependency(preceding)+dependency(dep));
  }
  return blocks.join("[[package]]");
});
if(Bun.argv.includes("--apply")){
  for(const [file,before] of files)assert.equal(await Bun.file(file).exists()?await readFile(file,"utf8"):null,before,file);
  for(const [file,before,after] of files){
    assert.equal(await Bun.file(file).exists()?await readFile(file,"utf8"):null,before,file);
    if(before===null)await mkdir(dirname(file),{recursive:true});
    await writeFile(file,after);
  }
}
console.log((Bun.argv.includes("--apply")?"Moved":"Verified prospective move of")+" registry-owned operation jobs with unchanged engine entry points and "+locks.length+" lockfiles");
