import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {mcpPreparationKeyV1,runMcpPreparationFlightV1} from "../flight.ts";
import {mcpPreparationEnvironmentV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-identity.ts";
import fixture from "./flight.json" with {type:"json"};

test("neutral preparation identities agree with SQLite and retry changed inputs",async()=>{
 using db=new Database(":memory:");
 const equal=db.query("select ? is ? as equal");
 for(const row of fixture.cases){
  expect(new Ajv({strict:false}).validate(schema.definitions.Case,row)).toBe(true);
  let calls=0,reads=0,scheduled=0;
  const identity=async()=>{reads++;return (reads===1?row.first:row.next)??undefined;};
  await runMcpPreparationFlightV1(identity,async(_key,work,signal)=>{scheduled++;await work(signal);},async()=>{calls++;},new AbortController().signal,()=>{});
  expect(calls,row.name).toBe(row.runs);
  expect(Boolean((equal.get(row.first,row.next) as {equal:number}).equal)).toBe(row.first===row.next);
  expect(scheduled,row.name).toBe(row.scheduled);
 }
});

test("client relay and plan paths do not split the same preparation",()=>{
 const validate=new Ajv({strict:false}).compile(schema.definitions.Clients);
 for(const row of fixture.clients){
  expect(validate(row),row.name).toBe(true);
  const left=mcpPreparationEnvironmentV1(row.left),right=mcpPreparationEnvironmentV1(row.right);
  expect(left).toBeDefined();expect(right).toBeDefined();
  const key=(env:readonly (readonly [string,string])[])=>mcpPreparationKeyV1("/workspace","/workspace/Cargo.toml","prototype","source","tool",env);
  expect(key(left!)===key(right!),row.name).toBe(row.equal);
 }
});

test("source, mode, toolchain, workspace, manifest and environment all separate flights",()=>{
 const values=["/workspace","/workspace/Cargo.toml","prototype","source","rust"],env=[["RUSTUP_TOOLCHAIN","stable"]] as const;
 const key=mcpPreparationKeyV1(values[0]!,values[1]!,values[2]!,values[3]!,values[4]!,env);
 for(let i=0;i<values.length;i++){const changed=[...values];changed[i]=changed[i]!+"-other";expect(mcpPreparationKeyV1(changed[0]!,changed[1]!,changed[2]!,changed[3]!,changed[4]!,env)).not.toBe(key);}
 expect(mcpPreparationKeyV1(values[0]!,values[1]!,values[2]!,values[3]!,values[4]!,[["RUSTUP_TOOLCHAIN","nightly"]])).not.toBe(key);
});

test("followers share a flight, separate identities do not, and cancelled work stops",async()=>{
 const flights=new Map<string,Promise<void>>(),started:string[]=[],release:Record<string,()=>void>={};
 const schedule=async(key:string,work:(signal:AbortSignal)=>Promise<void>,signal:AbortSignal)=>{
  let pending=flights.get(key);
  if(!pending){pending=work(signal).finally(()=>flights.delete(key));flights.set(key,pending);}
  await pending;
 };
 const work=(name:string)=>async(signal:AbortSignal)=>{started.push(name);await new Promise<void>((done,reject)=>{release[name]=done;signal.addEventListener("abort",()=>reject(signal.reason),{once:true});});};
 const a=new AbortController(),b=new AbortController(),c=new AbortController();
 const first=runMcpPreparationFlightV1(async()=>"same",schedule,work("first"),a.signal,()=>{});
 const second=runMcpPreparationFlightV1(async()=>"same",schedule,work("second"),b.signal,()=>{});
 const other=runMcpPreparationFlightV1(async()=>"other",schedule,work("other"),c.signal,()=>{});
 await Bun.sleep(10);expect(started.sort()).toEqual(["first","other"]);release.first();release.other();await Promise.all([first,second,other]);
 const stopped=new AbortController();stopped.abort(Error("cancelled"));
 await expect(runMcpPreparationFlightV1(async()=>"x",schedule,work("never"),stopped.signal,()=>{})).rejects.toThrow("cancelled");
 expect(started).not.toContain("never");
});

test("unknown inputs reserve separate flights and report late cancellation",async()=>{
 const pending=new AbortController(),keys=new Set<string>();
 await expect(runMcpPreparationFlightV1(async()=>undefined,async(key,work,signal)=>{
  keys.add(key);
  await work(signal);
  pending.abort(Error("cancelled after preparation"));
 },async()=>{},pending.signal,()=>{})).rejects.toThrow("cancelled after preparation");
 await runMcpPreparationFlightV1(async()=>undefined,async(key,work,signal)=>{
  keys.add(key);
  await work(signal);
 },async()=>{},new AbortController().signal,()=>{});
 expect(keys.size).toBe(2);
});

test("separate launchers share scheduler work and a cancelled follower leaves the leader running",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"mcp-flight-")),worker=fileURLToPath(new URL("./flight-worker.ts",import.meta.url));
 const children:ReturnType<typeof Bun.spawn>[]=[];
 const start=(id:string,key:string,kind="ok")=>{const child=Bun.spawn([process.execPath,worker,root,id,key,kind],{cwd:resolve("."),stdout:"ignore",stderr:"pipe"});children.push(child);return child;};
 const wait=async(id:string,markers:string|readonly string[],child:ReturnType<typeof Bun.spawn>)=>{
  const expected=typeof markers==="string"?[markers]:markers,deadline=Date.now()+15000;
  for(;;){
   const ready=expected.find(marker=>existsSync(join(root,id+"."+marker)));
   if(ready!==undefined)return ready;
   if(child.exitCode!==null){
    const failure=join(root,id+".error");
    throw Error(id+" exited: "+(existsSync(failure)?readFileSync(failure,"utf8")+"\n":"")+await new Response(child.stderr).text());
   }
   if(Date.now()>deadline)throw Error(id+" missing "+expected.join(" or "));
   await Bun.sleep(20);
  }
 };
 const mark=(id:string,name:string)=>writeFileSync(join(root,id+"."+name),"1");
 try{
  const first=start("first","same");await wait("first","leader",first);
  const follower=start("follower","same");await wait("follower","joined",follower);
  const cancelled=start("cancelled","same");await wait("cancelled","joined",cancelled);mark("cancelled","cancel");await wait("cancelled","error",cancelled);
  expect(existsSync(join(root,"follower.leader"))).toBe(false);expect(existsSync(join(root,"first.ok"))).toBe(false);
  mark("first","release");await wait("first","ok",first);await wait("follower","ok",follower);
  expect(readFileSync(join(root,"leaders"),"utf8").trim()).toBe("first");
  const bad=start("bad","failure","fail");await wait("bad","leader",bad);
  const peer=start("peer","failure");await wait("peer","joined",peer);mark("bad","release");
  await wait("bad","error",bad);await wait("peer","error",peer);expect(existsSync(join(root,"peer.leader"))).toBe(false);
  const leader=start("leader","cancel-leader");await wait("leader","leader",leader);
  const successor=start("successor","cancel-leader");await wait("successor","joined",successor);mark("leader","cancel");
  await wait("leader","error",leader);await wait("successor","leader",successor);mark("successor","release");await wait("successor","ok",successor);
  const known=start("known","known-fingerprint");await wait("known","leader",known);
  const unverified=start("unverified","unverified");await wait("unverified","queued",unverified);
  const secondUnverified=start("second-unverified","unverified");await wait("second-unverified","queued",secondUnverified);
  for(const [id,child,next] of [["known",known,"unverified"],["unverified",unverified,"second-unverified"],["second-unverified",secondUnverified,undefined]] as const){
   await wait(id,"leader",child);
   if(next!==undefined)expect(existsSync(join(root,next+".leader")),next).toBe(false);
   mark(id,"release");await wait(id,"ok",child);
  }
  expect(existsSync(join(root,"unverified.joined"))).toBe(false);
  expect(existsSync(join(root,"second-unverified.joined"))).toBe(false);
  expect(readFileSync(join(root,"leaders"),"utf8").trim().split("\n").slice(-3)).toEqual(["known","unverified","second-unverified"]);
 }finally{for(const child of children)if(child.exitCode===null)child.kill();await Promise.all(children.map(child=>child.exited));rmSync(root,{recursive:true,force:true});}
},30000);
