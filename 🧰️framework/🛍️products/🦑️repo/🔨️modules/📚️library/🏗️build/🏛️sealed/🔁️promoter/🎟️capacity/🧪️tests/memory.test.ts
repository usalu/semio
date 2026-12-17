import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{promotionMemoryGuardV1}from"../🛡️memory.ts";
import fixture from"./memory.json"with{type:"json"};

test("only fresh owned footprint and moving memory cancel a publication",()=>{
 using db=new Database(":memory:");for(const row of fixture.cases){let tick:(()=>void)|undefined,closed=0;const now=100000,state={atMs:row.fresh?now:0,level:row.level,host:{totalMegabytes:16000,availableMegabytes:8000,pressure:"normal",swapUsedMegabytes:0,swapFreeMegabytes:4000,swapVolumeFreeMegabytes:40000,swapOutMegabytesPerSecond:0,compressedMegabytes:2000,compressedGrowthMegabytesPerMinute:row.growth}};
  const guard=promotionMemoryGuardV1(new AbortController().signal,{id:"own",pid:42,grant:()=>({id:"own",pid:row.owned?42:99,reservedMegabytes:2048,retainReservation:true}),footprint:()=>row.memory*1048576,warden:()=>state as never,now:()=>now,every:run=>{tick=run;return()=>{closed++;};}});
  const oracle=db.query("select ?1 and ?2 and ?3 >= 2560 and (?4 != 'calm' or ?5 >= 256) answer").get(Number(row.owned),Number(row.fresh),row.memory,row.level,row.growth)as{answer:number};expect(guard.signal.aborted,row.id).toBe(row.cancel);expect(guard.signal.aborted).toBe(Boolean(oracle.answer));if(!row.owned)expect(tick).toBeUndefined();guard.close();if(tick)expect(closed).toBe(1);
 }
});

test("unavailable footprint never starts a poll and an inherited cancellation is preserved",()=>{
 let polls=0;const stop=new AbortController(),guard=promotionMemoryGuardV1(stop.signal,{id:"own",pid:42,grant:()=>({id:"own",pid:42,reservedMegabytes:2048,retainReservation:true}),footprint:()=>null,warden:()=>null,now:()=>1,every:()=>{polls++;return()=>{};}});expect(polls).toBe(0);stop.abort(Error("external"));expect(guard.signal.aborted).toBe(true);expect(guard.signal.reason.message).toBe("external");guard.close();
});

test("a later owned overrun cancels and stops its timer",()=>{
 let bytes=1000*1048576,tick=()=>{},stopped=0;const guard=promotionMemoryGuardV1(new AbortController().signal,{id:"own",pid:42,grant:()=>({id:"own",pid:42,reservedMegabytes:2048,retainReservation:true}),footprint:()=>bytes,warden:()=>({atMs:1000,level:"guard",host:{}} as never),now:()=>1000,every:run=>{tick=run;return()=>{stopped++;};}});expect(guard.signal.aborted).toBe(false);bytes=4136*1048576;tick();expect(guard.signal.aborted).toBe(true);expect(stopped).toBe(1);guard.close();
});

test("the peak footprint is reported once, as outgrown when the guard stopped the run",()=>{
 for(const outgrownCase of[true,false]){
  const learned:[number,boolean][]=[];let bytes=1000*1048576,tick=()=>{};
  const guard=promotionMemoryGuardV1(new AbortController().signal,{id:"own",pid:42,grant:()=>({id:"own",pid:42,reservedMegabytes:2048,retainReservation:true}),footprint:()=>bytes,warden:()=>({atMs:1000,level:"guard",host:{}} as never),now:()=>1000,every:run=>{tick=run;return()=>{};},learn:(peak,outgrown)=>{learned.push([peak,outgrown]);}});
  bytes=(outgrownCase?4136:2000)*1048576;tick();guard.close();guard.close();
  expect(learned).toEqual([[outgrownCase?4136:2000,outgrownCase]]);
 }
});
