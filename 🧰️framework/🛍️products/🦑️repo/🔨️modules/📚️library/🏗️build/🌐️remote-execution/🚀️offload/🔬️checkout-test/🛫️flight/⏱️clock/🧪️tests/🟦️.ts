import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import vectors from "../🧪️vectors.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import{createPromotionWatchV1,type PromotionExpiryV1}from"../🟦️.ts";
import{CHECKOUT_SERVES_POLICY_V1,type CheckoutServesWaitingV1}from"../../../🍽️serves/🟦️.ts";
import{createImplementationFlightV1}from"../../🟦️.ts";
import{checkoutServesV1}from"../../../🍽️serves/🟦️.ts";
import{publicationDeferredTextV1}from"../../../../../../🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{admissionWaitRelayEnvironmentV1,beginAdmissionWaitV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import{formatHostWardenHoldV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import{formatHostCapacityV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";

/** ⏱️ Contract: building and waiting for memory have their own limits on an injected clock, equal in the vectors and an independent Python model; the records and lines of the real producers are recognised.
 * @see ../🧬️schema/🔣️.json */
const here=join(import.meta.dir,".."),serves=join(here,"..","..","🍽️serves","🧬️schema","🔣️.json");
const memoryLine=new RegExp(CHECKOUT_SERVES_POLICY_V1.memoryLinePattern,"u");

const clock=()=>{
 let now=0;const timers=new Set<{at:number;run:()=>void}>();
 const advance=(to:number)=>{for(;;){const due=[...timers].filter(timer=>timer.at<=to).sort((a,b)=>a.at-b.at)[0];if(due===undefined)break;timers.delete(due);now=due.at;due.run();}now=to;};
 return{advance,now:()=>now,after:(milliseconds:number,run:()=>void)=>{const timer={at:now+milliseconds,run};timers.add(timer);return()=>{timers.delete(timer);};}};
};

test("every case of the clocks equals the vectors and the Python model",()=>{
 expect(validateJsonSchemaSubset(schema,vectors)).toEqual([]);
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧪️vectors.json"),serves],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as unknown[];
 vectors.cases.forEach((row,index)=>{
  const virtual=clock();let expired:PromotionExpiryV1|null=null,expiredAtMs:number|null=null;
  const watch=createPromotionWatchV1({limits:vectors.limits,memoryLine,now:virtual.now,after:virtual.after,expire:by=>{expired=by;expiredAtMs=virtual.now();}});
  for(const event of row.events){virtual.advance(event.atMs);watch.feed(event.line+"\n");}
  virtual.advance(row.endMs);watch.close();
  const{buildMilliseconds,waitMilliseconds,waiting,line}=watch.clock(),got={expired,expiredAtMs,buildMilliseconds,waitMilliseconds,waiting,line};
  expect(got,row.name).toEqual(row.want as typeof got);
  expect(oracle[index],row.name).toEqual(got);
 });
});

test("a wait is told as it starts, with its line, and no longer once the build goes on, however the text is cut into pieces",()=>{
 const virtual=clock(),told:(CheckoutServesWaitingV1|undefined)[]=[];
 const watch=createPromotionWatchV1({limits:vectors.limits,memoryLine,now:virtual.now,after:virtual.after,expire:()=>{},waiting:value=>told.push(value)});
 const[open,line,close]=[vectors.cases[2]!.events[0]!.line,vectors.cases[2]!.events[1]!.line,vectors.cases[2]!.events[2]!.line],text=`${open}\n${line}\n`;
 virtual.advance(1000);watch.feed(text.slice(0,7));watch.feed(text.slice(7));
 virtual.advance(5000);watch.feed(close+"\n");watch.close();
 expect(told).toEqual([{atMs:1000,waitedMs:0,line:""},{atMs:1000,waitedMs:0,line},undefined]);
});

test("the records of a real admission wait and the lines of the real guard and gate are recognised",()=>{
 const rows:string[]=[],write=process.stderr.write,key=Object.keys(admissionWaitRelayEnvironmentV1({}))[0]!,before=process.env[key];
 process.stderr.write=((text:string)=>{rows.push(text);return true;}) as typeof process.stderr.write;
 try{Object.assign(process.env,admissionWaitRelayEnvironmentV1({}));beginAdmissionWaitV1()();}
 finally{process.stderr.write=write;if(before===undefined)delete process.env[key];else process.env[key]=before;}
 const virtual=clock(),watch=createPromotionWatchV1({limits:vectors.limits,memoryLine,now:virtual.now,after:virtual.after,expire:()=>{}});
 watch.feed(rows[0]!);expect(watch.clock().waiting).toBe(true);
 watch.feed(rows[1]!);expect(watch.clock().waiting).toBe(false);watch.close();
 for(const language of["en","de"]as const){
  expect(formatHostWardenHoldV1(language,"command",{level:"guard",trigger:"pressure",host:{availableMegabytes:3265,swapUsedMegabytes:4434,compressedMegabytes:7147}} as Parameters<typeof formatHostWardenHoldV1>[2])).toMatch(memoryLine);
  expect(formatHostCapacityV1(language,"waiting",{seconds:30,operation:"command",reason:"memory",need:2048,spare:10,available:100,held:0,taken:0,lane:"",charge:"",floor:4096,budget:"",short:"",active:1,queued:1})).toMatch(memoryLine);
 }
 expect(publicationDeferredTextV1(1024,300)).toMatch(new RegExp(CHECKOUT_SERVES_POLICY_V1.deferredPattern,"u"));
});

test("a flight tells the wait of its promotion and a run memory ended is retried without a failure attempt",async()=>{
 let tell:(value:CheckoutServesWaitingV1|undefined)=>void=()=>{},end:()=>void=()=>{},runs=0;
 const memory={seconds:1200,line:"[warden] command waits (available 3265 MB)"};
 const flight=createImplementationFlightV1({now:()=>5000,prove:async()=>({exact:false,reason:"source",detail:"a.ts"}),promote:(_signal,waiting)=>{runs++;tell=waiting;return new Promise(accept=>{end=()=>accept({ready:false,detail:"waited",memory});});}});
 const signal=new AbortController().signal,first=flight.promote("c1",signal);
 await Bun.sleep(0);
 tell({atMs:5000,waitedMs:2000,line:memory.line});
 expect(checkoutServesV1({implementation:flight.observe("c1")!,previous:null,readiness:null,job:null,nowMs:8000})).toMatchObject({reason:"waiting-memory",en:`not serving until promoted: waits for memory, 5 s so far (${memory.line})`});
 tell(undefined);
 expect(flight.observe("c1")).toEqual({state:"promoting",sinceMs:5000});
 end();await first;
 expect(flight.observe("c1")).toEqual({state:"failed",atMs:5000,detail:"waited",memory});
 void flight.promote("c1",signal);await Bun.sleep(0);
 expect(runs).toBe(2);end();
});
