/** 🔑 Rebuilds R368 against simulated installed R366 or R367 source. */
import * as fs from "node:fs";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {expect,mock,test} from "bun:test";
import plan366 from "./ifc-r366-source-plan.json";
import plan367 from "./ifc-r367-source-plan.json";
const originalRead=fs.readFileSync.bind(fs),originalExists=fs.existsSync.bind(fs);
const baseline=JSON.parse(originalRead(resolve(import.meta.dirname,"🗑️generated/ifc-standalone-r368-plan.json"),"utf8"));
const mode=process.env.IFC_TEST_INSTALLED==="r367"?"r367":"r366";
const fixture=mode==="r367"?(await import("./ifc-standalone-r367-portable")).updates:(await import("./ifc-standalone-r366-portable")).updates;
const rows=mode==="r367"?plan367.files:plan366.files;
const fake=new Map(rows.map(row=>[resolve(row.file),fixture.get(resolve(row.file))]));
test("installed "+mode+" yields identical R368 postimages and retained retirements",async()=>{
 mock.module("node:fs",()=>({...fs,
  existsSync(path:fs.PathLike){return typeof path==="string"&&fake.has(resolve(path))?fake.get(resolve(path))!==undefined:originalExists(path)},
  readFileSync(path:fs.PathOrFileDescriptor,...args:unknown[]){
   if(typeof path==="string"&&fake.has(resolve(path))){const value=fake.get(resolve(path));if(value===undefined)throw Object.assign(Error("absent retired source"),{code:"ENOENT"});return args[0]==="utf8"?value:Buffer.from(value)}
   return Reflect.apply(originalRead,undefined,[path,...args]);
  }
 }));
 try{
  const result=await import("./ifc-standalone-r368-portable.ts");
  const actual=result.plan.map(({file,after,bytes})=>({file,after,bytes})),expected=baseline.files.map(({file,after,bytes}:{file:string;after:string|null;bytes:number})=>({file,after,bytes}));
  expect(actual).toEqual(expected);expect(result.updates.size).toBe(17);
  expect(result.plan.filter(row=>row.after===null).map(row=>row.before)).toEqual([null,null]);
  for(const [path,value] of result.updates)expect(createHash("sha256").update(value).digest("hex")).toBe(baseline.files.find((row:{file:string})=>resolve(row.file)===path).after);
 }finally{mock.restore()}
});
