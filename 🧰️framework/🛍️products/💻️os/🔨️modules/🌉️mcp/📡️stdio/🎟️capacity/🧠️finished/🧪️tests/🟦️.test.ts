import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {runMcpPreparationFlightV1} from "../../flight.ts";
import {createMcpFinishedPreparationV1,mcpFinishedRecordPathV1,parseMcpFinishedRecordV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const digest=(text:string)=>createHash("sha256").update(text).digest("hex"),ajv=new Ajv({strict:false}).addSchema(schema,"finished");

for(const row of fixture.starts as readonly {name:string;starts:readonly {inputs:string|null;during?:string;before?:string}[];builds:number}[])test(row.name,async()=>{
 expect(ajv.validate({$ref:"finished#/definitions/Starts"},row)).toBe(true);
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"mcp-finished-")),manifest=join(root,"Cargo.toml");
 let builds=0,published:string|undefined;
 try{
  for(const start of row.starts){
   if(start.before==="foreign-program")published=digest("foreign");
   if(start.before==="program-gone")published=undefined;
   if(start.before==="record-damaged"){const path=mcpFinishedRecordPathV1(root,manifest,"prototype");mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"{");}
   let inputs=start.inputs;
   const lines:string[]=[],finished=createMcpFinishedPreparationV1(root,manifest,"prototype",async()=>published,line=>lines.push(line)),before=builds;
   await runMcpPreparationFlightV1(async()=>inputs===null?undefined:digest(inputs),async(_key,work,signal)=>{await work(signal);},async()=>{builds++;published=digest("program of "+inputs+" "+builds);finished.built(published);if(start.during)inputs=start.during;},new AbortController().signal,line=>lines.push(line),finished);
   expect(lines.some(line=>line.includes("nothing is built")&&line.includes("nichts wird gebaut"))).toBe(builds===before);
  }
  expect(builds).toBe(row.builds);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("closed records agree with Ajv",()=>{
 for(const row of fixture.records){
  expect(ajv.validate({$ref:"finished#/definitions/Record"},JSON.parse(row.text)),row.name).toBe(row.valid);
  expect(parseMcpFinishedRecordV1(row.text)!==undefined,row.name).toBe(row.valid);
 }
 expect(parseMcpFinishedRecordV1("{")).toBeUndefined();
});

test("a follower that built nothing itself remembers nothing",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"mcp-finished-"));
 try{
  const finished=createMcpFinishedPreparationV1(root,join(root,"Cargo.toml"),"prototype",async()=>digest("program"),()=>{});
  await finished.keep(digest("a"));
  expect(await finished.holds(digest("a"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
