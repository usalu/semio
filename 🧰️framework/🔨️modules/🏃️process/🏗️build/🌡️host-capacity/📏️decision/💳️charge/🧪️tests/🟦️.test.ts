import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {committedHostMegabytesV1,decideHostCapacityV1,hostKeepFloorMegabytesV1,idleHostGrantReportV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1} from "../../🟦️.ts";
import build from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import cases from "./fixed-scope.json" with {type:"json"};
import curve from "./curve-keep.json" with {type:"json"};
import unobserved from "./unobserved.json" with {type:"json"};

const policy=readHostCapacityPolicyV1(build.hostCapacity);
test("fixed rebuild scope remains fully charged while ramping, low and above booking",()=>{
 const host:HostSampleV1={version:1,atMs:10000,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:14000,
  pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:null};
 for(const row of cases){
  const grant:HostGrantV1={id:"scope-1234",operation:"command",priority:"interactive",jobs:1,cpu:1,retainReservation:true,
   rebuildScope:"scope-1234",rebuildScopeMode:"fixed-retained",reservedMegabytes:768,admittedAtMs:10000,pid:1,startMs:1,bootAtMs:1,
   lowSinceMs:10000,observedMegabytes:row.observedMiB};
  const at=grant.admittedAtMs+row.ageMs;
  expect(committedHostMegabytesV1(policy,grant,at),row.case).toBe(row.committedMiB);
  expect(decideHostCapacityV1(policy,{...host,atMs:at},[grant],[],at).unrealizedMegabytes,row.case).toBe(row.unrealizedMiB);
  expect(idleHostGrantReportV1(policy,grant,at)).toBeUndefined();
 }
});

/** 📉️ The charge of a ramping grant that is idle or settled follows the measured curve of its class: the margin of the curve above what it holds, never more than the constant, never under what it holds; the TypeScript charge, the independent Python oracle and the vectors agree.
 * @see ./curve-keep.py */
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./curve-keep.py",import.meta.url));
const curved=readHostCapacityPolicyV1({...build.hostCapacity,memory:{...build.hostCapacity.memory,...curve.memory}} as never);
const cargo=(row:typeof curve.cases[number],at=10000):HostGrantV1=>({id:"cargo-1234",operation:"cargo",jobs:1,cpu:1,reservedMegabytes:row.reserved,observedMegabytes:row.observed,admittedAtMs:at,priority:"interactive",pid:1,startMs:1,bootAtMs:1,rampMilliseconds:row.rampMilliseconds,...("curve" in row)?{curveMegabytes:(row as {curve:number}).curve}:{},...("peak" in row)?{peakMegabytes:(row as {peak:number}).peak,observations:(row as {observations:number}).observations,riseMegabytes:(row as {rise:number}).rise}:{}} as HostGrantV1);

test("a ramping grant is charged by the measured curve of its class, equal to the oracle and the vectors",()=>{
 const done=Bun.spawnSync([python,"-I",oracle]);
 if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));
 const answers=JSON.parse(new TextDecoder().decode(done.stdout)) as number[];
 curve.cases.forEach((row,index)=>{
  expect(answers[index],row.name).toBe(row.expected);
  expect(committedHostMegabytesV1(curved,cargo(row),10000+row.ageMs),row.name).toBe(row.expected);
 });
});

test("the keep floor is the constant without a curve and never above it with one",()=>{
 expect(hostKeepFloorMegabytesV1(curved,{observedMegabytes:512})).toBe(curve.memory.rampIdleKeepMegabytes);
 expect(hostKeepFloorMegabytesV1(curved,{observedMegabytes:512,curveMegabytes:4027})).toBe(1391);
 expect(hostKeepFloorMegabytesV1(curved,{observedMegabytes:5000,curveMegabytes:9000})).toBe(curve.memory.rampIdleKeepMegabytes);
});

test("the headroom the over-reserved cargo job held goes to the waiting requests while it is idle, and is taken back when it grows",()=>{
 const host:HostSampleV1={version:1,atMs:130000,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:14000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:null};
 const row=curve.cases[1]!,room=(grant:HostGrantV1)=>decideHostCapacityV1(curved,host,[grant],[],130000).headroomMegabytes;
 const withCurve=room(cargo(row)),without=room({...cargo(row),curveMegabytes:undefined} as HostGrantV1),grown=room({...cargo(row),observedMegabytes:1500});
 expect(withCurve-without).toBeGreaterThanOrEqual(1500);
 expect(grown).toBeLessThan(withCurve);
});

test("the reservation a long-running grant never grew into goes to the waiting requests once its peak held still, and is taken back when it rises",()=>{
 const at=10000+600000,host:HostSampleV1={version:1,atMs:at,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:14000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:null};
 const row=curve.cases.find(each=>each.name.startsWith("plateau reclaim: "))!,room=(grant:HostGrantV1)=>decideHostCapacityV1(curved,host,[grant],[],at).headroomMegabytes;
 const settled=room(cargo(row,10000)),unmeasured=room({...cargo(row,10000),peakMegabytes:undefined,observations:undefined} as HostGrantV1),rising=room({...cargo(row,10000),riseMegabytes:800} as HostGrantV1);
 expect(settled-unmeasured).toBeGreaterThanOrEqual(row.reserved-row.expected-1);
 expect(rising).toBeLessThan(settled);
});

test("a reservation that never became resident ages out of the ledger after the declared window, as the Rust twin",()=>{
 const aged=readHostCapacityPolicyV1({...build.hostCapacity,memory:{...build.hostCapacity.memory,...unobserved.memory}} as never);
 for(const row of unobserved.cases){
  const grant:HostGrantV1={id:"service-1234",operation:row.operation,priority:"batch",jobs:1,cpu:1,retainReservation:true,reservedMegabytes:row.reserved,admittedAtMs:10000,pid:1,startMs:1,bootAtMs:1,observedMegabytes:row.observed,...("label" in row?{label:row.label as string}:{})};
  expect(committedHostMegabytesV1(aged,grant,10000+row.ageMs),row.case).toBe(row.committed);
 }
});
