import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createRemoteCacheAdmissionV1,remoteCacheAdmissionLimitsV1,REMOTE_CACHE_ADMISSION_POLICY_V1,type RemoteCacheAdmissionV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};
import offload from "../../../../🌐️remote-execution/🚀️offload/🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),policy=REMOTE_CACHE_ADMISSION_POLICY_V1;
type EventV1={at:number;op:string;id?:string;peer?:string;bulk?:boolean;write?:boolean;status?:boolean;priority?:"foreground"|"background"};
type ScenarioV1={name:string;ceiling:number;random?:number[];policy?:Record<string,number>;events:EventV1[]};
type RowV1=Record<string,unknown>;

const settle=():Promise<void>=>new Promise(done=>setImmediate(done));

async function play(scenario:ScenarioV1):Promise<RowV1[]>{
 let now=0,drawn=0;const timers:{due:number;run:()=>void;live:boolean}[]=[],rows:RowV1[]=[],held=new Map<string,Extract<RemoteCacheAdmissionV1,{admitted:true}>>(),random=scenario.random??[];
 const admission=createRemoteCacheAdmissionV1({ceiling:scenario.ceiling,policy:{...policy,...scenario.policy},now:()=>now,random:()=>random.length===0?0:random[drawn++%random.length]!,timer:(milliseconds,run)=>{const row={due:now+milliseconds,run,live:true};timers.push(row);return ()=>{row.live=false;};}});
 const advance=async(to:number):Promise<void>=>{for(;;){const next=timers.filter(row=>row.live&&row.due<=to).sort((left,right)=>left.due-right.due)[0];if(next===undefined)break;next.live=false;now=next.due;next.run();await settle();}now=to;};
 for(const event of scenario.events){
  await advance(event.at);
  if(event.op==="release"){held.get(event.id!)?.release();await settle();}
  else if(event.op==="enter"){void admission.enter({peer:event.peer??"",bulk:event.bulk===true,write:event.write===true,status:event.status===true,...event.priority===undefined?{}:{priority:event.priority}}).then(answer=>{if(answer.admitted){held.set(event.id!,answer);rows.push({id:event.id,at:now,admitted:true,waited:answer.waitedMilliseconds});}else rows.push({id:event.id,at:now,admitted:false,reason:answer.reason,retryAfterSeconds:answer.retryAfterSeconds});});await settle();}
 }
 return rows;
}

test("the admission answers every scenario of the vectors as the vectors say",async()=>{
 for(const scenario of vectors.scenarios)expect({name:scenario.name,rows:await play(scenario as ScenarioV1)}).toEqual({name:scenario.name,rows:scenario.expected});
});

test.skipIf(!python)("the admission equals an independent Python model on the vectors and on 150 seeded scenarios",async()=>{
 let seed=20261206;const next=()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
 const scenarios:ScenarioV1[]=[...vectors.scenarios as ScenarioV1[]];
 for(let count=0;count<150;count++){
  const ceiling=1+Math.floor(next()*24),events:EventV1[]=[],open:string[]=[];let at=0,serial=0;
  for(let step=0;step<60;step++){
   at+=Math.floor(next()*900);
   if(open.length>0&&next()<0.4){const index=Math.floor(next()*open.length);events.push({at,op:"release",id:open.splice(index,1)[0]!});}
   else{const id="r"+serial++;open.push(id);events.push({at,op:"enter",id,peer:"p"+Math.floor(next()*5),bulk:next()<0.3,write:next()<0.5,status:next()<0.05,priority:next()<0.4?"background":"foreground"});}
  }
  events.push({at:at+5000,op:"advance"});
  scenarios.push({name:"seeded "+count,ceiling,random:Array.from({length:7},next),events});
 }
 const answer=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({policy,scenarios:scenarios.map(({name,ceiling,random,events,policy:own})=>({name,ceiling,random,events,...own===undefined?{}:{policy:own}}))})),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 const model=JSON.parse(new TextDecoder().decode(answer.stdout)).results as RowV1[][];
 for(const [index,scenario] of scenarios.entries()){const own=await play(scenario);expect({name:scenario.name,rows:own}).toEqual({name:scenario.name,rows:model[index]});}
});

test("the limits follow the ceiling: a peer holds a quarter but at least eight (enforced from three quarters of the ceiling running), bulk 40 %, writes 75 % of slots and queue, the queue three times the ceiling",()=>{
 expect(remoteCacheAdmissionLimitsV1(614)).toEqual({peer:154,peerContention:461,bulk:245,background:307,queue:1842,write:460,writeQueue:1381});
 expect(remoteCacheAdmissionLimitsV1(16)).toEqual({peer:8,peerContention:12,bulk:6,background:8,queue:48,write:12,writeQueue:36});
 expect(remoteCacheAdmissionLimitsV1(1)).toEqual({peer:1,peerContention:1,bulk:1,background:1,queue:3,write:1,writeQueue:2});
});

test("a crowd refused together comes back spread over the retry-after span (one and two seconds), never all in the same second, and the span never exceeds what the offload client honours",async()=>{
 const admission=createRemoteCacheAdmissionV1({ceiling:1,policy:{...policy,queuePercentOfCeiling:1,waitMilliseconds:1}});
 const first=await admission.enter({peer:"a",bulk:false}),second=admission.enter({peer:"b",bulk:false});
 expect(first.admitted).toBe(true);
 const refused=await Promise.all(Array.from({length:400},(_,index)=>admission.enter({peer:"c"+index,bulk:false})));
 const seconds=new Set(refused.flatMap(answer=>answer.admitted?[]:[answer.retryAfterSeconds]));
 expect([...seconds].sort()).toEqual([1,2]);
 expect(Math.min(...seconds)).toBeGreaterThanOrEqual(policy.retryAfterMinSeconds);
 expect(Math.max(...seconds)).toBeLessThanOrEqual(policy.retryAfterMaxSeconds);
 expect(policy.retryAfterMaxSeconds*1000).toBeLessThanOrEqual(offload.policy.limits.contentRetryAfterCapMilliseconds);
 await second;
 if(first.admitted)first.release();
});

test("the class is read from the header x-semio-priority, and a refused background request names its reason in English and German",async()=>{
 expect(policy.priorityHeader).toBe("x-semio-priority");
 const admission=createRemoteCacheAdmissionV1({ceiling:2,policy:{...policy,backgroundPercentOfCeiling:50,queuePercentOfCeiling:1,waitMilliseconds:1},random:()=>0});
 const foreground=await admission.enter({peer:"a",bulk:false}),background=await admission.enter({peer:"b",bulk:false,priority:"background"});
 const refused=await admission.enter({peer:"c",bulk:false,priority:"background"});
 expect(refused.admitted).toBe(false);
 if(!refused.admitted){expect(refused.reason).toBe("ceiling");}
 if(foreground.admitted)foreground.release();
 const third=await admission.enter({peer:"d",bulk:false,priority:"background"}),fourth=await admission.enter({peer:"e",bulk:false,priority:"background"});
 expect(third.admitted).toBe(true);expect(fourth.admitted).toBe(false);
 if(background.admitted)background.release();if(third.admitted)third.release();
 const held=[await admission.enter({peer:"f",bulk:false}),await admission.enter({peer:"g",bulk:false,priority:"background"})];
 const over=await admission.enter({peer:"h",bulk:false,priority:"background"});
 expect(over.admitted).toBe(false);
 if(!over.admitted){expect(over.reason).toBe("ceiling");}
 const wide=createRemoteCacheAdmissionV1({ceiling:4,policy:{...policy,backgroundPercentOfCeiling:25,queuePercentOfCeiling:1,waitMilliseconds:1},random:()=>0}),mixed=[await wide.enter({peer:"a",bulk:false}),await wide.enter({peer:"b",bulk:false,priority:"background"})];
 const capped=await wide.enter({peer:"c",bulk:false,priority:"background"});
 expect(mixed.every(row=>row.admitted)).toBe(true);expect(capped.admitted).toBe(false);
 if(!capped.admitted){expect(capped.reason).toBe("background");expect(capped.text.en).toContain("background");expect(capped.text.de).toContain("Hintergrund");}
 for(const row of held)if(row.admitted)row.release();
});

test("a refusal names its reason in English and German",async()=>{
 const admission=createRemoteCacheAdmissionV1({ceiling:1,policy:{...policy,queuePercentOfCeiling:1,waitMilliseconds:1},random:()=>0});
 await admission.enter({peer:"a",bulk:false});void admission.enter({peer:"b",bulk:false});
 const answer=await admission.enter({peer:"c",bulk:false});
 expect(answer.admitted).toBe(false);
 if(!answer.admitted){expect(answer.reason).toBe("queue");expect(answer.text.en).toContain("queue");expect(answer.text.de).toContain("Warteschlange");expect(answer.retryAfterSeconds).toBe(policy.retryAfterMinSeconds+0);}
});
