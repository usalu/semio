import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{graphRefusalOfV1}from"../../../../../../🪪️graph-state/🛰️exchange/🟦️.ts";
import{OWNER_POOL_POLICY_V1 as P,ownerPoolRetryDelayV1,publishOwnerPoolV1,type OwnerPoolUnitV1}from"../../🟦️.ts";
import{createOwnerPoolPublisherV1}from"../../📣️publisher/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

const unitsOf=(count:number):OwnerPoolUnitV1[]=>Array.from({length:count},(_all,index)=>({name:`owner-${String(index).padStart(4,"0")}`,kind:"k",expectedMilliseconds:400,json:{name:`owner-${index}`}}));
const publisherOf=(offer:(offers:number)=>boolean,timers:{ms:number;run:()=>void;cancelled:boolean}[],said:string[]=[])=>{
 let offers=0;
 const publisher=createOwnerPoolPublisherV1({
  workspaceRoot:"/nonexistent",environment:{SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:1",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w",SEMIO_REMOTE_CACHE_INSTANCE:"main"},identity:"id",globals:{registryDigest:"r",commandRevision:"c",late:false},
  session:()=>({}),units:()=>unitsOf(8),threshold:1,say:line=>said.push(line),now:()=>0,
  schedule:(run,ms)=>{const timer={ms,run,cancelled:false};timers.push(timer);return()=>{timer.cancelled=true;};},
  publish:input=>{
   if(offer(++offers))return Promise.resolve(true);
   return publishOwnerPoolV1({...input,client:{...input.client,putResult:async()=>({stored:false,refusal:graphRefusalOfV1(507)})}});
  },
 });
 return {publisher,offers:()=>offers};
};

test("the retry delay doubles from the declared base to the declared maximum, as an independent oracle computes it",()=>{
 expect(P.faultRetryMilliseconds).toBe(fixture.baseMilliseconds);expect(P.faultRetryMaximumMilliseconds).toBe(fixture.maximumMilliseconds);
 const db=new Database(":memory:");
 try{
  for(const row of fixture.delays){
   const oracle=db.query("select case when ?1<=0 then 0 else min(?2,?3*(1<<min(?1-1,16))) end delay").get(row.failures,fixture.maximumMilliseconds,fixture.baseMilliseconds) as {delay:number};
   expect(oracle.delay).toBe(row.delay);
   expect(ownerPoolRetryDelayV1(row.failures)).toBe(row.delay);
  }
 }finally{db.close();}
});

test("a transient refusal arms a timer that offers the wave again after growing delays and stops at the first success",async()=>{
 const timers:{ms:number;run:()=>void;cancelled:boolean}[]=[],{publisher,offers}=publisherOf(count=>count>=4,timers);
 publisher.announce(8);expect(await publisher.published()).toBe(false);
 expect(timers.map(timer=>timer.ms)).toEqual([30000]);
 for(const expected of[60000,120000]){
  timers.at(-1)!.run();expect(await publisher.published()).toBe(false);
  expect(timers.at(-1)!.ms).toBe(expected);
 }
 expect(offers()).toBe(3);
 timers.at(-1)!.run();expect(await publisher.published()).toBe(true);
 expect(offers()).toBe(4);expect(timers.length,"a stored wave arms nothing").toBe(3);
});

test("a retry timer that fires after the read finished offers nothing, and finishing cancels it",async()=>{
 const timers:{ms:number;run:()=>void;cancelled:boolean}[]=[],{publisher,offers}=publisherOf(()=>false,timers);
 publisher.announce(8);expect(await publisher.published()).toBe(false);
 publisher.finish({owners:8,seconds:1,consumedByHost:{}});
 expect(timers[0]!.cancelled).toBe(true);timers[0]!.run();await publisher.published();expect(offers()).toBe(1);
});

test("a refusal is retried by the timer although no learn or miss event arrives (a blocked event loop), with no second offer in flight",async()=>{
 const timers:{ms:number;run:()=>void;cancelled:boolean}[]=[],{publisher,offers}=publisherOf(count=>count>=2,timers);
 publisher.announce(8);await publisher.published();
 timers[0]!.run();timers[0]!.run();expect(await publisher.published()).toBe(true);
 expect(offers(),"the second firing finds the first offer in flight").toBe(2);
});
