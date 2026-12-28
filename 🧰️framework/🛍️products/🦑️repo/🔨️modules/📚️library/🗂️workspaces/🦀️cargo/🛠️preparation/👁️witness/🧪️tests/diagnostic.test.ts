import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtemp,mkdir,writeFile,rm,symlink} from "node:fs/promises";
import {join,relative} from "node:path";
import {tmpdir} from "node:os";
import {cargoPhysicalObservationsHoldV1,cargoPhysicalStampV1} from "../🟦️.ts";
import {assertCargoPreparationCutObservationsV1} from "../../🧾️custody/📸️cut/🟦️.ts";
import {assertPreparedCargoObservationsV1,CargoPreparationManifestChangedV1} from "../../🔁️replan/🟦️.ts";
import negative from "./negative-presence.json" with {type:"json"};
import rows from "./diagnostic.json" with {type:"json"};

test("replay reports first actionable mismatch without changing exemptions",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();await mkdir(base,{recursive:true});const root=await mkdtemp(join(base,"discovery-")),db=new Database(":memory:");
 try{for(const row of rows){const dir=join(root,row.kind);await mkdir(dir);let observation:any;if(row.kind==="text"){await writeFile(join(dir,"Cargo.toml"),"new");observation={operation:"text",path:join(dir,"Cargo.toml"),stamp:cargoPhysicalStampV1("text","old")};}else{await mkdir(join(dir,"new"));if(row.kind==="manifest")await writeFile(join(dir,"new/Cargo.toml"),"[package]");observation={operation:"list",path:dir,stamp:cargoPhysicalStampV1("list",[]),entries:[]};}let detail:any;const holds=cargoPhysicalObservationsHoldV1(dir,[observation],value=>{detail=value;});const oracle=db.query("select ?1 in ('text','manifest') as failure").get(row.kind) as {failure:number};expect(!holds).toBe(Boolean(oracle.failure));expect(!holds).toBe(row.failure);if(row.failure){expect(detail.operation).toBe(row.operation);expect(relative(dir,detail.path).split("\\").join("/")).toBe(row.relative);expect(detail.expected).toBe(observation.stamp);let error:unknown;try{assertCargoPreparationCutObservationsV1(dir,dir,[observation]);}catch(value){error=value;}expect(String(error)).toContain(`"operation":"${row.operation}"`);expect(String(error)).toContain(`"path":"${row.relative}"`);let currentError:unknown;try{assertPreparedCargoObservationsV1(dir,[observation]);}catch(value){currentError=value;}expect(currentError).toBeInstanceOf(CargoPreparationManifestChangedV1);expect(String(currentError)).toContain(`"operation":"${row.operation}"`);expect(String(currentError)).toContain(`"path":"${row.relative}"`);}else expect(detail).toBeUndefined();}}finally{db.close();await rm(root,{recursive:true,force:true});}
});

test("negative presence accepts only safely absent ancestors",async()=>{
 const root=await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"missing-parent-")),db=new Database(":memory:");
 try{
  for(const item of negative){
   const dir=join(root,item.kind);await mkdir(dir);const parent=join(dir,"missing"),path=join(parent,"nested","Cargo.toml"),row={operation:"presence" as const,path,stamp:"false"};
   if(item.kind==="materialized"){await mkdir(join(parent,"nested"),{recursive:true});await writeFile(path,"[package]");}
   if(item.kind==="symlink"){await mkdir(join(dir,"outside"));await symlink(join(dir,"outside"),parent,"dir");}
   if(item.kind==="file-parent")await writeFile(parent,"not a directory");
   const oracle=db.query("select ?1='missing' holds").get(item.kind) as {holds:number};
   expect(cargoPhysicalObservationsHoldV1(dir,[row]),item.kind).toBe(item.holds);expect(item.holds).toBe(Boolean(oracle.holds));
  }
 }finally{db.close();await rm(root,{recursive:true,force:true});}
});
