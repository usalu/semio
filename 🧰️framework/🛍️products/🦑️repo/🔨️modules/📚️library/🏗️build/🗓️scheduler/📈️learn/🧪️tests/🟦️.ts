/** 📈️ Contract: a finished scheduler job that carries an observed peak teaches the host estimate store of its class, so the next estimate of that class is measured (and never learned from a job without a peak). */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {randomUUID} from "node:crypto";
import {runScheduledV1} from "../../🎟️ticket/🟦️.ts";
import {runSchedulerCliV1} from "../../⌨️command/🟦️.ts";
import {HOST_SERVICE_CLASS_V1,learnedHostSlicePeakV1,openHostSchedulerStoreV1,recentSlicePeakV1,recordHostServicePeakV1,recordHostSlicePeakV1,scheduledEstimateV1} from "../🟦️.ts";

const base=mkdtempSync(join(tmpdir(),"semio-learn-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const environment={...process.env,SEMIO_SCHEDULER_DIRECTORY:join(base,"scheduler"),SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"capacity")} as Record<string,string>;
const request=(key:string,className:string)=>({id:randomUUID(),agent:"agent-1",workspace:"w",class:"compile" as const,priority:"agent" as const,depth:0,key,estimate:{class:className,floorMegabytes:0,limitMegabytes:256}});
const settle=async(until:()=>Promise<boolean>)=>{for(let attempt=0;attempt<100&&!await until();attempt++)await new Promise(resolve=>setTimeout(resolve,50));};

test("jobs with an observed peak teach their class, jobs without do not",async()=>{
 const store=openHostSchedulerStoreV1(environment);
 expect((await scheduledEstimateV1("phase:learn-test",64,environment)).learnedPeakMegabytes).toBeUndefined();
 await runScheduledV1(store,request("without","phase:learn-test"),async()=>({exit:"ok"}));
 await new Promise(resolve=>setTimeout(resolve,200));
 expect((await scheduledEstimateV1("phase:learn-test",64,environment)).learnedPeakMegabytes).toBeUndefined();
 for(let index=0;index<12;index++)await runScheduledV1(store,request("with-"+index,"phase:learn-test"),async()=>({exit:"ok",observedPeakMegabytes:900}));
 await settle(async()=>(await scheduledEstimateV1("phase:learn-test",64,environment)).learnedPeakMegabytes!==undefined);
 const estimate=await scheduledEstimateV1("phase:learn-test",64,environment);
 expect(estimate.learnedPeakMegabytes).toBeGreaterThanOrEqual(900);
 expect(estimate.limitMegabytes).toBeGreaterThanOrEqual(Math.round(900*1.25));
},60000);

test("the scheduler CLI reserves and enforces the learned memory estimate on its next invocation",async()=>{
 const own={...environment,SEMIO_LANGUAGE:"en",SEMIO_SCHEDULER_DIRECTORY:join(base,"cli-scheduler"),SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"cli-capacity")};
 const store=openHostSchedulerStoreV1(own),className="phase:cli-learn-test",observedPeak=1050;
 for(let index=0;index<12;index++)await runScheduledV1(store,request("measured-"+index,className),async()=>({exit:"ok",observedPeakMegabytes:observedPeak}));
 await settle(async()=>(await scheduledEstimateV1(className,512,own)).learnedPeakMegabytes!==undefined);
 const args=["run","--key=retry","--peak-mb=512","--estimate-class="+className,"--","fixture-command"];
 const python="import math,sys; round_positive = lambda value: math.floor(value+0.5); print(round_positive(round_positive(int(sys.argv[1])*1.25)*1.25))";
 const oracle=Bun.spawnSync([Bun.which("python3")??"python3","-I","-c",python,String(observedPeak)]);
 expect(oracle.exitCode).toBe(0);
 const estimate=Number(new TextDecoder().decode(oracle.stdout).trim());
 const limited:NonNullable<NonNullable<Parameters<typeof runSchedulerCliV1>[4]>["limited"]>=async options=>{
  const [running]=(await store.snapshot()).running;
  expect(running?.reserveMegabytes).toBe(estimate);
  expect(options.policy.memoryMegabytes).toBe(estimate);
  return {kind:"ok",limitMegabytes:estimate,peakMegabytes:observedPeak,exitCode:0,signal:null,durationMilliseconds:5,enforcement:"watchdog"};
 };
 expect(await runSchedulerCliV1("/w",args,own,()=>{},{store,limited})).toBe(0);
},60000);

test("the host service learns its own bounded peak in a class no client shares",async()=>{
 const own={...environment,SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"service-capacity")};
 for(let index=0;index<12;index++)await recordHostServicePeakV1(own,index===0?90000:2000,2560);
 const service=await scheduledEstimateV1(HOST_SERVICE_CLASS_V1,64,own),client=await scheduledEstimateV1("phase:compile",64,own);
 expect(service.learnedPeakMegabytes).toBeLessThanOrEqual(2560);expect(service.learnedPeakMegabytes).toBeGreaterThanOrEqual(2000);
 expect(client.learnedPeakMegabytes).toBeUndefined();
});

test("a slice peak is learned per scope: a scope books what it was measured to need, a scope never measured reads the host-wide class",async()=>{
 const own={...environment,SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"slice-scopes")};
 for(let run=0;run<4;run++){await recordHostSlicePeakV1(own,3200,8192,Date.now,"/w/large");await recordHostSlicePeakV1(own,700,8192,Date.now,"/w/small");}
 const large=learnedHostSlicePeakV1(own,8192,Date.now,"/w/large"),small=learnedHostSlicePeakV1(own,8192,Date.now,"/w/small");
 expect(large).toBeGreaterThanOrEqual(3200);expect(small).toBeGreaterThanOrEqual(700);expect(small).toBeLessThan(large);
 const unknown=learnedHostSlicePeakV1(own,8192,Date.now,"/w/never");
 expect(unknown,"an unmeasured scope reads the host-wide class").toBe(learnedHostSlicePeakV1(own,8192));
 expect(unknown).toBeGreaterThan(0);
});

test("the slice peak of a scope follows its newest runs: stale larger history beyond the sample window does not pin the booking",async()=>{
 const own={...environment,SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"slice-recent")};
 let clock=1_000_000;
 for(const peak of[6000,6000,5900,5800])await recordHostSlicePeakV1(own,peak,8192,()=>clock++,"/w/recent");
 for(let run=0;run<16;run++)await recordHostSlicePeakV1(own,4000,8192,()=>clock++,"/w/recent");
 expect(learnedHostSlicePeakV1(own,8192,()=>clock,"/w/recent"),"the quantile of the newest runs only").toBe(4000);
 expect(learnedHostSlicePeakV1(own,3000,()=>clock,"/w/recent"),"never above the ceiling").toBe(3000);
});

test("the slice peak of a scope is the p95 of its recorded peaks: one outlier among many runs does not pin the booking",async()=>{
 const own={...environment,SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"slice-p95")};
 let clock=2_000_000;
 for(const peak of[5300,...Array.from({length:15},()=>3000)])await recordHostSlicePeakV1(own,peak,8192,()=>clock++,"/w/p95");
 const learned=learnedHostSlicePeakV1(own,8192,()=>clock,"/w/p95");
 expect(learned,"a measured p95, below the single outlier").toBeLessThan(5300);
 expect(learned).toBeGreaterThanOrEqual(3000);
});

test("loads cut off at the ceiling do not pin the booking: the live g1-m08 history books the p95 of its complete generations, which equals Python's inclusive quantile",async()=>{
 const own={...environment,SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"capacity-cut")};
 const live=[4843,3362,6553,4819,6553,5222,3138,1121,1835,1446,4722,4125,3912,4121,4232,5528];let clock=1_000_000;
 for(const peak of live)await recordHostSlicePeakV1(own,peak,6553,()=>clock++,"/w/live");
 const complete=live.filter(peak=>peak<6553),script="import json,statistics,sys\nprint(json.dumps(statistics.quantiles(json.loads(sys.argv[1]),n=100,method='inclusive')[94]))";
 const done=Bun.spawnSync([Bun.which("python3")??"python3","-I","-c",script,JSON.stringify(complete)]),want=Math.ceil(JSON.parse(new TextDecoder().decode(done.stdout)) as number);
 expect(learnedHostSlicePeakV1(own,6553,()=>clock,"/w/live")).toBe(want);
 expect(Math.ceil(want*11500/10000)).toBeLessThan(7536-1000);
 const cut={...environment,SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"capacity-all-cut")};
 for(let run=0;run<16;run++)await recordHostSlicePeakV1(cut,9000,6553,()=>clock++,"/w/cut");
 expect(learnedHostSlicePeakV1(cut,6553,()=>clock,"/w/cut")).toBe(6553);
});

test("a measured drop reaches the booking after three loads, scoped and unscoped, and a rise is still governed by the window",async()=>{
 const own={...environment,SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"slice-drop")};
 let clock=3_000_000;
 for(let run=0;run<16;run++){await recordHostSlicePeakV1(own,5300,8192,()=>clock++,"/w/drop");await recordHostSlicePeakV1(own,5300,8192,()=>clock++);}
 expect(learnedHostSlicePeakV1(own,8192,()=>clock,"/w/drop")).toBe(5300);
 const before=learnedHostSlicePeakV1(own,8192,()=>clock);
 expect(before).toBeGreaterThanOrEqual(5300);
 for(let run=0;run<2;run++){await recordHostSlicePeakV1(own,1200,8192,()=>clock++,"/w/drop");await recordHostSlicePeakV1(own,1200,8192,()=>clock++);}
 expect(learnedHostSlicePeakV1(own,8192,()=>clock,"/w/drop"),"two lower loads are not yet a trend").toBe(5300);
 await recordHostSlicePeakV1(own,1200,8192,()=>clock++,"/w/drop");await recordHostSlicePeakV1(own,1200,8192,()=>clock++);
 expect(learnedHostSlicePeakV1(own,8192,()=>clock,"/w/drop"),"three lower loads book what they held").toBe(1200);
 expect(learnedHostSlicePeakV1(own,8192,()=>clock),"the host-wide class follows with its margin").toBe(Math.ceil(1200*1.25));
 await recordHostSlicePeakV1(own,5300,8192,()=>clock++,"/w/drop");
 expect(learnedHostSlicePeakV1(own,8192,()=>clock,"/w/drop"),"one large load raises the cap again").toBeGreaterThan(1200);
 expect(recentSlicePeakV1([{atMs:1,peakMegabytes:9},{atMs:2,peakMegabytes:7}]),"fewer than three loads set no cap").toBeUndefined();
 expect(recentSlicePeakV1([{atMs:1,peakMegabytes:9},{atMs:2,peakMegabytes:7},{atMs:3,peakMegabytes:2},{atMs:4,peakMegabytes:3}]),"the newest three, highest").toBe(7);
});
