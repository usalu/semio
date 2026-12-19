/** 🪨️ Contract: an aged batch head that needs more than this host can ever give (what is left above the floor beside memory the ledger does not own) holds no barrier and no line: the small interactive stream is admitted as fast as it fits and the waiter says in its wait line that the request exceeds what the host provides. An achievable head is still not starved. Counts and admission seconds equal the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../../🟦️.ts";
import {hostWaitingLineV1} from "../../../🎫️gate/🟦️.ts";
import base from "../../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

type Played={headAtSecond:number|null;streamAdmitted:number;achievable:boolean};
const python=testPythonV1()??Bun.which("python3")??"python3",origin=1000000;
const oracle=(()=>{const done=Bun.spawnSync([python,"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🧫️fixtures/🔣️.json",import.meta.url))]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,Played>;})();
const policy=readHostCapacityPolicyV1({...base.policy,wait:{...base.policy.wait,headOfLineMilliseconds:60000,interactiveAhead:true}} as never);
const request=(id:string,megabytes:number,priority:"batch"|"interactive")=>({id,operation:"command",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const grant=(id:string,megabytes:number,admittedAtMs:number):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs,observedMegabytes:megabytes,priority:"batch",pid:1,bootAtMs:0}) as never;
const sample=(now:number,foreign:number,used:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:16,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.totalMegabytes-foreign-used,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null}) as never;

const play=(foreign:number,priority:"batch"|"interactive")=>{
 const{stream}=fixture;let ledger:HostGrantV1[]=[],queue:HostWaiterV1[]=[{request:request("head",fixture.head.megabytes,"batch"),arrivedAtMs:origin,pid:1,startMs:1}],arrivals=0,admitted=0,headAt:number|null=null,line="";
 const ends=new Map<string,number>();
 for(let second=0;second<fixture.horizonSeconds&&headAt===null;second+=fixture.stepSeconds){
  const now=origin+second*1000;
  ledger=ledger.filter(row=>(ends.get(row.id)??Infinity)>second);
  if(second%stream.arrivalEverySeconds===0)queue.push({request:request(`stream${arrivals++}`,stream.megabytes,priority),arrivedAtMs:now,pid:1,startMs:1});
  const host=sample(now,foreign,ledger.reduce((sum,row)=>sum+row.reservedMegabytes,0)),evaluation=evaluateHostCapacityV1(policy,host,ledger,queue,now);
  if(second===fixture.agingSeconds+60)line=hostWaitingLineV1("en",queue[0]!.request,host,evaluation,ledger.length,second,policy,ledger,queue,now);
  for(const row of evaluation.decisions.filter(decision=>decision.verdict==="admit")){
   if(row.id==="head"){headAt=second;continue;}
   admitted++;ledger=[...ledger,grant(row.id,row.reservedMegabytes,now)];ends.set(row.id,second+stream.runSeconds);
  }
  queue=queue.filter(waiter=>!evaluation.decisions.some(decision=>decision.id===waiter.request.id&&decision.verdict==="admit"));
 }
 return{headAtSecond:headAt,streamAdmitted:admitted,line};
};

test("a head that exceeds what the host can ever give holds no barrier: the stream is admitted exactly as often as the oracle names and the wait line says why",()=>{
 const expected=oracle.unachievable!,got=play(fixture.cases.unachievable.foreignMegabytes,"interactive");
 expect(expected.achievable).toBe(false);
 expect(got.headAtSecond).toBe(expected.headAtSecond);
 expect(got.streamAdmitted).toBe(expected.streamAdmitted);
 expect(got.streamAdmitted).toBeGreaterThan(fixture.horizonSeconds/fixture.stream.runSeconds);
 expect(got.line).toContain("exceeds");
 expect(got.line).toContain("--memory");
});

test("a batch stream is held behind the unachievable head until it ages (reserve, then line) and runs freely after; the count equals the oracle and is below the unheld count",()=>{
 const expected=oracle.unachievableBatch!,got=play(fixture.cases.unachievableBatch.foreignMegabytes,"batch");
 expect(got.headAtSecond).toBe(expected.headAtSecond);
 expect(got.streamAdmitted).toBe(expected.streamAdmitted);
 expect(got.streamAdmitted).toBeLessThan(oracle.unachievable!.streamAdmitted);
 expect(got.streamAdmitted).toBeGreaterThan(0);
});

test("an achievable head is still admitted the second the oracle names and the wait line does not claim it exceeds the host",()=>{
 const expected=oracle.achievable!,got=play(fixture.cases.achievable.foreignMegabytes,"interactive");
 expect(expected.achievable).toBe(true);
 expect(expected.headAtSecond).not.toBeNull();
 expect(got.headAtSecond).toBe(expected.headAtSecond);
 expect(got.line).not.toContain("exceeds");
});
