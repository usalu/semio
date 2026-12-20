import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {isUtf8} from "node:buffer";
import {join,resolve} from "node:path";
import {RetainedRustCargoArtifactV1,retainedRustCargoFramesV1,retainedRustLibtestOutcomeV1} from "../📸️retained/👷️worker/🎛️terminal.ts";
import fixture from "./retained-harness.json" with {type:"json"};
import streams from "./retained-cargo-stream.json" with {type:"json"};

test("retained Cargo and libtest terminals require one exact executable and result",()=>{
 const db=new Database(":memory:");
 const cwd=resolve("retained-fixture"),target=join(cwd,"target"),source=join(cwd,"src","lib.rs"),artifact=join(target,"case.exe"),filter="module::chosen";
 const capture=(stdout:string,status:number|null=0)=>({version:1 as const,stdout,stderr:"",status,signal:status===null?"SIGTERM":null});
 const buildFinished=JSON.stringify({reason:"build-finished",success:true});
 try{
  for(const row of fixture.artifacts){
   const line=JSON.stringify({reason:"compiler-artifact",package_id:row.package,profile:{test:true},target:{name:"case",kind:["lib"],src_path:row.source==="held"?source:join(cwd,"live","lib.rs")},executable:row.path==="target"?artifact:join(cwd,"elsewhere","case.exe")});
   const lines=Array.from({length:row.count},()=>line);
   if(row.completion==="early")lines.unshift(buildFinished);
   if(row.completion==="success")lines.push(buildFinished);
   const answer=db.query("select (?1='owner' and ?2='held' and ?3='target' and ?4=1 and ?5='success') as accepted").get(row.package,row.source,row.path,row.count,row.completion);
   expect(answer,row.id).toEqual({accepted:Number(row.accept)});
   const observe=()=>{
     const selected=new RetainedRustCargoArtifactV1({packageId:"owner",target:{kind:"lib",name:"case"},source},target);
     for(const frame of lines)selected.observe(JSON.parse(frame));
     return selected.finish(0);
    };
   if(row.accept)expect(observe(),row.id).toBe(artifact);else expect(observe,row.id).toThrow();
  }
  for(const row of fixture.harness){
   const lines=["running "+row.count+" test","test module::"+row.case+" ... "+row.verdict],passed=row.verdict==="ok";
   const summary="test result: "+row.verdict+". "+Number(passed)+" passed; "+Number(!passed)+" failed; 0 ignored; 0 measured; 198 filtered out; finished in 0.00s";
   if(row.summary!=="missing")lines.push(summary);
   if(row.summary==="double")lines.push(summary);
   const answer=db.query("select (?1='chosen' and ?2=1 and ?3='exact' and ((?4=0 and ?5='ok') or (?4=101 and ?5='FAILED'))) is true as accepted").get(row.case,row.count,row.summary,row.status,row.verdict);
   expect(answer,row.id).toEqual({accepted:Number(row.accept)});
   const observe=()=>retainedRustLibtestOutcomeV1(capture(lines.join("\n"),row.status),filter,"a".repeat(64));
   if(row.accept)expect(observe(),row.id).toMatchObject({verdict:passed?"passed":"failed",executed:1,ignored:0});else expect(observe,row.id).toThrow();
  }
 }finally{db.close();}
});

test("retained Cargo consumes strict UTF-8 chunks in a bounded stream",async()=>{
 const db=new Database(":memory:");
 try{
  for(const row of streams){
   const bytes=Buffer.from(row.hex,"hex");
   const result=db.query("SELECT length(?1) <= ?2 AND substr(?1,-1,1)=x'0a' AND ?3 AS accepted").get(bytes,row.limit,Number(isUtf8(bytes)));
   expect(result,row.name).toEqual({accepted:Number(row.accepted)});
   async function* split(){for(let i=0;i<bytes.length;i++)yield bytes.subarray(i,i+1);}
   const observed=async()=>{const lines:string[]=[];for await(const line of retainedRustCargoFramesV1(split(),row.limit))lines.push(line);return lines;};
   if(row.accepted)expect(await observed(),row.name).toEqual(['{"name":"Köln"}','{"reason":"build-finished","success":true}']);
   else await expect(observed()).rejects.toThrow();
  }
 }finally{db.close();}
});

test("retained Cargo yields each complete frame before requesting the next chunk",async()=>{
 let pulls=0;
 async function* source(){
  pulls++;yield Buffer.from('{"name":"first"}\n');
  pulls++;yield Buffer.from('{"name":"second"}\n');
 }
 const frames=retainedRustCargoFramesV1(source());
 try{
  expect(await frames.next()).toEqual({done:false,value:'{"name":"first"}'});
  expect(pulls).toBe(1);
  expect(await frames.next()).toEqual({done:false,value:'{"name":"second"}'});
  expect(pulls).toBe(2);
  expect((await frames.next()).done).toBe(true);
 }finally{await frames.return(undefined);}
});


test("retained Cargo stream policy fits native Cargo ceiling and SQLite boundaries",async()=>{
 const fixture=await Bun.file(new URL("./retained-output-policy.json",import.meta.url)).json();
 const schema=await Bun.file(new URL("../🧬️schema/🔣️.json",import.meta.url)).json();
 const native=await Bun.file(new URL("../../../🏃️process/🦀️cargo/🛤️native/🧬️schema/capture-policy.json",import.meta.url)).json();
 const maximum=schema.definitions.RetainedCargoOutput.const.maximumBytes,db=new Database(":memory:");
 try{
  expect(maximum).toBe(fixture.maximumBytes);
  expect(maximum).toBeLessThanOrEqual(native.definitions.PlanningLimits.const.maximumBytes);
  for(const row of fixture.limits){
   const oracle=db.query("select ?1 between 1 and ?2 as accepted").get(row.bytes,maximum);
   expect(oracle).toEqual({accepted:Number(row.accepted)});
   async function* empty(){}
   const observed=async()=>{for await(const _ of retainedRustCargoFramesV1(empty(),row.bytes)){} };
   if(row.accepted)await expect(observed()).resolves.toBeUndefined();else await expect(observed()).rejects.toThrow();
  }
 }finally{db.close();}
});
