/** 📌️ Contract: a request of a pinned operation carries the sha256 of the owner registry and of the project manifest of every task it names, so a worker whose replica holds the cut but another content of a manifest refuses `base` instead of failing in its graph read (`Unknown admitted build target`) and the scheduler tries the next worker. The pins equal an independent Python oracle (hashlib, own prefix resolution), the schema validates their shape, the operations come from the policy.
 * @see ../../📌️pins/🟦️.ts, ../../👷️worker/🟦️.ts */
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{remoteOperationProblemV1,remotePinsWantedV1}from"../../📐️policy/🟦️.ts";
import{createRemoteOperationsV1}from"../../👷️worker/🟦️.ts";
import{remotePinnedOwnerV1,remotePinsOfV1}from"../../📌️pins/🟦️.ts";
import vectors from"./pins.json"with{type:"json"};

const files=vectors.files as Record<string,string>,read=(path:string)=>{const key=path.slice("/checkout/".length);if(!(key in files))throw Error("absent "+key);return Buffer.from(files[key]!,"utf8");};
const cut={"g1-m01":{segment:2,bytes:50}},signal=new AbortController().signal;
const request=(extra:object={})=>({version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:"tools setup",arguments:{targets:["all"]}},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:600,memoryMegabytes:512},...extra});

test("the pins of every case equal the independent Python oracle and the expected paths",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./pins.py",import.meta.url)),fileURLToPath(new URL("./pins.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const rows=JSON.parse(done.stdout) as {name:string;pins:{path:string;sha256:string}[]}[];
 expect(rows.length).toBe(vectors.cases.length);
 for(const [at,row] of rows.entries()){
  const item=vectors.cases[at]!,ours=remotePinsOfV1("/checkout",item.operation,{...item.task===undefined?{}:{task:item.task},...(item as {workspace?:string[]}).workspace===undefined?{}:{workspace:(item as {workspace:string[]}).workspace}},read);
  expect(ours,item.name).toEqual(row.pins);
  expect(ours.map(pin=>pin.path),item.name).toEqual(item.paths);
  for(const pin of ours)expect(pin.sha256).toBe(createHash("sha256").update(files[pin.path]!).digest("hex"));
 }
});

test("the owner of a selector is the longest owner prefix, never a name that merely starts alike",()=>{
 const owners=new Map([["@s/a",""],["@s/a:b",""],["@s/play",""]]);
 expect(remotePinnedOwnerV1("@s/a:b:test",owners)).toBe("@s/a:b");
 expect(remotePinnedOwnerV1("@s/a:test",owners)).toBe("@s/a");
 expect(remotePinnedOwnerV1("@s/playground:t",owners)).toBeUndefined();
 expect(remotePinnedOwnerV1("@s/play",owners)).toBe("@s/play");
 expect(remotePinnedOwnerV1("",owners)).toBeUndefined();
});

test("an unreadable registry or manifest adds no pin and never throws",()=>{
 expect(remotePinsOfV1("/checkout","run",{task:["@s/play:t"]},()=>{throw Error("gone");})).toEqual([]);
 expect(remotePinsOfV1("/checkout","run",{task:["@s/play:t"]},path=>path.endsWith("p/project.json")?(()=>{throw Error("gone");})():read(path))).toEqual([]);
});

test("the request schema accepts pins, refuses malformed ones, and the policy names the operations that carry them",()=>{
 const pin={path:"p/project.json",sha256:"a".repeat(64)};
 const validatePin=new Ajv({strict:true}).compile(schema.definitions.Pin);
 for(const row of vectors.paths){
  const value={...pin,path:row.path};
  expect(validatePin(value),row.path).toBe(row.accepted);
  expect(remoteOperationProblemV1("Request",request({pins:[value]}))===undefined,row.path).toBe(row.accepted);
 }
 expect(remoteOperationProblemV1("Request",request({pins:[pin]}))).toBeUndefined();
 expect(remoteOperationProblemV1("Request",request({pins:[{...pin,sha256:"zz"}]}))).toBeDefined();
 expect(remoteOperationProblemV1("Request",request({pins:[]}))).toBeDefined();
 expect(remoteOperationProblemV1("Request",request({pins:[pin,pin]}))).toBeDefined();
 expect(remotePinsWantedV1("run")).toBe(true);
 expect(remotePinsWantedV1("cargo build")).toBe(true);
 expect(remotePinsWantedV1("cargo check")).toBe(false);
 expect(remotePinsWantedV1("tools setup")).toBe(false);
});

const workerOf=(digests:Record<string,string|undefined>)=>createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:path=>digests[path]},repo:"/bin/repo",environment:{PATH:"/bin"},capabilities:["tools"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{},now:(()=>{let at=0;return()=>at+=1;})(),directory:"/nonexistent-remote-operations"});

test("a worker whose replica holds another content of a pinned file refuses base and executes nothing, one that holds it runs",async()=>{
 const pins=[{path:"p/project.json",sha256:"a".repeat(64)}];
 const stale=await workerOf({"p/project.json":"b".repeat(64)}).begin(request({pins}) as never,signal);
 expect(stale.kind).toBe("refuse");expect((stale as {reason:string}).reason).toBe("input-differs");
 expect((stale as {message:string}).message).toContain("p/project.json");
 const absent=await workerOf({}).begin(request({pins}) as never,signal);
 expect((absent as {reason:string}).reason).toBe("input-differs");
 expect((await workerOf({"p/project.json":"a".repeat(64)}).begin(request({pins}) as never,signal)).kind).toBe("run");
 expect((await workerOf({}).begin(request() as never,signal)).kind).toBe("run");
 expect((await workerOf({}).begin(request({pins:[{path:"../outside",sha256:"a".repeat(64)}]}) as never,signal)).kind).toBe("fail");
 expect((await workerOf({}).begin(request({pins:[pins[0],{...pins[0],sha256:"b".repeat(64)}]}) as never,signal)).kind).toBe("fail");
});
