/** ⏩️ Law: a judging run of a batch stops at its first red gate (the later gates are skipped with a bilingual reason, never run and never passed), while a single landing still runs every gate and reports all of them.
 * @see ../../🧺️batch/🟦️.ts the planner that only needs to know that a run is red and which stage a gate names */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1,type LandGatePortsV1} from "../../🔬️gates/🟦️.ts";

const changeset:LandChangesetV1={stage:{version:1,id:"fast",lane:"T1",title:"fast",bases:{},deletes:[]},entries:[{path:"lib/a.ts",op:"write",base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([["lib/a.ts",new TextEncoder().encode("export const a=1;\n")]])};
const run=async(failFast:boolean,language:"en"|"de",typecheckPasses:boolean,blame:readonly string[]=[])=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-fail-fast-")),calls:string[]=[];
 try{
  mkdirSync(dirname(join(scratch,"lib/a.ts")),{recursive:true});writeFileSync(join(scratch,"lib/a.ts"),"export const a=1;\n");
  const ports:LandGatePortsV1={typecheck:async()=>{calls.push("typecheck");return {passed:typecheckPasses,lines:["lib/a.ts: TS2322"],blame};},bench:async()=>{calls.push("bench");return {passed:true,lines:[]};},notice:()=>{},now:()=>0,...failFast?{failFast:true}:{}};
  const rows=await landRunGatesV1({root:scratch,overlay:scratch,cacheDirectory:join(scratch,"cache"),changeset,language,bench:true},ports,readLandPolicyV1());
  return {rows,calls};
 }finally{rmSync(scratch,{recursive:true,force:true});}
};

test("a red gate of a fail-fast run skips the slow gates after it with the reason in both languages",async()=>{
 const en=await run(true,"en",false),de=await run(true,"de",false),status=(rows:Awaited<ReturnType<typeof run>>["rows"],id:string)=>rows.find(row=>row.id===id)!;
 expect(status(en.rows,"typecheck").status).toBe("failed");
 expect(status(en.rows,"bench").status).toBe("skipped");
 expect(en.calls).toEqual(["typecheck"]);
 expect(status(en.rows,"bench").detail).toEqual(["an earlier gate of this run is red"]);
 expect(status(de.rows,"bench").detail).toEqual(["ein früheres Gate dieses Laufs ist rot"]);
});

test("without fail-fast a red that names no file still runs every gate, a certain failure ends the landing, and a green run skips nothing",async()=>{
 const all=await run(false,"en",false);
 expect(all.calls).toEqual(["typecheck","bench"]);
 expect(all.rows.find(row=>row.id==="bench")!.status).toBe("passed");
 const certain=await run(false,"en",false,["lib/a.ts"]);
 expect(certain.calls).toEqual(["typecheck"]);
 expect(certain.rows.find(row=>row.id==="bench")!.detail).toEqual(["not run: typecheck failed first"]);
 const green=await run(true,"en",true);
 expect(green.calls).toEqual(["typecheck","bench"]);
 expect(green.rows.every(row=>row.status!=="failed")).toBe(true);
});
