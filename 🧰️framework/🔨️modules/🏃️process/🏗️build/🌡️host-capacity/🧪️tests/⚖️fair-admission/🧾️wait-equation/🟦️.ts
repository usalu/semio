/** 🧾️ Contract: the equation of the wait line always sums. `{spare} MB spare = {available} MB available - lane - charge - {floor} MB floor - {held} MB reserved but not yet resident - {taken} MB admitted ahead - budget` is true as printed, in English and German, whatever the host holds back: the light lane kept for small requests, the charge for compressed and swapped pages, the managed budget. The incident of 2026-12-09 printed `2655 MB spare = 8729 MB available - 3276 MB floor - 0 - 0` (5453 by its terms): the light lane and the pressure charge were deducted by the decision and never shown.
 * @see ../../../🎫️gate/🟦️.ts (`hostWaitTermsV1`)
 * @see ../../../🧬️schema/🔣️.json (`Messages` `waiting`, `waitingLane`, `waitingCharge`, `waitingBudget`) */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../../📏️decision/🟦️.ts";
import {hostWaitingLineV1} from "../../../🎫️gate/🟦️.ts";
import shipped from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";

const policy=readHostCapacityPolicyV1(shipped.hostCapacity),now=1_000_000_000;
const request=(id:string,megabytes:number)=>({id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const grant=(id:string,reserved:number,observed:number):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:now-3_600_000,observedMegabytes:observed,priority:"batch",pid:1,startMs:1,bootAtMs:0});
const sample=(availableMegabytes:number,extra:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null,...extra});
const worlds=[
 {name:"the incident: lane and pressure charge",available:8729,ledger:[grant("a",1200,1200)],extra:{compressedMegabytes:9000,swapUsedMegabytes:9000}},
 {name:"light lane only",available:8729,ledger:[],extra:{}},
 {name:"pressure charge only",available:8729,ledger:[],extra:{compressedMegabytes:9000,swapUsedMegabytes:9000},lane:false},
 {name:"managed budget binds",available:14000,ledger:[grant("a",9000,500),grant("b",2000,1500)],extra:{}},
 {name:"reserved but not yet resident",available:9000,ledger:[grant("a",5000,100)],extra:{}},
 {name:"nothing is held back",available:14000,ledger:[],extra:{},lane:false},
];

const parse=(line:string)=>{
 const number=(text:string|undefined)=>text===undefined?0:Number(text),match=/(-?\d+) MB (?:spare|frei) = (-?\d+) MB (?:available|verfügbar)(.*?) (?:- )?(-?\d+) MB (?:floor|Untergrenze) - (-?\d+) MB (?:reserved but not yet resident|reserviert, aber noch nicht belegt) - (-?\d+) MB (?:admitted ahead|davor zugelassen)(.*?)(?:, short|, es fehlen|;)/u.exec(line);
 expect(match,line).not.toBeNull();
 const deductions=[...`${match![3]} ${match![7]}`.matchAll(/- (-?\d+) MB/gu)].map(each=>Number(each[1]));
 return {spare:number(match![1]),available:number(match![2]),floor:number(match![4]),held:number(match![5]),taken:number(match![6]),deductions};
};

for(const world of worlds)test(`the printed equation sums: ${world.name}`,()=>{
 const used="lane" in world&&world.lane===false?readHostCapacityPolicyV1((()=>{const {lightLane:_lane,...rest}=shipped.hostCapacity as typeof shipped.hostCapacity&{lightLane?:unknown};return rest;})()):policy;
 const host=withUnmanagedHostV1(sample(world.available,world.extra),world.ledger),waiter:HostWaiterV1={request:request("big",13000),arrivedAtMs:now-60_000,pid:1,startMs:1};
 const evaluation=evaluateHostCapacityV1(used,host,world.ledger,[waiter],now),database=new Database(":memory:");
 try{
  for(const language of ["en","de"] as const){
   const line=hostWaitingLineV1(language,waiter.request,host,evaluation,world.ledger.length,60,used,world.ledger,[waiter],now),terms=parse(line);
   const sum=database.query("select ?1 - ?2 - ?3 - ?4 - ?5 as spare").get(terms.available,terms.deductions.reduce((total,each)=>total+each,0),terms.floor,terms.held,terms.taken) as {spare:number};
   expect(terms.spare,line).toBe(sum.spare);
   expect(terms.available,line).toBe(world.available);
  }
 }finally{database.close();}
});

test("the incident shows the terms it used to hide",()=>{
 const world=worlds[0]!,host=withUnmanagedHostV1(sample(world.available,world.extra),world.ledger),waiter:HostWaiterV1={request:request("big",13000),arrivedAtMs:now-60_000,pid:1,startMs:1};
 const evaluation=evaluateHostCapacityV1(policy,host,world.ledger,[waiter],now);
 expect(evaluation.laneMegabytes??0).toBeGreaterThan(0);
 expect(evaluation.chargedMegabytes??0).toBeGreaterThan(0);
 expect(hostWaitingLineV1("en",waiter.request,host,evaluation,1,60,policy,world.ledger,[waiter],now)).toContain("kept free in the light lane");
 expect(hostWaitingLineV1("de",waiter.request,host,evaluation,1,60,policy,world.ledger,[waiter],now)).toContain("in der leichten Spur");
});
