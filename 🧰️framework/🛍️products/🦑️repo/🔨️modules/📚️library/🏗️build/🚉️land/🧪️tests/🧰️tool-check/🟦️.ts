/** 🧰️ Law: the tool check of a landing fails it only for the stage's own findings, names the live ones, is skipped when the tools use no file of the landing, and is unverified, never passed and never caused, when it cannot run.
 * @see ../../🔬️gates/🧰️tool-check/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import type {LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1,type LandGatePortsV1} from "../../🔬️gates/🟦️.ts";
import {LAND_TOOLS_STORE_V1} from "../../🔬️gates/🧰️tool-check/🟦️.ts";
import policy from "../../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

type Case=(typeof fixture)["cases"][number];
const landing=async(tools:LandGatePortsV1["tools"],language:"en"|"de"="en",signal?:AbortSignal,store=true)=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-tool-check-")),notices:string[]=[],slow:string[]=[];
 try{
  for(const tree of ["live","overlay"]){mkdirSync(join(scratch,tree,"lib"),{recursive:true});writeFileSync(join(scratch,tree,"lib/a.ts"),"export const a="+(tree==="live"?1:2)+";\n");}
  if(store)mkdirSync(join(scratch,"live",LAND_TOOLS_STORE_V1),{recursive:true});
  writeFileSync(join(scratch,"live/lib/live-only.ts"),"live");writeFileSync(join(scratch,"live/lib/gone.ts"),"gone");
  const changeset:LandChangesetV1={stage:{version:1,id:"tool",lane:"T1",title:"tool",bases:{},deletes:["lib/gone.ts"]},entries:[{path:"lib/a.ts",op:"write",base:null,after:"1".repeat(64),area:"none"},{path:"lib/gone.ts",op:"delete",base:"1".repeat(64),after:null,area:"none"}],bytes:new Map([["lib/a.ts",new TextEncoder().encode("export const a=2;\n")]])};
  const rows=await landRunGatesV1({root:join(scratch,"live"),overlay:join(scratch,"overlay"),cacheDirectory:join(scratch,"cache"),changeset,language,bench:false},{...tools?{tools}:{},typecheck:async()=>{slow.push("typecheck");return {passed:true,lines:[]};},tests:async()=>({passed:true,lines:[]}),notice:line=>{notices.push(line);},now:()=>0,...signal?{signal}:{}});
  return {rows,row:rows.find(found=>found.id==="tool-check"),notices,slow};
 }finally{rmSync(scratch,{recursive:true,force:true});}
};
const answering=(row:Case):LandGatePortsV1["tools"]=>async()=>{if(row.report==="throws")throw Error("there is no last good tool list");return row.report as never;};

test("the fixture follows its schema and the independent oracle agrees with it",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([oracle.status,oracle.stderr]).toEqual([0,""]);
});

for(const row of fixture.cases)test(row.name,async()=>{
 const {landToolVerdictV1}=await import("../../🔬️gates/🧰️tool-check/🟦️.ts");
 if(row.report!=="throws")expect(landToolVerdictV1(row.report as never,row.members)).toBe(row.verdict as "passed");
 const {row:found,slow}=await landing(answering(row),"en",undefined,!("store" in row));
 expect<unknown[]>([found!.status,found!.verdict]).toEqual([row.status,"rowVerdict" in row?row.rowVerdict:undefined]);
 expect(slow).toEqual(row.status==="failed"?[]:["typecheck"]);
});

test("an own finding names kind, place, target and reason in both languages and blames its file; a live one is named beside it",async()=>{
 const row=fixture.cases.find(found=>found.name.startsWith("an own finding beside"))!;
 for(const [language,words] of [["en","the live tree has this too"],["de","auch der Live-Stand hat das"]] as const){
  const {row:found,notices}=await landing(answering(row),language);
  for(const part of ["missing-target","lib/a.ts:3","lib/gone.ts","no file"])expect(found!.detail[0]).toContain(part);
  expect(found!.blame).toEqual(["lib/a.ts"]);
  expect(found!.detail.at(-1)).toContain(words);
  expect(notices).toContain(found!.detail.at(-1)!);
 }
});

test("the check is asked with the written and deleted paths and sees the tree as it will be",async()=>{
 const seen:unknown[]=[];
 await landing(async run=>{seen.push(run.members,["lib/a.ts","lib/gone.ts","lib/live-only.ts"].map(path=>{const bytes=run.view.read(path);return bytes===undefined?null:new TextDecoder().decode(bytes);}));return {findings:[],counted:0,examined:["lib/a.ts"]};});
 expect(seen).toEqual([["lib/a.ts","lib/gone.ts"],["export const a=2;\n",null,"live"]]);
});

test("a module that cannot be loaded is a check that could not run, and a cancellation stays one",async()=>{
 const missing="./no-such-module.ts",{row}=await landing(async()=>{await import(missing);return undefined as never;});
 expect(row!.status).toBe("unverified");
 const stop=new AbortController();
 await expect(landing(async()=>{stop.abort();throw Error("stopped");},"en",stop.signal)).rejects.toMatchObject({code:"cancelled"});
});

test("a checkout without repo tools has no tool check",async()=>{
 expect((await landing(undefined)).row).toBeUndefined();
});

test("without a store of last good tools the row is skipped and visible in both languages and the check is not asked",async()=>{
 expect(LAND_TOOLS_STORE_V1).toBe(policy.definitions.Policy.const.implementationStore);
 for(const [language,words] of [["en","no last good tools on this machine, nothing to compare with"],["de","auf diesem Rechner gibt es keine letzten guten Werkzeuge, nichts zu vergleichen"]] as const){
  let asked=0;
  const {row,notices,slow}=await landing(async()=>{asked++;throw Error("not reached");},language,undefined,false);
  expect([row!.status,row!.detail,asked,slow]).toEqual(["skipped",[words],0,["typecheck"]]);
  expect(notices.join("\n")).toContain(words);
 }
});
