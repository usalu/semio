/** 🪦️ Contract: a running grant belongs to a live holder process. The broker records the pid and the start time of the scheduler of every admitted unit and revokes the grant of a holder that is gone (ended, or its pid reused by another process), so a leaked booking never blocks the units queued behind it (the deadlock of 2026-12-09: 4281 MB held for a compiler that no longer existed).
 * @see ../../🟦️.ts (`startAdmissionBrokerV1`, `processHolderV1`, `Policy.bounds.holderCheckMilliseconds`) */
import {spawn} from "node:child_process";
import {createConnection} from "node:net";
import {expect,test} from "bun:test";
import {processHolderV1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};
const unit=(crate:string,pid:number):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid});
const history=(units:Readonly<Record<string,number>>)=>new Map<string,readonly UnitObservationV1[]>(Object.entries(units).map(([crate,peak])=>{
 const key=unitKeyV1(unit(crate,1),pass.profile);
 return [key,[{v:1,key,peakRssBytes:peak*MiB,peakChargedBytes:peak*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]];
}));
const connect=(endpoint:string,request:Record<string,unknown>)=>{
 const socket=createConnection(endpoint),replies:Record<string,unknown>[]=[];let partial="",closed=false;
 socket.on("error",()=>undefined);
 socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
 socket.on("close",()=>{closed=true;});
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){replies.push(JSON.parse(partial.slice(0,next)));partial=partial.slice(next+1);}});
 return {socket,replies,closed:()=>closed};
};
const eventually=async(check:()=>boolean,limit=6000)=>{const started=Date.now();while(!check()&&Date.now()-started<limit)await new Promise(done=>setTimeout(done,10));return check();};
const admitted=(client:ReturnType<typeof connect>)=>client.replies.some(reply=>reply.admitted===true);

test("a running grant whose holder process is gone is revoked and the unit queued behind it runs; a reused pid is gone too; a holder that could never be read is never revoked",async()=>{
 const lines:string[]=[],tokens=new Map<number,string|null|undefined>([[4242,"start-a"],[4343,"start-b"],[4444,undefined]]);
 const broker=await startAdmissionBrokerV1({physicalBytes:1024*MiB,reserveBytes:0,history:history({ghost:600,reused:600,unread:600,next:600}),available:()=>undefined,warden:()=>"calm",cancels:()=>[],holder:pid=>tokens.get(pid),log:line=>lines.push(line),waits:{publishMilliseconds:20,progressMilliseconds:60000},bounds:{heartbeatMilliseconds:60000,runningSilenceMilliseconds:600000,holderCheckMilliseconds:40}});
 broker.registerPass(pass);
 const ghost=connect(broker.endpoint,unit("ghost",4242));
 try{
  expect(await eventually(()=>admitted(ghost))).toBe(true);
  const next=connect(broker.endpoint,unit("next",4545));
  expect(await eventually(()=>broker.stats().waiting===1)).toBe(true);
  await new Promise(done=>setTimeout(done,200));
  expect(admitted(next)).toBe(false);
  tokens.set(4242,null);
  expect(await eventually(()=>admitted(next))).toBe(true);
  expect(await eventually(()=>ghost.closed())).toBe(true);
  expect(broker.stats()).toMatchObject({running:1,waiting:0});
  expect(lines.some(line=>line.includes("unit ghost: its process 4242 is gone")&&line.includes(" / Einheit ghost: ihr Prozess 4242"))).toBe(true);
  next.socket.destroy();
  expect(await eventually(()=>broker.stats().running===0)).toBe(true);
  const reused=connect(broker.endpoint,unit("reused",4343));
  expect(await eventually(()=>admitted(reused))).toBe(true);
  tokens.set(4343,"start-c");
  expect(await eventually(()=>reused.closed())).toBe(true);
  expect(await eventually(()=>broker.stats().running===0)).toBe(true);
  const unread=connect(broker.endpoint,unit("unread",4444));
  expect(await eventually(()=>admitted(unread))).toBe(true);
  await new Promise(done=>setTimeout(done,300));
  expect(unread.closed()).toBe(false);expect(broker.stats().running).toBe(1);
  unread.socket.destroy();
 }finally{ghost.socket.destroy();await broker.close();}
});

test("a holder token names a live process and tells it from a dead one",async()=>{
 expect(processHolderV1(process.pid)).toEqual(expect.any(String));
 expect(processHolderV1(process.pid)).toBe(processHolderV1(process.pid));
 const child=spawn(process.execPath,["-e","setTimeout(()=>{},30000)"],{stdio:"ignore"});
 try{
  const token=processHolderV1(child.pid!);
  expect(token).toEqual(expect.any(String));
  expect(token).not.toBe(processHolderV1(process.pid));
  child.kill("SIGKILL");
  await new Promise(done=>child.once("close",done));
  expect(processHolderV1(child.pid!)).toBeNull();
 }finally{child.kill("SIGKILL");}
});
