import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {fileURLToPath} from "node:url";
import {withComponentDemandTransportV1} from "../🟦️.ts";
import {withPreparedComponentDemandServiceV1} from "../🏭️producer/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import boundary from "./📸️revision-boundary.json" with {type:"json"};
import requestSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import Ajv2020 from "ajv/dist/2020";

const revision="a".repeat(64);
const child=(endpoint:string,secret:string,id:string)=>new Promise<number>((resolve,reject)=>{const process=spawn(globalThis.process.execPath,[fileURLToPath(new URL("./👶️client.mjs",import.meta.url)),endpoint,secret,id,revision]);let output="";process.stdout.on("data",value=>output+=value);process.once("error",reject);process.once("exit",code=>code===0?resolve(Number(output)):reject(Error("child failed: "+code)));});

test("authenticated child requests resolve declared IDs and share a single flight",async()=>{
 const calls:string[]=[];let release!:()=>void;const gate=new Promise<void>(resolve=>{release=resolve;});
 await withComponentDemandTransportV1(revision,fixture.declared,async(id,signal)=>{calls.push(id);await gate;signal.throwIfAborted();},async channel=>{
  const send=()=>fetch(channel.endpoint,{method:"POST",headers:{"content-type":"application/json","x-semio-component-secret":channel.secret},body:JSON.stringify({version:1,id:"gis",revision})}).then(response=>response.status);
  const first=send(),second=send();
  while(calls.length===0)await new Promise(resolve=>setTimeout(resolve,1));
  await new Promise(resolve=>setTimeout(resolve,50));release();
  expect(await Promise.all([first,second])).toEqual([204,204]);
  expect(await child(channel.endpoint,channel.secret,"terrain")).toBe(204);
  for(const row of fixture.cases.slice(1))expect(await child(channel.endpoint,channel.secret,row.id)).toBe(row.status);
  expect(await child(channel.endpoint,"0".repeat(64),"gis")).toBe(403);
 });
 expect(calls).toEqual(["gis","terrain"]);
});

test("last disconnect cancels production and service joins it",async()=>{
 let started!:()=>void,stopped!:()=>void;const ready=new Promise<void>(resolve=>{started=resolve;}),done=new Promise<void>(resolve=>{stopped=resolve;});
 await withComponentDemandTransportV1(revision,["gis"],async(_id,signal)=>{started();await new Promise<void>(resolve=>signal.addEventListener("abort",()=>resolve(),{once:true}));stopped();},async channel=>{
  const cancel=new AbortController();const request=fetch(channel.endpoint,{method:"POST",headers:{"content-type":"application/json","x-semio-component-secret":channel.secret},body:JSON.stringify({version:1,id:"gis",revision}),signal:cancel.signal}).catch(()=>undefined);
  await ready;cancel.abort();await done;await request;
 });
});

test("a structural copy cannot authorize a prepared cut service",()=>{
 expect(()=>withPreparedComponentDemandServiceV1({} as never,{version:1,sourceRoot:"/copy",sourceDigest:"0".repeat(64)},{} as never,{} as never,["gis"],async()=>{},async()=>{})).toThrow();
});

test("issued transport refuses outside members and stale cut revisions", async () => {
 const oracle = new Ajv2020({strict:false}).compile(requestSchema);
 const calls: string[] = [];
 await withComponentDemandTransportV1(revision,["known"], async id => { calls.push(id); }, async channel => {
  for (const row of boundary) {
   expect(oracle(row.body), row.name).toBe(row.schemaValid);
   const response = await fetch(channel.endpoint, {method:"POST", headers:{"content-type":"application/json","x-semio-component-secret":channel.secret}, body:JSON.stringify(row.body)});
   expect(response.status, row.name).toBe(row.status);
  }
 });
 expect(calls).toEqual(["known"]);
});
