import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {EventEmitter} from "node:events";
import policy from "./🔁️readiness.json";
import {runProcessReadinessLoopV1,processReadinessEnvironmentV1} from "./🔁️readiness.ts";
import {runOwnedProcessReadinessV1} from "./🔁️launcher.ts";

test("the fixed one-shot command and sanitized environment match the schema",()=>{
 const db=new Database(":memory:");try{const row=db.query("select json_extract(?1,'$.arguments[0]')='./📜️script.ts' and json_extract(?1,'$.arguments[1]')='dev' and json_extract(?1,'$.arguments[2]')='process-matrix' and json_extract(?1,'$.arguments[3]')='--publish-worker-readiness' and json_array_length(json_extract(?1,'$.arguments'))=4 as ok").get(JSON.stringify(policy)) as {ok:number};expect(row.ok).toBe(1);}finally{db.close();}
 const env=processReadinessEnvironmentV1({PATH:"/bin",SEMIO_SCRIPT_PROCESS_INVOCATION:"old",SEMIO_SCRIPT_CAPABILITIES:"old",SEMIO_BUILD_MODE:"prototype"});expect(env.PATH).toBe("/bin");expect(env.SEMIO_SCRIPT_PROCESS_INVOCATION).toBeUndefined();expect(env.SEMIO_SCRIPT_CAPABILITIES).toBeUndefined();expect(env.SEMIO_BUILD_MODE).toBeUndefined();expect(env.SEMIO_REPO_SELF_REINSTALL).toBe("off");
});

test("only idle ready workers publish, with refusal cooldown and no overlapping probes",async()=>{
 const stop=new AbortController(),delays:number[]=[],events:string[]=[],states=[false,true,true,true];let active=0,peak=0;
 await runProcessReadinessLoopV1({signal:stop.signal,ready:async()=>states.shift()??true,busy:()=>events.length===0,run:async()=>{active++;peak=Math.max(peak,active);events.push("run");active--;return events.length>1;},wait:async ms=>{delays.push(ms);if(delays.length===1)events.push("idle");if(delays.length===4)stop.abort();}});
 expect(peak).toBe(1);expect(events).toEqual(["idle","run","run"]);expect(delays).toEqual([policy.idleDelayMilliseconds,policy.idleDelayMilliseconds,policy.successDelayMilliseconds,policy.successDelayMilliseconds]);
});

test("failed work cools down and cancellation prevents another launch",async()=>{
 const stop=new AbortController(),delays:number[]=[];let calls=0;
 await runProcessReadinessLoopV1({signal:stop.signal,ready:async()=>true,busy:()=>false,run:async()=>{calls++;return false;},wait:async ms=>{delays.push(ms);stop.abort();}});
 expect(calls).toBe(1);expect(delays).toEqual([policy.failureDelayMilliseconds]);
});

test("cancellation terminates only the issued child and waits for its close",async()=>{
 const child=new EventEmitter(),stop=new AbortController();let terminated=0,settled=false,argv:readonly string[]=[];
 const run=runOwnedProcessReadinessV1({repo:"/verified/repo",root:"/workspace",environment:{},signal:stop.signal},{spawn:((_path:string,args:readonly string[])=>{argv=args;return child;}) as never,terminate:async issued=>{expect(issued).toBe(child as never);terminated++;}}).then(value=>{settled=true;return value;});
 expect(argv).toEqual(policy.arguments);stop.abort();await Promise.resolve();expect(terminated).toBe(1);expect(settled).toBe(false);child.emit("close",null);expect(await run).toBe(false);
});
