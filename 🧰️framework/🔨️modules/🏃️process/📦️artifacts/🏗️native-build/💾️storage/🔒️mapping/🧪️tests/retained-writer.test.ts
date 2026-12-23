import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as pause} from "node:timers/promises";
import Ajv from "ajv";
import cases from "./retained-writer.json" with {type:"json"};
import {hermeticScratchRootV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../🧪️testing/📥️invocation/🟦️.ts";
import {createIssuedResourceControlV1,withAcceptedPhysicalCleanupV1,withRequestedIssuedResourceControlV1} from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {acquireNativeStorageMaintenanceMappingWriterV1,releaseNativeStorageMappingWriterV1,withNativeStorageMappingReadV1} from "../🟦️.ts";
declareBuildTestEnvelopeV1({owner:"native-mapping-retained-writer",maximumElapsedMilliseconds:60000,capabilities:{artifacts:true}});
const shape={type:"array",items:{type:"object",additionalProperties:false,required:["id","reader","joins"],properties:{id:{type:"string"},reader:{enum:["descendant","nested","independent"]},joins:{type:"boolean"}}}};
const oracle=(reader:string):boolean=>{
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE control(id TEXT PRIMARY KEY,parent TEXT);INSERT INTO control VALUES('writer',NULL),('descendant','writer'),('middle','writer'),('nested','middle'),('independent',NULL)");
  return db.query("WITH RECURSIVE up(id) AS(SELECT ? UNION ALL SELECT c.parent FROM control c JOIN up ON c.id=up.id WHERE c.parent IS NOT NULL) SELECT id FROM up WHERE id='writer'").all(reader).length>0;
 }finally{db.close();}
};
test("the retained writer cases are closed",()=>{expect(new Ajv().validate(shape,cases)).toBe(true);});
for(const row of cases)test(`retained mapping writer: ${row.id}`,()=>withBuildTestInvocationV1(async original=>{
 expect(oracle(row.reader)).toBe(row.joins);
 const base=hermeticScratchRootV1("native-build")??tmpdir();mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"retained-")),root=join(directory,"root"),leaseDirectory=join(directory,"leases");mkdirSync(root);mkdirSync(leaseDirectory);
 const owner=createIssuedResourceControlV1(original,"native:mapping-retained-writer",0),independent=createIssuedResourceControlV1(original,"native:mapping-retained-reader",0);
 try{
  await withAcceptedPhysicalCleanupV1(owner,{version:1,kind:"native-image",resource:"fixture:retained-writer",reserveMilliseconds:200},async(enrollment,body)=>{
   const binding={root,identity:"retained-writer",leaseDirectory},writer=await withRequestedIssuedResourceControlV1(body,0,async()=>acquireNativeStorageMaintenanceMappingWriterV1({...binding,control:body,cleanupControl:body},enrollment));
   let entered=false,read:Promise<void>|undefined;
   const enter=(control:typeof body)=>withNativeStorageMappingReadV1({...binding,control},async()=>{entered=true;});
   try{
    read=row.reader==="independent"?enter(independent):withRequestedIssuedResourceControlV1(body,5000,child=>row.reader==="nested"?withRequestedIssuedResourceControlV1(child,0,enter):enter(child));
    read.catch(()=>{});
    await Promise.race([read.catch(()=>{}),pause(1500)]);
    expect(entered).toBe(row.joins);
   }finally{await releaseNativeStorageMappingWriterV1(writer);}
   await read;expect(entered).toBe(true);
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
}),30000);
