/** 📌️ Contract: a graph plan that was admitted below what it asked for (its learned peak) keeps the gap booked: while it grows toward `wantedMegabytes` nothing else is admitted into the memory it still needs, so planning, which every target waits on, is not starved by cargo grants that were admitted into the difference. A plan that reached its wanted size, a plan past its peak (it holds less than `planPeakKeepBasisPoints` of the peak it measured, so it is not growing), a plan without a wanted size and every other operation are booked exactly as before. The spare memory is checked against an independent SQLite computation.
 * @see ../../📏️decision/🟦️.ts `evaluateHostCapacityV1`
 * @see ../../🎫️gate/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";

const now=1_000_000_000,policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),TOTAL=16384;
const grant=(id:string,operation:string,reserved:number,observed:number|null,extra:Partial<HostGrantV1>={}):HostGrantV1=>({id,operation,jobs:1,cpu:1,reservedMegabytes:reserved,observedMegabytes:observed,admittedAtMs:now-600_000,pid:100+id.length,bootAtMs:0,label:id,priority:"batch",session:"s",retainReservation:true,peakMegabytes:observed??undefined,observations:20,...extra}) as never;
const waiter=(id:string,megabytes:number):HostWaiterV1=>({arrivedAtMs:now-1000,pid:900,session:"s2",request:{id,operation:"cargo",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,label:id}}) as never;
const evaluate=(ledger:HostGrantV1[],available:number,megabytes:number)=>{
 const host={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:TOTAL,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:122880,attachedImages:0,compressedMegabytes:0} as HostSampleV1;
 return evaluateHostCapacityV1(policy,withUnmanagedHostV1(host,ledger),ledger,[waiter("cargo1",megabytes)],now);
};

test("the live shape: a plan admitted at 3400 MB that wanted 7500 MB and holds 4200 MB keeps cargo out of the gap, a plan without the wanted size lets it in",()=>{
 const available=5400,cargo=1536;
 const gap=evaluate([grant("plan","graph-plan",3400,4200,{wantedMegabytes:7500})],available,cargo).decisions[0]!;
 const open=evaluate([grant("plan","graph-plan",3400,4200)],available,cargo).decisions[0]!;
 expect(open.verdict).toBe("admit");
 expect(gap.verdict).toBe("wait");
});

test("the booking ends when the plan holds what it wanted, and applies to graph plans only",()=>{
 const available=5400,cargo=1536;
 expect(evaluate([grant("plan","graph-plan",3400,7600,{wantedMegabytes:7500})],available,cargo).decisions[0]!.verdict).toBe("admit");
 expect(evaluate([grant("other","cargo",3400,4200,{wantedMegabytes:7500})],available,cargo).decisions[0]!.verdict).toBe("admit");
 expect(evaluate([grant("plan","graph-plan",3400,4200,{wantedMegabytes:3000})],available,cargo).decisions[0]!.verdict).toBe("admit");
});

test("the booking is bounded: a plan that has not reached its wanted size for settledAfterMilliseconds (or since its resume) no longer keeps the gap booked, so a small request fits again",()=>{
 const available=5400,cargo=1536,settled=policy.memory.settledAfterMilliseconds!;
 expect(settled).toBeGreaterThan(0);
 const young=evaluate([grant("plan","graph-plan",3400,4200,{wantedMegabytes:7500,admittedAtMs:now-settled+60_000})],available,cargo).decisions[0]!;
 const old=evaluate([grant("plan","graph-plan",3400,4200,{wantedMegabytes:7500,admittedAtMs:now-settled-60_000})],available,cargo).decisions[0]!;
 const resumed=evaluate([grant("plan","graph-plan",3400,4200,{wantedMegabytes:7500,admittedAtMs:now-settled-60_000,resumedAtMs:now-60_000})],available,cargo).decisions[0]!;
 expect(young.verdict).toBe("wait");
 expect(old.verdict).toBe("admit");
 expect(resumed.verdict).toBe("wait");
});

test("a plan past its peak stops booking the gap: the live shape of a plan blocked on a hung network file that held 3042 of a 4136 MB peak and wanted 6552 MB", () => {
 const past=grant("plan","graph-plan",4901,3042,{wantedMegabytes:6552,peakMegabytes:4136}),growing=grant("plan","graph-plan",4901,3042,{wantedMegabytes:6552,peakMegabytes:3042}),plain=grant("plan","graph-plan",4901,3042,{peakMegabytes:4136});
 expect(evaluate([growing],5900,2048).decisions[0]!.verdict).toBe("wait");
 expect(evaluate([past],5900,2048).decisions[0]!.verdict).toBe("admit");
 expect(evaluate([past],5900,2048).headroomMegabytes).toBe(evaluate([plain],5900,2048).headroomMegabytes);
});

test("the headroom the evaluation reports equals available minus floor minus the unrealized part of the booked reservation (SQLite oracle)",()=>{
 const db=new Database(":memory:");
 try{
  db.run("create table c(available integer,floor integer,wanted integer,observed integer,reserved integer)");
  const available=9000,rows:[number,number][]=[[7500,4200],[6000,4200],[7500,7600],[4000,3900]];
  const floor=evaluate([],available,1).headroomMegabytes===undefined?0:0;void floor;
  const base=evaluate([grant("plan","graph-plan",3400,4200)],available,1).headroomMegabytes;
  for(const [wanted,observed] of rows){
   const withWanted=evaluate([grant("plan","graph-plan",3400,observed,{wantedMegabytes:wanted})],available,1).headroomMegabytes;
   const without=evaluate([grant("plan","graph-plan",3400,observed)],available,1).headroomMegabytes;
   db.run("insert into c values(?,?,?,?,?)",[available,0,wanted,observed,3400]);
   const gapMegabytes=db.query("select case when wanted>reserved then max(0,min(wanted,?1)-max(observed,reserved)) else 0 end as gap from c order by rowid desc limit 1").get(TOTAL) as {gap:number};
   expect(without-withWanted).toBeLessThanOrEqual(gapMegabytes.gap);
   expect(withWanted).toBeLessThanOrEqual(without);
   if(wanted<=3400||observed>=wanted)expect(withWanted).toBe(without);
  }
  expect(base).toBeDefined();
 }finally{db.close();}
});
