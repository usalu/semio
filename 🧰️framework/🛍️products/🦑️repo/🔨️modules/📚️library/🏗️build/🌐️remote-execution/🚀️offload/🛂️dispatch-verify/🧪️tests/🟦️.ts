/** 🛂️ Contract of the verified dispatch: capability, exact toolchain and store round-trip are checked in that order before an expensive unit is assigned; a rejection keeps the action key, falls back to the local queue and names the exact reason; the report measures queue delay, active tool time and suspension from an injected timeline; equal to the Python model.
 * @see ../🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {requirePinnedTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {DISPATCH_POLICY_V1,describeDispatchReportV1,describeDispatchV1,reportDispatchV1,verifyDispatchV1,type DispatchEventV1,type DispatchProbeV1,type DispatchUnitV1,type DispatchWorkerV1} from "../🟦️.ts";

const oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const python=(input:unknown):any=>{const result=spawnSync(requirePinnedTestToolV1("python"),["-I",oracle],{input:JSON.stringify(input),encoding:"utf8",maxBuffer:1<<26});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout);};
const unit:DispatchUnitV1={actionKey:"cargo:puzzle:link",requires:["cargo","linker"],toolchain:"rust-1.90",needMegabytes:4000};
const worker:DispatchWorkerV1={id:"g1-m01",capabilities:["cargo","linker","wasm"],toolchain:"rust-1.90"};
const probe:DispatchProbeV1={casRoundTrip:"ok",milliseconds:800,detail:""};

test("a verified worker takes the expensive unit; each failing check keeps the key and falls back to the local queue",()=>{
 expect(verifyDispatchV1(unit,worker,probe)).toMatchObject({verdict:"offload",reason:"verified",fallback:"none",actionKey:unit.actionKey});
 expect(verifyDispatchV1(unit,{...worker,capabilities:["cargo"]},probe)).toMatchObject({verdict:"local",reason:"capability-missing",detail:"linker",fallback:"local-queue",actionKey:unit.actionKey});
 expect(verifyDispatchV1(unit,{...worker,toolchain:"rust-1.89"},probe)).toMatchObject({reason:"toolchain-mismatch",detail:"rust-1.89 (wanted rust-1.90)"});
 expect(verifyDispatchV1(unit,{...worker,toolchain:null},probe).detail).toBe("none (wanted rust-1.90)");
 expect(verifyDispatchV1(unit,worker,{...probe,casRoundTrip:"failed",detail:"507"})).toMatchObject({reason:"cas-failed",detail:"507"});
 expect(verifyDispatchV1(unit,worker,{...probe,casRoundTrip:"not-run"}).reason).toBe("cas-not-run");
 expect(verifyDispatchV1(unit,worker,{...probe,milliseconds:DISPATCH_POLICY_V1.probeBoundMilliseconds+1}).reason).toBe("probe-timeout");
 expect(verifyDispatchV1(unit,worker,{...probe,milliseconds:DISPATCH_POLICY_V1.probeBoundMilliseconds}).verdict).toBe("offload");
 expect(verifyDispatchV1({...unit,needMegabytes:1023},{...worker,capabilities:[]},{...probe,casRoundTrip:"failed"})).toMatchObject({verdict:"offload",reason:"cheap-unit"});
});

test("the report measures queue delay, active tool time and suspension from the injected timeline",()=>{
 const events:DispatchEventV1[]=[{atMs:1000,state:"queued"},{atMs:4000,state:"running"},{atMs:9000,state:"suspended"},{atMs:12000,state:"running"},{atMs:15000,state:"done"}];
 const verdict=verifyDispatchV1(unit,{...worker,toolchain:"rust-1.89"},probe),report=reportDispatchV1(verdict,events,7);
 expect(report).toMatchObject({actionKey:unit.actionKey,queueMilliseconds:3000,activeMilliseconds:8000,suspendedMilliseconds:3000,cacheHits:7,offload:{verdict:"local",reason:"toolchain-mismatch"}});
 expect(describeDispatchReportV1("en",report)).toBe("cargo:puzzle:link: queued 3000 ms, tool active 8000 ms, suspended 3000 ms, 7 cache hits, local, offload rejected: toolchain-mismatch (rust-1.89 (wanted rust-1.90))");
 expect(describeDispatchReportV1("de",report)).toContain("lokal, Auslagerung abgelehnt: toolchain-mismatch");
 expect(reportDispatchV1(verifyDispatchV1(unit,worker,probe),[{atMs:5,state:"done"}],0)).toMatchObject({queueMilliseconds:0,activeMilliseconds:0});
});

test("the verdicts and reports equal the Python model on a seeded grid",()=>{
 let seed=4590;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/2147483648*limit);};
 const caps=["cargo","linker","wasm","bun"],states=["queued","running","suspended"] as const;
 const cases=Array.from({length:500},(_,index)=>{
  const events:DispatchEventV1[]=[];let at=next(100);for(let step=0;step<next(7);step++){events.push({atMs:at,state:states[next(3)]!});at+=next(9000);}events.push({atMs:at,state:"done"});
  return {unit:{actionKey:`k${index}`,requires:caps.filter(()=>next(2)===0),toolchain:["t1","t2"][next(2)]!,needMegabytes:next(3000)},worker:{id:"w",capabilities:caps.filter(()=>next(4)!==0),toolchain:[null,"t1","t2"][next(3)]!},probe:{casRoundTrip:(["ok","failed","not-run"] as const)[next(3)]!,milliseconds:next(40000),detail:"507"},events:events.sort(()=>0),cacheHits:next(50)};
 });
 const answer=python({policy:DISPATCH_POLICY_V1,cases});
 cases.forEach((row,index)=>{const verdict=verifyDispatchV1(row.unit,row.worker,row.probe);expect(verdict).toEqual(answer[index].verdict);expect(reportDispatchV1(verdict,row.events,row.cacheHits)).toEqual(answer[index].report);expect(verdict.actionKey).toBe(row.unit.actionKey);});
});

test("every reason has an English and a German text naming the key",()=>{
 for(const [mutation,probeChange] of [[{},{}],[{capabilities:[]},{}],[{toolchain:"x"},{}],[{},{casRoundTrip:"failed"}],[{},{casRoundTrip:"not-run"}],[{},{milliseconds:99999}]] as const){
  const verdict=verifyDispatchV1(unit,{...worker,...mutation},{...probe,...probeChange});
  for(const language of ["en","de"] as const)expect(describeDispatchV1(language,"g1-m01",verdict)).toContain(unit.actionKey);
 }
});
