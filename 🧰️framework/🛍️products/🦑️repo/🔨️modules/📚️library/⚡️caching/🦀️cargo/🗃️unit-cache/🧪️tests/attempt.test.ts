import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./attempt-fixture.json" with {type:"json"};
import {manageV1,wrapRustcV1} from "../📜️script.ts";
import {keyEnvironmentV1} from "../🔏️key/🟦️.ts";
import {recordLookupV1,readLookupsV1} from "../💾️store/🟦️.ts";

test("scoped existing ledger compares attempts without mixing other writers",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Ticket artifacts required");const root=mkdtempSync(join(resolve(base),"unit-attempt-")),ajv=new Ajv({strict:true,allowUnionTypes:true}).addSchema(schema);try{
  for(const row of fixture.events)expect(ajv.getSchema(`${schema.$id}#/definitions/Event`)!(row)).toBe(true);for(const row of fixture.lookups)expect(ajv.getSchema(`${schema.$id}#/definitions/Lookup`)!(row)).toBe(true);
  mkdirSync(join(root,"x"),{recursive:true});mkdirSync(join(root,"y"),{recursive:true});writeFileSync(join(root,"x","g.jsonl"),fixture.events.map(x=>JSON.stringify(x)).join("\n")+"\n");for(const {version,atMs,pid,...row} of fixture.lookups)recordLookupV1(root,row as Parameters<typeof recordLookupV1>[1]);expect(readLookupsV1(root).map(row=>row.attempt)).toEqual(fixture.attempts);
  const result:any=await manageV1(["churn","--root",root,"--attempt",fixture.attempts[0],"--attempt",fixture.attempts[1]]);expect(result.coverage).toBe("incomplete");for(const row of result.attempts)expect(ajv.getSchema(`${schema.$id}#/definitions/AttemptEvidenceV1`)!(row)).toBe(true);expect(result.attempts[0].bypassReasons["native-link"]).toBe(fixture.expected.bypass);expect(result.attempts[0].eventOutcomes.bypass).toBe(1);expect(result.attempts[0].outcomes.miss).toBe(fixture.expected.miss);expect(result.attempts[0].entryMissReasons.absent).toBe(1);expect(result.attempts[1].outcomes["local-hit"]).toBe(fixture.expected.hit);expect(result.attempts[1].unsharedReasons["remote-skip: module-remap-declined"]).toBe(1);expect(result.lookups).toBe(2);expect(result.multiKey).toBe(1);expect(result.perCrate[0].differs).toContain("source");await expect(manageV1(["churn","--root",root,"--attempt","invalid"])).rejects.toThrow();expect(keyEnvironmentV1({SEMIO_UNIT_CACHE_ATTEMPT:fixture.attempts[0]},undefined)).toEqual([]);using db=new Database(":memory:");expect(db.query("select count(*) as n from json_each(?1) where json_extract(value,'$.attempt') in (?2,?3)").get(JSON.stringify(fixture.events),...fixture.attempts)).toEqual({n:3});
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("real wrapper bypass records the attempt and distinguishes returned statuses",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!base)throw Error("Ticket artifacts required");
 const root=mkdtempSync(join(resolve(base),"unit-attempt-wrapper-"));
 const validate=new Ajv({strict:true,allowUnionTypes:true}).addSchema(schema).getSchema(`${schema.$id}#/definitions/Event`)!;
 using database=new Database(":memory:");
 try{
  writeFileSync(join(root,"foo.rs"),"fn main() {}\n");
  for(const sample of fixture.bypassOutcomes){
   if(sample.signal&&process.platform==="win32")continue;
   const lane="g"+sample.exitStatus;
   const terminate=sample.signal?`process.kill(process.pid,${JSON.stringify(sample.signal)})`:`process.exit(${sample.exitStatus})`;
   const environment={...process.env,SEMIO_UNIT_CACHE_ROOT:root,SEMIO_UNIT_CACHE:"on",SEMIO_UNIT_CACHE_LANE:lane,SEMIO_UNIT_CACHE_LANE_OWNER:undefined,SEMIO_UNIT_CACHE_LANE_ROOT:undefined,SEMIO_UNIT_CACHE_WORKSPACE_ROOT:undefined,SEMIO_UNIT_CACHE_SLOTS:"0",SEMIO_UNIT_CACHE_ATTEMPT:fixture.attempts[0],SEMIO_UNIT_CACHE_INNER:JSON.stringify([process.execPath,"-e",`if(process.env.SEMIO_UNIT_CACHE_ATTEMPT!==undefined)process.exit(38); ${terminate}`])};
   expect(await wrapRustcV1(["foo.rs","--crate-name","foo"],environment,root),sample.name).toBe(sample.exitStatus);
   const payload=readFileSync(join(root,"x",lane+".jsonl"),"utf8").trim(),event=JSON.parse(payload);
   expect(validate(event),sample.name).toBe(true);
   expect(event.attempt).toBe(fixture.attempts[0]);
   expect(event.kind).toBe("bypass");
   expect(event.reason).toBe("no-out-dir");
   expect(database.query("select json_extract(?1,'$.compileOutcome.exitStatus') as status, json_type(?1,'$.compileOutcome.localCommandMilliseconds') as timing").get(payload),sample.name).toEqual({status:sample.exitStatus,timing:"integer"});
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
