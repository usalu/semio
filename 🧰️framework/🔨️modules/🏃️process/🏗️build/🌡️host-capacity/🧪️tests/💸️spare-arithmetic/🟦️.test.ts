/** 💸️ Contract: every term between the sampled available memory and the spare memory is printed, so the arithmetic of the waiting line and the status line adds up: spare = available - floor - light lane - pressure charge - reserved but not yet resident, or the managed budget when that binds. A 16384 MB host with 9639 MB available and no grant of ours has 9639 - 3276 floor - 2048 lane = 4315 MB spare (6363 MB without a lane), and 3087 MB when the pressure charge takes its 1228 MB; neither deduction is the floor again.
 * @see ../../📏️decision/🟦️.ts (`hostSpareTermsV1`)
 * @see ../🧾️blockers/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import policyFile from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {evaluateHostCapacityV1,formatHostCapacityV1,hostSpareTermsV1,readHostCapacityPolicyV1,type HostRequestV1,type HostSampleV1} from "../../📏️decision/🟦️.ts";
import {hostWaitingLineV1} from "../../🎫️gate/🟦️.ts";

const policy=readHostCapacityPolicyV1((policyFile as unknown as {hostCapacity:unknown}).hostCapacity),now=Date.now();
const unlaned=readHostCapacityPolicyV1(Object.fromEntries(Object.entries((policyFile as unknown as {hostCapacity:Record<string,unknown>}).hostCapacity).filter(([key])=>key!=="lightLane")));
const sample=(swapUsedMegabytes:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:9639,pressure:"normal",swapUsedMegabytes,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760});
const request:HostRequestV1={id:"dashaaaaaa000001",operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:5200,perJobMegabytes:0,cpuPerJob:1};
const oracle=(available:number,...terms:number[])=>{const database=new Database(":memory:");try{return(database.query("select ?1 - ?2 - ?3 - ?4 as spare").get(available,...terms) as {spare:number}).spare;}finally{database.close();}};

test("a 16384 MB host with no grant of ours: spare is available - floor - the named lane",()=>{
 const host=sample(0),evaluation=evaluateHostCapacityV1(policy,host,[],[],now),terms=hostSpareTermsV1(policy,host,[]);
 expect(terms).toEqual({laneMegabytes:2048,chargeMegabytes:0});
 expect(evaluation.floorMegabytes).toBe(3276);
 expect(evaluation.headroomMegabytes).toBe(oracle(9639,3276,terms.laneMegabytes,terms.chargeMegabytes));
 expect(evaluation.headroomMegabytes).toBe(4315);
 expect(evaluation.binding).toBe("available");
});

test("without a light lane or a pressure charge spare is exactly available - floor",()=>{
 const host=sample(0),evaluation=evaluateHostCapacityV1(unlaned,host,[],[],now);
 expect(hostSpareTermsV1(unlaned,host,[])).toEqual({laneMegabytes:0,chargeMegabytes:0});
 expect(evaluation.headroomMegabytes).toBe(oracle(9639,3276,0,0));
 expect(evaluation.headroomMegabytes).toBe(6363);
});

test("lane and pressure charge are named and the waiting and status lines add up in both languages",()=>{
 const host=sample(16384),waiter={request,pid:process.pid,startMs:1,arrivedAtMs:now},evaluation=evaluateHostCapacityV1(policy,host,[],[waiter],now),terms=hostSpareTermsV1(policy,host,[]);
 expect(terms).toEqual({laneMegabytes:2048,chargeMegabytes:1228});
 expect(evaluation.headroomMegabytes).toBe(oracle(9639,3276,2048,1228));
 expect(evaluation.headroomMegabytes).toBe(3087);
 for(const [language,words] of [["en",["3087 MB spare = 9639 MB available - 3276 MB floor - 2048 MB kept free for small requests (light lane) - 1228 MB charged for compressed and swapped memory (pressure charge) - 0 MB reserved","short by 2113 MB"]],["de",["3087 MB frei = 9639 MB verfügbar - 3276 MB Untergrenze - 2048 MB für kleine Anfragen freigehalten (leichte Spur) - 1228 MB für komprimierten und ausgelagerten Speicher angerechnet (Druckanrechnung) - 0 MB reserviert","es fehlen 2113 MB"]]] as const){
  const line=hostWaitingLineV1(language,request,host,evaluation,0,0,policy,[],[waiter],now);
  for(const word of words)expect(line).toContain(word);
 }
 const values={available:9639,total:16384,floor:3276,spare:3087,held:0,lane:" - 2048 MB lane",charge:" - 1228 MB charge",budget:"",limit:formatHostCapacityV1("en","statusLimitAvailable",{}),pressure:"normal",swap:16384,load:1,files:8000,images:10,grants:0,waiters:0};
 expect(formatHostCapacityV1("en","statusSpare",values)).toContain("spare 3087 MB = 9639 MB available - 3276 MB floor - 2048 MB lane - 1228 MB charge - 0 MB reserved but not yet resident; limit: the free memory");
 expect(formatHostCapacityV1("de","statusSpare",values)).not.toMatch(/\{[a-z]+\}/u);
});
