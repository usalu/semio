/** 🪜️ Contract: work of another machine runs behind the machine's own. The worker lowers every process it starts for a task, by the pid of that very process, and a process that is already lower is never raised.
 * @see ../../🟦️.ts `RemoteExecutionLowerV1` */
import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {lowerBuildChildV1} from "../../../../../../../../../🔨️modules/🏃️process/🪜️priority/🟦️.ts";
import {withProvisionedPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
import {startClusterV1,type ClusterV1} from "../../../🧪️tests/🧰️cluster/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const clusters:ClusterV1[]=[],here=(path:string):string=>fileURLToPath(new URL(path,import.meta.url));
afterEach(async()=>{for(const cluster of clusters.splice(0))await cluster.stop();});

test("the lowering of the cases, as an independent reading of the declaration has it: never above the value a process already has",()=>{
 const oracle=JSON.parse(spawnSync(withProvisionedPythonV1(process.env,fileURLToPath(import.meta.url)).SEMIO_PYTHON??"python3",[here("./🐍️.py"),here("../../../../../../../../../🔨️modules/🏃️process/🪜️priority/🧬️schema/🔣️.json")],{encoding:"utf8"}).stdout) as {nice:number;after:number[]};
 expect(oracle.nice).toBe(cases.class.nice);expect(oracle.after).toEqual(cases.lowering.map(row=>row.after));
 for(const row of cases.lowering){
  let nice=row.before;
  expect(lowerBuildChildV1({platform:"darwin",pid:1,current:()=>nice,set:value=>{nice=value;},run:()=>0}).outcome).toBe("applied");
  expect(nice,`from ${row.before}`).toBe(row.after);
 }
});

test.skipIf(process.platform==="win32")("the worker lowers the process of every task it was sent, once and before it reports",async()=>{
 const cluster=await startClusterV1({workers:0}),lowered:number[]=[];clusters.push(cluster);
 cluster.startWorker({name:"lends",origin:"lends",sandbox:"isolated-root",lower:pid=>{lowered.push(pid);}});
 const runs=await Promise.all(Array.from({length:cases.units},async(_,index)=>cluster.execute(await cluster.action({arguments:["/bin/sh","-c","echo $$"],salt:`behind-${index}`}))));
 const pids=runs.map(run=>{expect(run.response.status.code).toBe(0);return Number(Buffer.from(run.response.result.stdout_raw).toString("utf8"));});
 expect(lowered.length,"one lowering for each task").toBe(cases.units);expect(new Set(lowered)).toEqual(new Set(pids));
});
