/** 🪦️ Contract: a graph service whose start failed is ended by the client that started it, whatever ended the wait (timeout, lost, abort): left alone it kept its place in the queue of the capacity gate for hours (a 5600 MB graph plan at the head of the line). The service another client is already starting is never ended by a client that only waits for it. `abandonServiceV1` asks first (SIGTERM, the service drops its own leases) and kills after the grace.
 * @see ../../🚪️client/🛰️plan/🟨️.mjs `connectHostV1`
 * @see ../../🏗️composition/🌐️host/🟨️.mjs `abandonServiceV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,join} from "node:path";
import {HostUnavailableErrorV1,connectHostV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {abandonServiceV1} from "../../🏗️composition/🌐️host/🟨️.mjs";

const platform=process.platform==="win32"?"win32":"linux",shortBase=platform==="win32"?tmpdir():"/tmp",bases:string[]=[];
afterAll(()=>{for(const base of bases)rmSync(base,{recursive:true,force:true});});
const scene=()=>{const base=mkdtempSync(join(shortBase,"abandoned-start-"));bases.push(base);return{base,environment:(platform==="win32"?{LOCALAPPDATA:base}:{XDG_RUNTIME_DIR:base}) as Record<string,string>,implementation:basename(base)+"-code"};};
const quick={startCeilingMilliseconds:200,startTimeoutMilliseconds:200,startPollMilliseconds:20,startLivenessMilliseconds:20,startStallMilliseconds:3600000};

test("a service that never answers within the bound is abandoned by the client that started it",async()=>{
 const {environment,implementation}=scene();let abandoned=0;
 const failure:any=await connectHostV1({implementation,environment,platform,spawnService:async()=>({alive:()=>true,abandon:()=>{abandoned++;}}),policy:quick}).then(()=>undefined,error=>error);
 expect(failure).toBeInstanceOf(HostUnavailableErrorV1);expect(failure.reason).toBe("timeout");
 expect(abandoned).toBe(1);
});

test("a service that is lost while it starts is abandoned too, so nothing of it stays registered",async()=>{
 const {environment,implementation}=scene();let abandoned=0;
 const failure:any=await connectHostV1({implementation,environment,platform,spawnService:async()=>({alive:()=>false,abandon:()=>{abandoned++;}}),policy:quick}).then(()=>undefined,error=>error);
 expect(failure.reason).toBe("lost");expect(abandoned).toBe(1);
});

test("an aborted wait abandons the service it started",async()=>{
 const {environment,implementation}=scene(),controller=new AbortController();let abandoned=0;
 const waiting=connectHostV1({implementation,environment,platform,signal:controller.signal,spawnService:async()=>({alive:()=>true,abandon:()=>{abandoned++;}}),policy:{...quick,startCeilingMilliseconds:60000,startTimeoutMilliseconds:60000}}).then(()=>undefined,error=>error);
 setTimeout(()=>controller.abort(),150);
 await waiting;expect(abandoned).toBe(1);
});

test("a handle without an abandon seam still fails the same way",async()=>{
 const {environment,implementation}=scene();
 const failure:any=await connectHostV1({implementation,environment,platform,spawnService:async()=>({alive:()=>false}),policy:quick}).then(()=>undefined,error=>error);
 expect(failure.reason).toBe("lost");
});

test("the service is asked to end first and killed only when it outlives the grace",()=>{
 const signals:string[]=[];let alive=true,polls=0;
 expect(abandonServiceV1(41,{kill:(_pid:number,signal:string)=>{signals.push(signal);if(signal==="SIGTERM"&&polls>=0)alive=false;},lives:()=>alive,graceMilliseconds:200,sleep:()=>{polls++;}})).toBe(true);
 expect(signals).toEqual(["SIGTERM"]);
 signals.length=0;alive=true;polls=0;
 abandonServiceV1(42,{kill:(_pid:number,signal:string)=>{signals.push(signal);if(signal==="SIGKILL")alive=false;},lives:()=>alive,graceMilliseconds:200,sleep:()=>{polls++;}});
 expect(signals).toEqual(["SIGTERM","SIGKILL"]);expect(polls).toBe(4);
 expect(abandonServiceV1(43,{kill:()=>{throw Object.assign(Error("gone"),{code:"ESRCH"});},lives:()=>false})).toBe(false);
});
