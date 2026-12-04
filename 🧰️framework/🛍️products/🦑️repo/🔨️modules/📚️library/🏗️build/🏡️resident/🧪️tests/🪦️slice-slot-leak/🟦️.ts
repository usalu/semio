/** 🪦️ Contract: the slot of a slice worker is derived from a live process. A worker whose process is gone without an exit event (killed by the memory warden with SIGKILL, crashed, or killed while the pool hands over) frees its slot within the watchdog bound, says so in English and German, and its load is queued once more with what it had measured; the queue behind it proceeds; a run-alone load with no other load running starts at once and a killed alone worker is replaced without blocking the pool.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../🧬️schema/🔣️.json `sliceWatchdog` */
import {expect,test} from "bun:test";
import {EventEmitter} from "node:events";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {HOST_POLICY_V1,renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};

delete process.env.SEMIO_HOST_CAPACITY;
const MiB=1048576,wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const until=async(condition:()=>boolean,milliseconds=5000)=>{for(const end=Date.now()+milliseconds;!condition()&&Date.now()<end;)await wait(10);return condition();};
type Fake=EventEmitter&{dead:boolean;pid:number;done:boolean};
type Ask={megabytes:number;minimumMegabytes?:number};

const harness=(options:{maximum:number;alone?:typeof fixture.alone}) => {
 const workers:Fake[]=[],lines:string[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:options.maximum,watchdog:fixture.watchdog,graceMilliseconds:20,sampleMilliseconds:10,heartbeatMilliseconds:20,
  hostMegabytes:options.alone?.hostMegabytes??8192,elasticity:HOST_POLICY_V1.sliceHostElasticity,unlearnedMegabytes:options.alone===undefined?0:2048,planGuard:{...HOST_POLICY_V1.slicePlanGuard,settleWaitMilliseconds:20},
  restartPolicy:{backoffMilliseconds:[10],settleMilliseconds:100000,progressMilliseconds:1000,totalMaximum:20,sameCauseMaximum:5},
  pressure:()=>({sample:()=>({tripped:false})}),reaper:{reap:async()=>0,killNow:()=>undefined},claims:{claim:()=>undefined,release:()=>undefined},
  hostPressure:()=>"normal",wardenHold:()=>undefined,awaitCalm:async()=>0,report:(line:string)=>{lines.push(line);},
  ...options.alone===undefined?{}:{
   growth:{...HOST_POLICY_V1.sliceGrantGrowth,maximum:0},
   headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),observe:async()=>options.alone!.footprint,
   reserve:async(ask:Ask)=>{if((ask.minimumMegabytes??0)>options.alone!.capMegabytes)throw new Error("the broker can give at most "+options.alone!.capMegabytes+" MB");return{megabytes:Math.min(ask.megabytes,options.alone!.capMegabytes),attach:()=>undefined,grow:async()=>{throw new Error("the broker has no more");},release:()=>undefined};},
  },
  createWorker:()=>{const fake=Object.assign(new EventEmitter(),{dead:false,done:false,pid:fixture.messages.pid+workers.length});workers.push(fake);
   return Object.assign(fake,{alive:()=>!fake.dead,send:(message:{type:string})=>{if(message.type==="settle")queueMicrotask(()=>fake.emit("message",{type:"settled"}));return true;},suspend:()=>undefined,resume:()=>undefined,terminate:()=>new Promise<void>(()=>undefined)});}} as never);
 return{pool,workers,lines};
};

const finishAll=(workers:Fake[],stop:()=>boolean)=>(async()=>{while(!stop()){for(const worker of workers)if(!worker.dead&&!worker.done){worker.done=true;worker.emit("message",{type:"done",graph:{ok:true}});}await wait(10);}})();

for(const scenario of fixture.scenarios)test(scenario.id,async()=>{
 const{pool,workers,lines}=harness({maximum:scenario.maximum}),handing=new Error("next generation"),[first,second]=scenario.roots.map(root=>pool.run({root},{}));
 const settled=[first,second].map(run=>run!.then(()=>"done",error=>error));
 expect(await until(()=>workers.length===1),"the first worker started").toBe(true);
 await wait(30);expect(pool.stats()).toMatchObject({active:1,queued:1});
 if(scenario.handover)pool.handover(handing);
 workers[0]!.dead=true;
 expect(await until(()=>scenario.handover?pool.stats().active===0:workers.length>1,3000),"the dead worker does not hold its slot").toBe(true);
 expect(lines.some(line=>line.includes("is gone without a word")),"English").toBe(true);expect(lines.some(line=>line.includes("grußlos verschwunden")),"German").toBe(true);
 let ended=false;const completing=scenario.handover?Promise.resolve():finishAll(workers,()=>ended);
 const outcomes=await Promise.race([Promise.all(settled),wait(8000).then(()=>"HUNG")]);ended=true;await completing;
 expect(outcomes).not.toBe("HUNG");
 if(scenario.handover)expect(outcomes).toEqual([handing,handing]);else expect(outcomes).toEqual(["done","done"]);
 expect(workers.length).toBe(scenario.started);
 expect(pool.stats()).toMatchObject({active:0,queued:0});expect(pool.busy()).toBe(0);
 await pool.close();
},20000);

test("the watchdog line is the same in English and German as the schema says",()=>{
 const text=renderBothV1("host-slice-worker-lost",{pid:fixture.messages.pid,seconds:fixture.messages.seconds})!;
 expect(text.en).toBe(fixture.messages.en);expect(text.de).toBe(fixture.messages.de);
 expect(HOST_POLICY_V1.sliceWatchdog.deadMilliseconds).toBeGreaterThan(0);
});

test("a run-alone load with no other load running starts at once and a killed alone worker neither blocks the pool nor the load waiting behind it",async()=>{
 const{pool,workers,lines}=harness({maximum:2,alone:fixture.alone}),[rootA,rootB]=fixture.alone.roots,controller=new AbortController(),run=pool.run({root:rootA!},{});
 expect(await until(()=>lines.some(line=>line.includes("runs alone now"))),"it decided to run alone").toBe(true);
 const decided=Date.now();expect(await until(()=>workers.length>=2,1000),"the alone worker starts at once, no other load runs").toBe(true);expect(Date.now()-decided).toBeLessThan(1000);
 const waiting=pool.run({root:rootB!},{signal:controller.signal});void waiting.catch(()=>undefined);
 await wait(100);const before=workers.length;workers.at(-1)!.dead=true;
 expect(await until(()=>workers.length===before+1,3000),"the killed alone worker is replaced").toBe(true);
 await wait(150);expect(workers.length,"the load behind still waits for the alone load").toBe(before+1);
 const replacement=workers.at(-1)!;replacement.done=true;replacement.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});
 expect(await until(()=>workers.length>before+1,3000),"the waiting load starts once the alone load ended").toBe(true);
 controller.abort(new Error("done"));await waiting.catch(()=>undefined);await pool.close();
},30000);
