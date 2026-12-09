/** 🔬️ Contract: the fleet breaker is one typed health fact per endpoint shared by the processes of a machine. The first failed request opens it; while it is open exactly one request at a time (the probe) reaches the endpoint, started by the next real lookup after the previous probe ended, and every other lookup is an immediate local miss that sends nothing; an answered request closes it (only when it was sent after it opened). There is no fixed window and no timer. The expectations come from an independent Python oracle.
 * @see ../../📡️client/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {createGraphFleetClientV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
type Step={op:"lookup";answer:"ok"|"fail"|"hold"}|{op:"settle";of:number;answer:"ok"|"fail"};

test("the probe breaker sends one probe at a time and equals an independent Python implementation",async()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 const expected=JSON.parse(python.stdout) as {name:string;calls:string[];open:boolean;remote:number}[];
 expect(expected.length).toBe(fixture.cases.length);
 for(const[index,row]of fixture.cases.entries()){
  const directory=mkdtempSync(join(tmpdir(),"probe-"));scratch.push(directory);
  let remote=0;const pending=new Map<number,(answer:"ok"|"fail")=>void>(),lookups=new Map<number,Promise<unknown>>();let next=0;
  const client=createGraphFleetClientV1({endpoint:"http://graph.invalid",instance:"test",token:undefined,upload:false,stateDirectory:directory},{fetch:((_url:string,init:{signal:AbortSignal})=>{
   remote++;const mine=next;
   return new Promise<Response>((resolve,reject)=>{
    pending.set(mine,answer=>answer==="ok"?resolve(new Response(null,{status:404})):reject(new TypeError("fetch failed")));
    init.signal.addEventListener("abort",()=>reject(init.signal.reason),{once:true});
   });
  }) as unknown as typeof fetch});
  const calls:string[]=[];
  for(const[at,step]of (row.steps as Step[]).entries()){
   await Bun.sleep(6);
   if(step.op==="settle"){pending.get(step.of)!(step.answer);pending.delete(step.of);await lookups.get(step.of);calls.push("settled");continue;}
   const before=remote;next=at;
   const run=client.getResult(at.toString(16).padStart(64,"0"));lookups.set(at,run);
   await Bun.sleep(6);
   const sent=remote>before;calls.push(sent?"remote":"local");
   if(sent&&step.answer!=="hold"){pending.get(at)!(step.answer);pending.delete(at);await run;}
   if(!sent)expect(await run,`${row.name} step ${at}: a refused lookup answers at once`).toBe("down");
  }
  expect({name:row.name,calls,open:client.open(),remote},row.name).toEqual({name:row.name,calls:expected[index]!.calls,open:expected[index]!.open,remote:expected[index]!.remote});
  expect(existsSync(join(directory,"probe")),`${row.name}: no probe lease outlives the probes`).toBe([...pending.keys()].length>0&&expected[index]!.open);
 }
},60000);

test("after the breaker opened, N lookups make zero remote calls while the probe is in flight, and one probe that is answered closes it",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"probe-"));scratch.push(directory);
 let remote=0;const waiting:((answer:"ok"|"fail")=>void)[]=[];
 const client=createGraphFleetClientV1({endpoint:"http://graph.invalid",instance:"test",token:undefined,upload:false,stateDirectory:directory},{fetch:((_url:string,init:{signal:AbortSignal})=>{remote++;return new Promise<Response>((resolve,reject)=>{waiting.push(answer=>answer==="ok"?resolve(new Response(null,{status:404})):reject(new TypeError("fetch failed")));init.signal.addEventListener("abort",()=>reject(init.signal.reason),{once:true});});}) as unknown as typeof fetch});
 const first=client.getResult("1".repeat(64));await Bun.sleep(6);waiting.shift()!("fail");expect(await first).toBe("down");expect(client.open()).toBe(true);
 await Bun.sleep(6);
 const probe=client.getResult("2".repeat(64));await Bun.sleep(6);
 expect(remote).toBe(2);expect(client.usable(),"a probe is in flight: nothing else is sent").toBe(false);
 for(let at=0;at<500;at++)expect(await client.getResult(at.toString(16).padStart(64,"0"))).toBe("down");
 expect(remote,"500 lookups sent nothing").toBe(2);
 waiting.shift()!("ok");expect(await probe).toBe("miss");expect(client.open()).toBe(false);expect(client.usable()).toBe(true);
 const after=client.getResult("3".repeat(64));await Bun.sleep(6);expect(remote).toBe(3);waiting.shift()!("ok");expect(await after).toBe("miss");
},30000);
