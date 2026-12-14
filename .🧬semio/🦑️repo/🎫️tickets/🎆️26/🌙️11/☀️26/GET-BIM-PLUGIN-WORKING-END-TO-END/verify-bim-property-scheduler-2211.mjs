import assert from "node:assert/strict";
import {readFileSync as r,writeFileSync as w,mkdtempSync as temp,rmSync as rm} from "node:fs";
import {join} from "node:path";
const t=import.meta.dir,g=join(t,"🗑️generated"),stage=join(g,"bim-editor-property-retirement-scheduler-2211-delta");
const sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const manifest=r(join(stage,"updates.json"));assert.equal(sha(manifest),"c6752f5d802ddb44c12dc1193f546691bab7e56df81c3f4fa36b96d07d9b88f3");
const [[path,live,,post]]=JSON.parse(manifest), bytes=r(join(stage,"objects",post));assert.equal(sha(bytes),post);assert.equal(sha(r(path)),live);
const src=bytes.toString("utf8");
const step=src.split("pub fn advance_issued_ifc4_property_chain_step(")[1].split("        if self.ifc4_property_chain.is_none()")[0];
const guard=step.slice(step.indexOf("        if self.issued_ifc4_property_retirement_demand("));
assert.ok(guard.includes("return Ok(OriginalIfcPropertyChainStep::Pending);"));
const demand=src.split("fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<BimModelApp>>, maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> {")[1].split("        if let Some(quantities)")[0];
assert.ok(demand.includes("return Ok(demand);"));
const vectors=JSON.parse(r(join(t,"bim-property-scheduler-2211.vectors.json")));
const cases=vectors.cases.map(row=>`(${JSON.stringify(row.name)},${row.typeProbe},${row.previous},${row.grant},${row.expectedDemand},${JSON.stringify(row.expectedStep)},${row.remainingType},${row.remainingPrevious})`).join(",\n");
const rs=`
#[derive(Debug,PartialEq,Eq)]
enum OriginalIfcPropertyChainStep { Pending, Published }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct RetirementDemand { copy_bytes: usize }
#[derive(Clone,Copy)]
struct Grant { maximum_copy_bytes: usize }
struct Turn { grant: Grant }
impl Turn { fn retained_grant(&self) -> Grant { self.grant } }
struct Model { type_probe: usize, predecessor: usize }
impl Model {
    fn issued_ifc4_property_retirement_demand(&self, _: usize) -> Result<Option<RetirementDemand>, ()> {
        Ok(if self.type_probe > 0 { Some(RetirementDemand { copy_bytes: 32 }) }
            else if self.predecessor > 0 { Some(RetirementDemand { copy_bytes: 16 }) }
            else { None })
    }
    fn retire_issued_ifc4_property_step(&mut self, cx: &mut Turn) -> Result<bool, ()> {
        let Some(demand) = self.issued_ifc4_property_retirement_demand(cx.grant.maximum_copy_bytes)? else {return Err(());};
        if cx.grant.maximum_copy_bytes < demand.copy_bytes { return Ok(false); }
        if self.type_probe > 0 { self.type_probe -= 1; } else { self.predecessor -= 1; }
        Ok(true)
    }
    fn drive(&mut self, cx: &mut Turn) -> Result<OriginalIfcPropertyChainStep, ()> {
${guard}
        Ok(OriginalIfcPropertyChainStep::Published)
    }
    fn quote(&self, maximum_copy_bytes: usize) -> Result<RetirementDemand, ()> {
${demand}
        Ok(RetirementDemand { copy_bytes: 0 })
    }
}
fn main() {
    for (name, probe, predecessor, grant, expected_demand, expected_step, expected_probe, expected_predecessor) in [${cases}] {
        let mut model = Model { type_probe: probe, predecessor };
        let mut cx = Turn { grant: Grant { maximum_copy_bytes: grant }};
        let quote = model.quote(grant).unwrap().copy_bytes;
        let result = model.drive(&mut cx).unwrap();
        assert_eq!(quote,expected_demand,"{name}");
        assert_eq!(format!("{result:?}"),expected_step,"{name}");
        assert_eq!((model.type_probe,model.predecessor),(expected_probe,expected_predecessor),"{name}");
        println!("{name}");
    }
}
`;
const dir=temp(join(g,"ps-")),file=join(dir,"test.rs"),binary=join(dir,process.platform==="win32"?"test.exe":"test");
try{w(file,rs);const run=Bun.spawnSync(["rustc","--edition=2024",file,"-o",binary],{stdout:"inherit",stderr:"inherit"});if(run.exitCode!==0)throw Error("rustc "+run.exitCode);const check=Bun.spawnSync([binary],{stdout:"pipe",stderr:"inherit"});assert.equal(check.exitCode,0);assert.deepEqual(check.stdout.toString().trimEnd().split("\n"),vectors.cases.map(x=>x.name));console.log(check.stdout.toString().trimEnd());}finally{rm(dir,{recursive:true,force:true});}
