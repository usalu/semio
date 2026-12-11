/** 🛟️ Contract: a client whose own start does not answer within the fallback wait attaches to a running service of the same checkout (another implementation) that answers a welcome, says so in both languages and leaves the replacement starting; a dead, foreign or silent service is never used.
 * @see ../../🚪️client/🛰️plan/🟨️.mjs */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {createServer} from "node:net";
import {tmpdir} from "node:os";
import {basename,join} from "node:path";
import {HostUnavailableErrorV1,connectHostV1,liveServicesV1,waitMessagesV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import rows from "./🔣️.json";

const platform=process.platform==="win32"?"win32":"linux",shortBase=platform==="win32"?tmpdir():"/tmp";
const privateEnvironment=(base:string):Record<string,string>=>platform==="win32"?{LOCALAPPDATA:base}:{XDG_RUNTIME_DIR:base};
const basePolicy={startFallbackMilliseconds:50,startCeilingMilliseconds:700,startTimeoutMilliseconds:700,startPollMilliseconds:20,startLivenessMilliseconds:20,startStallMilliseconds:3600000} as Record<string,number>;

for(const row of rows)test(row.name,async()=>{
 const base=mkdtempSync(join(shortBase,"older-fallback-")),environment=privateEnvironment(base),wanted=basename(base)+"-wanted",runtime=hostEndpointsV1(wanted,environment,platform);
 const progress:any[]=[],answers=new Map<string,string>(),servers:import("node:net").Server[]=[];
 try{
  mkdirSync(runtime.directory,{recursive:true,mode:0o700});
  for(const descriptor of row.descriptors){
   const endpoint=join(runtime.directory,"h-"+descriptor.tag+".sock");
   writeFileSync(join(runtime.directory,"host-"+descriptor.tag+".json"),JSON.stringify({v:1,pid:descriptor.alive?process.pid:2147483646,startedAt:(descriptor as any).startedAt??1,endpoint,implementation:descriptor.implementation,identity:{implementation:descriptor.implementation,root:descriptor.sameRoot?runtime.identity.root:"/elsewhere",state:""}}));
   answers.set(descriptor.implementation,descriptor.answers?"yes":"no");
   servers.push(await new Promise<import("node:net").Server>(done=>{const server=createServer(socket=>socket.destroy());server.listen(endpoint,()=>done(server));}));
  }
  const probe=async({implementation}:{implementation:string})=>answers.get(implementation)==="yes"?"answered":"starved";
  const result:any=await connectHostV1({implementation:wanted,environment,platform,languages:["en","de"],spawnService:async()=>({alive:()=>true}),fallback:(row as any).fallback??true,onProgress:(frame:any)=>progress.push(frame),policy:{...basePolicy,...(row as any).fallbackMilliseconds===undefined?{}:{startFallbackMilliseconds:(row as any).fallbackMilliseconds}} as never,equivalent:(row as any).equivalent===undefined?undefined:async()=>(row as any).equivalent,probe:probe as never,
   live:((input:any)=>liveServicesV1({...input,lives:(pid:number)=>pid===process.pid})) as never} as never).then(value=>value,error=>error);
  for(const server of servers)server.close();
  if(row.expected===null){expect(result).toBeInstanceOf(HostUnavailableErrorV1);return;}
  expect(String(result?.stack??result?.message??"")).toBe("");expect(result.fallback).toBe(true);expect(result.implementation).toBe(row.expected);
  result.socket.destroy();
  const said=progress.find(frame=>frame.message?.en?.includes("running graph service of generation"));
  if((row as any).equivalent===true){expect(result.equivalent).toBe(true);expect(progress.some(frame=>frame.message?.de?.includes("denselben Dienstcode"))).toBe(true);return;}
  expect(said?.message?.de).toContain("laufende Graphdienst");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the fallback texts name their fields in both languages",()=>{
 for(const language of["en","de"])expect(waitMessagesV1("fallback",{seconds:15,pid:1,generation:"abc",wanted:"def"},[language])[language]).not.toMatch(/\{\w+\}/u);
});
