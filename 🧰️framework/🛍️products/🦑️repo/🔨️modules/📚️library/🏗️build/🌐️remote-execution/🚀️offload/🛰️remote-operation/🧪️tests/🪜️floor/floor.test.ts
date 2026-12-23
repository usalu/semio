/** 🪜️ Contract: a request that carries the implementation floor of its requester is executed only by a worker that runs that snapshot or one promoted at or after it. A worker below the floor promotes first (single flight, keyed by cut and floor) and refuses with `implementation-stale` when it stays below, so older code never executes the request; a request without a floor is untouched. The floor test equals an independent Python oracle, the schema validates the request shape, the operation list comes from the policy.
 * @see ../../📐️policy/🟦️.ts, ../../👷️worker/🟦️.ts, ../../🪜️implementation-floor/🟦️.ts */
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import{expect,test}from"bun:test";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{REMOTE_OPERATION_POLICY_V1 as policy,remoteFaultOfLineV1,remoteImplementationFloorMetV1,remoteImplementationFloorWantedV1,remoteOperationProblemV1}from"../../📐️policy/🟦️.ts";
import{createRemoteOperationsV1}from"../../👷️worker/🟦️.ts";
import{localImplementationV1}from"../../🪜️implementation-floor/🟦️.ts";
import vectors from"./floor.json"with{type:"json"};

const signal=new AbortController().signal,cut={"g1-m01":{segment:2,bytes:50}};
const floor=vectors.floor,request=(extra:object={})=>({version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:"tools setup",arguments:{targets:["all"]}},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:512},...extra});
const directories:string[]=[];
const workerOf=(implementation?:Parameters<typeof createRemoteOperationsV1>[0]["implementation"],local=cut)=>{const directory=mkdtempSync(join(tmpdir(),"floor-"));directories.push(directory);return createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>local,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"d"},repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["tools"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:(()=>{let at=0;return()=>at+=1;})(),directory,...implementation===undefined?{}:{implementation}});};
const fault=(result:{kind:string;message?:string}):string=>remoteFaultOfLineV1(result.message??"")?.code??result.kind;

test("the floor test equals the independent Python oracle on every world",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./floor.py",import.meta.url)),fileURLToPath(new URL("./floor.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const rows=JSON.parse(done.stdout) as {floor:typeof floor|null;have:typeof floor|null;met:boolean}[];
 expect(rows.length).toBe(2+2*vectors.times.length+1);
 for(const row of rows)expect(remoteImplementationFloorMetV1(row.floor??undefined,row.have??undefined),JSON.stringify(row)).toBe(row.met);
});

test("the request schema accepts a floor, refuses a malformed one, and the policy names the operations that carry it",()=>{
 expect(remoteOperationProblemV1("Request",request({implementationFloor:floor}))).toBeUndefined();
 expect(remoteOperationProblemV1("Request",request({implementationFloor:{...floor,digest:"zz"}}))).toBeDefined();
 expect(remoteOperationProblemV1("Request",request({implementationFloor:{digest:floor.digest}}))).toBeDefined();
 expect(new Ajv({strict:false}).validate((schema.definitions.Policy.properties as Record<string,object>).implementationFloor,policy.implementationFloor),"the floor rule matches its schema").toBe(true);
 expect(schema.definitions.Policy.required).toContain("implementationFloor");
 expect(remoteImplementationFloorWantedV1("run")).toBe(true);
 expect(remoteImplementationFloorWantedV1("tools setup")).toBe(false);
 expect(policy.faults).toContain("implementation-stale");
 for(const language of["en","de"] as const)expect((schema.messages as Record<string,Record<string,string>>)[language]!["fault.implementation-stale"]).toContain("{detail}");
});

test("a worker at the floor executes without promoting, one below promotes once and then executes, one that stays below refuses and executes nothing",async()=>{
 const asked:string[]=[],ahead=Object.fromEntries(Object.entries(cut).map(([origin,cursor])=>[origin,{...cursor,bytes:cursor.bytes+7}]));
 let promotions=0,have:{digest:string;promotedAtMs:number}|undefined={digest:vectors.other,promotedAtMs:floor.promotedAtMs};
 const at=workerOf({current:()=>have,promote:async()=>{promotions++;return{ready:true,detail:""};}});
 expect((await at.begin(request({implementationFloor:floor}) as never,signal)).kind).toBe("run");
 expect(promotions).toBe(0);
 have={digest:vectors.other,promotedAtMs:floor.promotedAtMs-1};
 const promoting=workerOf({current:()=>have,promote:async cut=>{asked.push(cut);promotions++;have={digest:vectors.other,promotedAtMs:floor.promotedAtMs+5};return{ready:true,detail:""};}},ahead as typeof cut);
 expect((await promoting.begin(request({implementationFloor:floor}) as never,signal)).kind).toBe("run");
 expect(promotions).toBe(1);
 expect(asked,"the promotion is asked for the cut of this replica, not for the request's").toEqual([JSON.stringify(ahead)]);
 have={digest:vectors.other,promotedAtMs:0};
 const stale=await workerOf({current:()=>have,promote:async()=>{promotions++;return{ready:false,detail:"the tree is blocked"};}}).begin(request({implementationFloor:floor}) as never,signal);
 expect(stale.kind).toBe("refuse");expect(fault(stale as never)).toBe("implementation-stale");
 expect((stale as {message:string}).message).toContain("the tree is blocked");
 expect(promotions).toBe(2);
 const without=await workerOf().begin(request({implementationFloor:floor}) as never,signal);
 expect(fault(without as never)).toBe("implementation-stale");
});

test("a request without a floor never asks the implementation, and a thrown promotion is a refusal, not a crash",async()=>{
 let asked=0;
 const spy=workerOf({current:()=>{asked++;return undefined;},promote:async()=>{asked++;return{ready:true,detail:""};}});
 expect((await spy.begin(request() as never,signal)).kind).toBe("run");
 expect(asked).toBe(0);
 const throwing=await workerOf({current:()=>undefined,promote:async()=>{throw Error("boom");}}).begin(request({implementationFloor:floor}) as never,signal);
 expect(fault(throwing as never)).toBe("implementation-stale");
});

test("the local implementation of a directory without a store is unknown and never throws",()=>{
 const empty=mkdtempSync(join(tmpdir(),"floor-root-"));directories.push(empty);
 expect(localImplementationV1(empty,{})).toBeUndefined();
});

import{afterAll}from"bun:test";
afterAll(()=>{for(const path of directories)rmSync(path,{recursive:true,force:true});});
