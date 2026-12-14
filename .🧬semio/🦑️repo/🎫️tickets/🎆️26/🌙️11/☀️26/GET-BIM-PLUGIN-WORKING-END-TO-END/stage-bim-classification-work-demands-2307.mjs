import assert from "node:assert/strict";
import { mkdirSync as mkdir, readFileSync as read, writeFileSync as write, mkdtempSync as temp, rmSync as rm } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"bim-build-2305");
const hash=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const inv=read(join(stage,"inventory.json"));assert.equal(hash(inv),"5117976231a5b861636b84196e737f009181535014dba2fd2eb8d50278e3fe20");
const [path,live,pre]=JSON.parse(inv).find(([p])=>p.endsWith("📤️export-model/🦀️.rs"));
const old=read(join(stage,"objects",pre),"utf8");assert.equal(hash(old),pre);
const decl="    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<BimModelApp>>, maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> {";
assert.equal(old.split(decl).length,2);
const clause=`
        if let Some(demand) = self.issued_contained_classification_retirement_demand(maximum_copy_bytes)? {
            return Ok(demand);
        }`;
const source=old.replace(decl,decl+clause);
const lo=source.indexOf("    pub fn issued_contained_classification_retirement_demand("),hi=source.indexOf("\n    }",lo)+6;
assert.ok(lo>=0&&hi>lo);const exact=source.slice(lo,hi);
const workLo=source.indexOf(decl),workHi=source.indexOf("        if let Some(quantities)",workLo);
assert.ok(workLo>=0&&workHi>workLo);
const work=source.slice(workLo,workHi);
const harness=`
use std::marker::PhantomData;
#[derive(Debug,PartialEq,Eq)] struct RetirementDemand(usize, u8);
#[derive(Debug)] struct ValueError;
struct BimModelApp;
struct EditorApp<T>(PhantomData<T>);
struct ArtifactCommandInputs<'a,T>(PhantomData<(&'a (),T)>);
struct Holder(bool);
impl Holder{
 fn terminal_is_empty(&self)->bool{!self.0}
 fn selected_demand(&self,bytes:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand(bytes,7))}
}
struct Work {ifc4_classification_loop_funded:bool,ifc4_classification_loop_phase:u8,ifc4_classification_wall_type_holder:Holder,property:bool}
impl Work {
 fn issued_ifc4_classification_schedule_retirement_demand(&self,b:usize)->Result<Option<RetirementDemand>,ValueError>{Ok(Some(RetirementDemand(b,4)))}
 fn issued_ifc4_classification_schedule_close_demand(&self,b:usize)->Result<Option<RetirementDemand>,ValueError>{Ok(Some(RetirementDemand(b,5)))}
 fn issued_ifc4_classification_missing_close_demand(&self,b:usize)->Result<Option<RetirementDemand>,ValueError>{Ok(Some(RetirementDemand(b,8)))}
 fn issued_ifc4_classification_census_close_demand(&self,b:usize)->Result<Option<RetirementDemand>,ValueError>{Ok(Some(RetirementDemand(b,6)))}
 fn issued_ifc4_property_retirement_demand(&self,b:usize)->Result<Option<RetirementDemand>,ValueError>{Ok(self.property.then_some(RetirementDemand(b,2)))}
${exact}
${work}
        Ok(RetirementDemand(maximum_copy_bytes,0))
    }
}
fn main(){
 let input=ArtifactCommandInputs(PhantomData);
 for (funded,phase,holder,property,which) in [(true,4,false,true,4),(true,5,false,true,5),(true,6,true,true,7),(true,6,false,true,6),(true,8,false,true,8),(true,9,false,true,2),(false,8,false,true,2),(false,0,false,false,0)]{
  let work=Work{ifc4_classification_loop_funded:funded,ifc4_classification_loop_phase:phase,ifc4_classification_wall_type_holder:Holder(holder),property};
  assert_eq!(work.work_demands(&input,377).unwrap(),RetirementDemand(377,which));
 }
 println!("eight cases passed: funded classification demands precede property, inactive classification preserves routing");
}
`;
const dir=temp(join(g,"demand-check-")),file=join(dir,"f.rs"),bin=join(dir,process.platform==="win32"?"f.exe":"f");
try{write(file,harness);const run=Bun.spawnSync(["rustc","--edition=2024",file,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(run.exitCode,0);const check=Bun.spawnSync([bin],{stdout:"inherit",stderr:"inherit"});assert.equal(check.exitCode,0);}
finally{rm(dir,{force:true,recursive:true});}
const post=hash(source),out=join(g,"bim-classification-work-demands-2307-delta");
const rustfmt=Bun.spawnSync(["rustup","which","rustfmt"]).stdout.toString().trim();
const parsed=Bun.spawnSync([rustfmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"inherit"});assert.equal(parsed.exitCode,0);
mkdir(join(out,"objects"),{recursive:true});write(join(out,"objects",post),source);
const delta=JSON.stringify([[path,live,pre,post]]);write(join(out,"updates.json"),delta);console.log(JSON.stringify({manifest:hash(delta),post,pre}));
