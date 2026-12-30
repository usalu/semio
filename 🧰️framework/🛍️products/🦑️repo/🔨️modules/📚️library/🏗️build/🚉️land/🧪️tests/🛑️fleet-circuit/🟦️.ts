/** 🛑️ Law: a gate run asks the fleet once per gate and stops asking it after the schema-declared number of infrastructure refusals in a row; it aborts the open fleet requests of its sibling gates when the circuit opens or a failed gate ends a fail-fast run, never offers single files of a gate the fleet could not reach, and a fleet port keeps the sibling files of a refused file.
 * @see ../../🛰️remote/🛑️circuit/🟦️.ts the circuit
 * @see ../../🧬️schema/🔣️.json `gates.fleetCircuit` */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1,type LandGatePortsV1} from "../../🔬️gates/🟦️.ts";
import {landRemoteFleetV1,type LandRemoteOutcomeV1,type LandRemotePortV1} from "../../🛰️remote/🟦️.ts";
import {landFleetCircuitV1} from "../../🛰️remote/🛑️circuit/🟦️.ts";
import {landTextV1} from "../../📖️texts/🟦️.ts";

const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🔣️.json"),"utf8")) as {alphabet:Record<string,string>;cases:{limit:number;answers:string;open:boolean[]}[]};
const policy=(refusals:number)=>{const base=readLandPolicyV1();return {...base,gates:{...base.gates,fleetCircuit:{infrastructureRefusals:refusals,unsubmittedRefusals:refusals*2}}};};
const changeset:LandChangesetV1={stage:{version:1,id:"circuit",lane:"T1",title:"circuit",bases:{},deletes:[]},entries:[{path:"lib/a.ts",op:"write",base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([["lib/a.ts",new TextEncoder().encode("export const a=1;\n")]])};
const infrastructure:LandRemoteOutcomeV1={kind:"unavailable",reason:"infrastructure",detail:"Incomplete fleet observation"};
const cancelled:LandRemoteOutcomeV1={kind:"unavailable",reason:"cancelled",detail:""};
const waits=(signal:AbortSignal|undefined):Promise<LandRemoteOutcomeV1>=>new Promise(accept=>{if(signal?.aborted)return accept(cancelled);signal?.addEventListener("abort",()=>accept(cancelled),{once:true});});

const scratch=async<T>(work:(directory:string)=>Promise<T>):Promise<T>=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-fleet-circuit-"));
 try{
  for(const file of ["lib/a.ts","lib/🧪️tests/🟦️.ts"]){mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),file.endsWith("a.ts")?"export const a=1;\n":"import {a} from \"../a.ts\";\nvoid a;\n");}
  return await work(directory);
 }finally{rmSync(directory,{recursive:true,force:true});}
};
const gates=(directory:string,ports:LandGatePortsV1,limits=policy(2))=>landRunGatesV1({root:directory,overlay:directory,cacheDirectory:join(directory,"cache"),changeset,language:"en",bench:false},{affected:async()=>[],rust:async()=>({passed:true,lines:[]}),bench:async()=>({passed:true,lines:[]}),notice:()=>{},now:()=>0,...ports},limits);

test("the circuit opens exactly where the independent Python oracle says, and stays open",()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as boolean[][];
 fixture.cases.forEach((row,index)=>{
  const circuit=landFleetCircuitV1({infrastructureRefusals:row.limit,unsubmittedRefusals:Number.MAX_SAFE_INTEGER}),seen:boolean[]=[];
  for(const letter of row.answers){const reason=fixture.alphabet[letter]!;circuit.record(reason==="verdict"?{kind:"verdict"}:{kind:"unavailable",reason});seen.push(circuit.open());}
  expect(seen,row.answers).toEqual(row.open);
  expect(seen,"oracle "+row.answers).toEqual(expected[index]!);
 });
 expect(landFleetCircuitV1({infrastructureRefusals:1,unsubmittedRefusals:1}).open()).toBe(false);
});

test("the schema declares the number of infrastructure refusals and its notice reads in both languages",()=>{
 expect(readLandPolicyV1().gates.fleetCircuit.infrastructureRefusals).toBeGreaterThanOrEqual(1);
 expect(landTextV1("en","remote.circuit",{count:2})).toContain("2 times in a row");
 expect(landTextV1("de","remote.circuit",{count:2})).toContain("2 Mal in Folge");
});

test("after the declared infrastructure refusals the run aborts the open fleet request of its sibling gate and asks no more; every gate runs here",()=>scratch(async directory=>{
 const asked:string[]=[],signals:(AbortSignal|undefined)[]=[],notices:string[]=[];let local=0,offered:unknown="unset";
 const remote:LandRemotePortV1=async call=>{asked.push(call.gate.kind);signals.push(call.signal);return call.gate.kind==="typecheck"?infrastructure:waits(call.signal);};
 const rows=await gates(directory,{remote,notice:line=>notices.push(line),typecheck:async()=>{local++;return {passed:true,lines:[]};},tests:async request=>{local++;offered=await request.offload?.("lib/🧪️tests/🟦️.ts",new AbortController().signal);return {passed:true,lines:[]};}},policy(1));
 expect(asked.sort()).toEqual(["tests","typecheck"]);
 expect(signals.every(signal=>signal?.aborted===true),"both requests were aborted by the circuit").toBe(true);
 expect(local).toBe(2);expect(offered,"a refused gate is not asked again per file").toBeUndefined();
 expect(notices.filter(line=>line.includes("times in a row")).length).toBe(1);
 expect(rows.find(row=>row.id==="typecheck")!.ran).toEqual({kind:"local",detail:"infrastructure"});
 expect(rows.find(row=>row.id==="tests")!.ran).toEqual({kind:"local",detail:"cancelled"});
 expect(rows.every(row=>row.status!=="failed")).toBe(true);
}));

test("below the declared number the sibling request keeps running and a later answer other than infrastructure resets the count",()=>scratch(async directory=>{
 const signals:(AbortSignal|undefined)[]=[];
 const remote:LandRemotePortV1=async call=>{signals.push(call.signal);return call.gate.kind==="typecheck"?infrastructure:{kind:"verdict",worker:"g1-m06",seconds:1,passed:true,lines:[]};};
 const rows=await gates(directory,{remote,typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:false,lines:["must not run here"]})},policy(2));
 expect(signals.some(signal=>signal?.aborted===true)).toBe(false);
 expect(rows.find(row=>row.id==="tests")!.ran).toEqual({kind:"fleet",detail:"g1-m06"});
}));

test("a gate the fleet cannot run is not offered file by file again, a gate that only found no room still is",()=>scratch(async directory=>{
 const asked:string[]=[];const offers:unknown[]=[];
 const remote:LandRemotePortV1=async call=>{asked.push(call.gate.kind+":"+call.gate.paths.join(","));return {kind:"unavailable",reason:"no-endpoint",detail:"gone"};};
 await gates(directory,{remote,typecheck:async()=>({passed:true,lines:[]}),tests:async request=>{offers.push(await request.offload?.("lib/🧪️tests/🟦️.ts",new AbortController().signal));return {passed:true,lines:[]};}},policy(5));
 expect(asked.sort()).toEqual(["tests:lib/🧪️tests/🟦️.ts","typecheck:lib/a.ts"]);
 expect(offers).toEqual([undefined]);
 offers.length=0;asked.length=0;
 await gates(directory,{remote:async call=>{asked.push(call.gate.kind+":"+call.gate.paths.join(","));return {kind:"unavailable",reason:"no-idle-machine",detail:"busy"};},typecheck:async()=>({passed:true,lines:[]}),tests:async request=>{offers.push(await request.offload?.("lib/🧪️tests/🟦️.ts",new AbortController().signal));return {passed:true,lines:[]};}},policy(5));
 expect(asked.filter(row=>row.startsWith("tests:"))).toHaveLength(2);
}));

test("a failed gate of a fail-fast run aborts the fleet request of the gates it skips",()=>scratch(async directory=>{
 const signals:Record<string,AbortSignal|undefined>={};
 const remote:LandRemotePortV1=async call=>{signals[call.gate.kind]=call.signal;return call.gate.kind==="typecheck"?{kind:"unavailable",reason:"no-idle-machine",detail:"busy"}:waits(call.signal);};
 const rows=await gates(directory,{failFast:true,remote,typecheck:async()=>({passed:false,lines:["lib/a.ts: TS2322"]}),tests:async()=>({passed:true,lines:[]})} as LandGatePortsV1,policy(5));
 expect(rows.find(row=>row.id==="typecheck")!.status).toBe("failed");
 expect(signals.tests?.aborted).toBe(true);
 const quiet:Record<string,AbortSignal|undefined>={};
 await gates(directory,{remote:async call=>{quiet[call.gate.kind]=call.signal;return call.gate.kind==="typecheck"?{kind:"unavailable",reason:"no-idle-machine",detail:"busy"}:{kind:"verdict",worker:"w",seconds:1,passed:true,lines:[]};},typecheck:async()=>({passed:false,lines:["x"]}),tests:async()=>({passed:true,lines:[]})},policy(5));
 expect(quiet.tests?.aborted,"without fail-fast nothing is aborted").toBe(false);
}));

test("a fleet port keeps the verdicts of the other files when one file is refused: it aborts no sibling",()=>scratch(async directory=>{
 const signals:(AbortSignal|undefined)[]=[];
 const offload=(async(request:{file:string;signal?:AbortSignal})=>{
  signals.push(request.signal);
  if(request.file==="lib/t0.ts")return {kind:"local",reason:"no-endpoint",detail:"gone"};
  return {kind:"done",origin:"g1-m09",exitCode:0,seconds:1,stderr:"",streamed:false,result:{files:[{file:request.file,status:"passed"}]}};
 }) as never;
 const port=landRemoteFleetV1(directory,{},{offload},policy(2)),files=Array.from({length:8},(_,index)=>`lib/t${index}.ts`);
 const answer=await port({gate:{kind:"tests",paths:files},changeset,language:"en"});
 expect(answer).toMatchObject({kind:"partial",passed:true,open:[{file:"lib/t0.ts",reason:"no-endpoint"}]});
 expect(signals).toHaveLength(8);
 expect(signals.some(signal=>signal?.aborted===true)).toBe(false);
}));
