/** 🤐️ Contract: a slice worker that is alive but reports nothing for the silence bound (`sliceSilence`) is diagnosed in English and German, ended and replaced, instead of waited on forever; a worker that keeps reporting is never ended, and a load whose workers stay silent every time ends as `slice-worker-failing` instead of looping.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../🧬️schema/🔣️.json `sliceSilence` */
import {expect,test} from "bun:test";
import {EventEmitter} from "node:events";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {sliceSilentV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🔕️quiet/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

delete process.env.SEMIO_HOST_CAPACITY;
const wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const until=async(condition:()=>boolean,milliseconds=5000)=>{for(const end=Date.now()+milliseconds;!condition()&&Date.now()<end;)await wait(10);return condition();};
type Fake=EventEmitter&{pid:number};

const harness=(silence:{milliseconds:number}|null)=>{
 const workers:Fake[]=[],lines:string[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,silence,watchdog:{deadMilliseconds:60,goneBoundMilliseconds:200,exitDrainBoundMilliseconds:50},graceMilliseconds:20,sampleMilliseconds:10,heartbeatMilliseconds:20,
  hostMegabytes:8192,elasticity:HOST_POLICY_V1.sliceHostElasticity,unlearnedMegabytes:0,planGuard:{...HOST_POLICY_V1.slicePlanGuard,settleWaitMilliseconds:20},
  restartPolicy:{backoffMilliseconds:[10],settleMilliseconds:100000,progressMilliseconds:1000,totalMaximum:20,sameCauseMaximum:3},
  pressure:()=>({sample:()=>({tripped:false})}),reaper:{reap:async()=>0,killNow:()=>undefined},claims:{claim:()=>undefined,release:()=>undefined},
  hostPressure:()=>"normal",wardenHold:()=>undefined,awaitCalm:async()=>0,report:(line:string)=>{lines.push(line);},
  createWorker:()=>{const fake=Object.assign(new EventEmitter(),{pid:7000+workers.length});workers.push(fake);
   return Object.assign(fake,{alive:()=>true,send:()=>true,suspend:()=>undefined,resume:()=>undefined,terminate:()=>Promise.resolve()});}} as never);
 return{pool,workers,lines};
};

test("the silence bound is reached only when the worker reported nothing for the whole bound and the bound is finite and positive",()=>{
 expect(sliceSilentV1({observedMs:0,nowMs:99,limitMilliseconds:100})).toBe(false);
 expect(sliceSilentV1({observedMs:0,nowMs:100,limitMilliseconds:100})).toBe(true);
 expect(sliceSilentV1({observedMs:0,nowMs:1e9,limitMilliseconds:Infinity})).toBe(false);
 expect(sliceSilentV1({observedMs:0,nowMs:1e9,limitMilliseconds:0})).toBe(false);
 expect(HOST_POLICY_V1.sliceSilence.milliseconds).toBeGreaterThan(HOST_POLICY_V1.planSilenceMilliseconds);
});

test("a worker alive but silent past the bound is ended, said in English and German, and replaced; workers that stay silent every time end the load as slice-worker-failing",async()=>{
 const{pool,workers,lines}=harness({milliseconds:80}),run=pool.run({root:"/silent/a"},{}),outcome=run.then(()=>"done",error=>error);
 expect(await until(()=>workers.length>=2,3000),"the silent worker is replaced").toBe(true);
 expect(lines.some(line=>line.includes("has reported nothing for")),"English").toBe(true);expect(lines.some(line=>line.includes("hat")&&line.includes("lang nichts gemeldet")),"German").toBe(true);
 const failure=await Promise.race([outcome,wait(8000).then(()=>"HUNG")]);
 expect(failure).not.toBe("HUNG");expect((failure as {code?:string}).code).toBe("slice-worker-failing");
 expect(workers.length).toBe(3);
 expect(pool.stats()).toMatchObject({active:0,queued:0});
 await pool.close();
},20000);

test("a worker that keeps reporting is never ended by the silence bound",async()=>{
 const{pool,workers}=harness({milliseconds:80}),run=pool.run({root:"/silent/b"},{});
 expect(await until(()=>workers.length===1)).toBe(true);
 const beat=setInterval(()=>workers[0]!.emit("message",{type:"progress",phase:"x",done:1,total:2}),20);
 await wait(400);clearInterval(beat);
 expect(workers.length).toBe(1);
 workers[0]!.emit("message",{type:"done",graph:{ok:true}});
 expect(await run).toEqual({graph:{ok:true}});await pool.close();
},20000);

test("without a silence bound a silent worker is waited on as before",async()=>{
 const{pool,workers}=harness(null),run=pool.run({root:"/silent/c"},{});void run.catch(()=>undefined);
 expect(await until(()=>workers.length===1)).toBe(true);await wait(300);expect(workers.length).toBe(1);
 await pool.close();
},20000);
