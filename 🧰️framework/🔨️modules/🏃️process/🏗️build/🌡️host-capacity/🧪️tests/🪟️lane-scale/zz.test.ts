/** 🪟 Contract: the light lane scales with the host (`lightLane.scaleBasisPoints`): a 16 GB host withholds 1024 MB for small requests, a 32 GB and a 64 GB host 2048 MB, so the readiness `run` of 2048 MB waits for exactly floor, lane and its own need. The decisions equal the independent Python oracle; the Rust evaluator reads the same vectors.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostLightLaneMegabytesV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import vectors from "./🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const rows=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {total:number;available:number;lane:number;verdict:string}[];})();
const now=1000000000,policy=readHostCapacityPolicyV1(shipped.hostCapacity as never);

test("zz",()=>{for(const total of [16384,32768,65536])for(let a=6000;a<9000;a++){const host:any=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:a,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760} as HostSampleV1,[]);const q:HostWaiterV1[]=[{request:{id:"readinessxxxxxx",operation:"run",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:2048,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-1000,pid:2,startMs:1}];if(evaluateHostCapacityV1(policy,host,[],q,now).decisions[0]!.verdict==="admit"){console.log("B",total,a);break;}}});
test("a run of 2048 MB waits for floor, the host-scaled lane and its own need and for nothing more",()=>{
 expect(rows.length).toBe(vectors.hosts.length*vectors.edges.length);
 for(const row of rows){
  const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:row.total,availableMegabytes:row.available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760} as HostSampleV1,[]);
  const queue:HostWaiterV1[]=[{request:{id:"readinessxxxxxx",operation:vectors.request.operation,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:vectors.request.megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-1000,pid:2,startMs:1}];
  const evaluation=evaluateHostCapacityV1(policy,host,[],queue,now);
  expect(evaluation.decisions[0]!.verdict,`${row.total} MB host with ${row.available} MB available`).toBe(row.verdict);
  if(row.verdict==="wait")expect(evaluation.laneMegabytes,`${row.total} MB host`).toBe(row.lane);
 }
});
