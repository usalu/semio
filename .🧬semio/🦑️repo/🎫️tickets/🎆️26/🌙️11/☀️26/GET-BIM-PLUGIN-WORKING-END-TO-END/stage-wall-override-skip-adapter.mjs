import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-wall-override-skip-adapter-delta",h=x=>createHash("sha256").update(x).digest("hex"),updates=[];
let defs=[
["house-ifc2x3-swept-solid-1228-delta","55078a2ab37c7ee6602aa6e1cff9686659a7b00deece90a911d25304d038dda6"],
["house-paid-authored-wall-thermal-override-delta","02b95ed6bd63fbe1357ff6075208ebd35cd45b5198bdb4ad871db72501e0410b"]
];
for(let [prior,old] of defs){
 let rows=JSON.parse(await readFile(join(g,prior,"updates.json"),"utf8"));let row=rows.find(x=>x[3]===old);if(!row)throw Error("path");let [path,live]=row;let s=await readFile(join(g,prior,"objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");
 if(prior.startsWith("house-ifc2x3")){
  let a="pub use first_wall_derived_authoring::{IfcWallDerivedAuthoring,IfcWallDerivedSource,IfcWallDerivedPredecessor};";
  if(s.split(a).length!==2)throw Error("export");s=s.replace(a,"pub use first_wall_derived_authoring::{IfcWallDerivedAuthoring,IfcWallDerivedSource,IfcWallDerivedPredecessor,IfcWallDerivedSkip,IfcWallOverrideSource};");
 }else{
 s+=`
/// 🏷️ Checks the default New phase and the authenticated override for the no-row skip.
impl semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::IfcWallOverrideSource<ModelSnapshot> for OriginalAuthoredWallThermalOverride {
    fn wall_override_step(&self,read:&IfcSnapshotRead,ordinal:usize,cx:&mut StepContext<'_>)->Result<Option<()>,InferenceWorkFailure>{
        let Some(())=self.view_step(read,ordinal,cx)? else{return Ok(None);};
        let model=read.try_get().ok_or_else(||ValueError::invariant("wall override source retired"))?;
        let (_,wall)=model.walls.get_index(ordinal).ok_or_else(||ValueError::invariant("wall override source missing"))?;
        if !cx.charge_work_unit(){return Ok(None);}
        if !matches!(wall.phase,semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Phase::New){
            return Err(ValueError::invariant("wall override skip requires New phase").into());
        }
        Ok(Some(()))
    }
}
impl StagedExport{
    /// ⏭️ Retains the source-proved New wall override without writing an authoring row.
    pub fn wall_override_skip_issued(&mut self,read:&IfcSnapshotRead,ordinal:usize,
        previous:&IfcWallDerivedAuthoring,occurrence:&IfcContainmentOccurrence,source:&OriginalAuthoredWallThermalOverride,
        output:&mut Option<semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::IfcWallDerivedSkip>,
        cx:&mut StepContext<'_>)->Result<Option<u64>,InferenceWorkFailure>{
        self.original_component_writer(read)?.wall_override_skip_step(read,ordinal,previous,occurrence,source,output,cx)
    }
}
`;
 }
 let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);updates.push([path,live,old,next]);
}
let u=JSON.stringify(updates);await writeFile(join(g,stage,"updates.json"),u);console.log(JSON.stringify({stage,manifest:h(u),updates}));
