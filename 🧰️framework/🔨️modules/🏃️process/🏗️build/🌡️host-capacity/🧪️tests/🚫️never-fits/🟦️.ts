/** 🚫 Contract: a request that can never fit is refused at its first decision, not after the starvation wait: the most a host gives one request is its memory beside the floor and the interactive reserve within the budget. A request of exactly that is admitted, one megabyte more waits with the reason `never`. The decisions equal the independent Python oracle; the Rust evaluator reads the same vectors.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🔣️.json
 * @see ../../📏️decision/🟦️.ts (`decideHostCapacityV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import vectors from "./🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const rows=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {total:number;megabytes:number;verdict:string;reason:string|null}[];})();
const now=1000000000,policy=readHostCapacityPolicyV1(shipped.hostCapacity as never);

test("a request beyond the memory a host can ever give one request is refused at once with `never`, one at the limit is admitted",()=>{
 expect(rows.length).toBe(vectors.hosts.length*2);
 for(const row of rows){
  const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:row.total,availableMegabytes:row.total,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,[]);
  const queue:HostWaiterV1[]=[{request:{id:"neverfitsxxxxxx",operation:vectors.operation,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:row.megabytes,minimumMegabytes:row.megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-1,pid:2,startMs:1}];
  const decision=evaluateHostCapacityV1(policy,host,[],queue,now).decisions[0]!;
  expect(decision.verdict,`${row.total} MB host, ${row.megabytes} MB`).toBe(row.verdict);
  if(row.reason!==null)expect(decision.reason,`${row.total} MB host`).toBe(row.reason);
 }
});
