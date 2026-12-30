import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {isAbsolute,resolve} from "node:path";
import Ajv from "ajv";
import fixture from "./cargo-proof-fixture.json" with {type:"json"};
import fixtureSchema from "./cargo-proof-fixture.schema.json" with {type:"json"};

test("captured preparation proof obeys the held identity fixture",async()=>{
 const root=process.cwd();
 const {requireCapturedRuntimeEntryProofV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🔏️proof/🟦️.ts"));
 const {validateJsonSchemaSubset}=await import(resolve(root,"🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
 const schema=await Bun.file(resolve(root,"🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json")).json();
 const ajv=new Ajv({strict:true,allowUnionTypes:true}),validateFixture=ajv.compile(fixtureSchema),validateProof=ajv.compile(schema.definitions.Proof);
 expect(validateFixture(fixture),ajv.errorsText(validateFixture.errors)).toBe(true);
 expect(validateJsonSchemaSubset(fixtureSchema,fixture)).toEqual([]);
 const db=new Database(":memory:");
 try{
  for(const row of fixture){
   const raw=row.proof as Record<string,unknown>,projected=Object.fromEntries(["version","snapshot","sha256","loaderSha256","root"].filter(key=>Object.hasOwn(raw,key)).map(key=>[key,raw[key]]));
   const schemaOk=Boolean(validateProof(projected)),ownOk=validateJsonSchemaSubset(schema.definitions.Proof,projected,schema).length===0;
   expect(ownOk,row.name).toBe(schemaOk);
   const p=row.proof as {root?:string;sha256?:string;loaderSha256?:string};
   const oracle=db.query("select (?1 and ?2 and ?3 and ?4 and ?5 = ?6 and ?7 = ?8) accepted").get(Number(schemaOk),Number(typeof p.root==="string"&&isAbsolute(p.root)),Number(row.held),Number(row.hasRecheck),p.sha256??null,row.implementation,p.loaderSha256??null,row.loader) as {accepted:number|null};
   let held=row.held,checks=0,accepted=true;
   const proof={...row.proof,...row.hasRecheck?{recheck:()=>{checks++;if(!held)throw Error("released");}}:{}};
   try{requireCapturedRuntimeEntryProofV1(proof as never,row.implementation,row.loader);}catch{accepted=false;}
   expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);
   expect(accepted,row.name).toBe(row.accepted);
   if(row.accepted){
    expect(checks).toBe(1);
    held=false;
    expect(()=>requireCapturedRuntimeEntryProofV1(proof as never,row.implementation,row.loader)).toThrow();
    expect(checks).toBe(2);
   }
  }
 }finally{db.close();}
});
