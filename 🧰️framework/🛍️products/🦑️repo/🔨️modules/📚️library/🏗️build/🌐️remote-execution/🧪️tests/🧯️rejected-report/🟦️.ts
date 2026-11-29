/** 🧯️ Contract: a result the scheduler rejects (HTTP 4xx, for example a refusal cause its schema does not know) is answered at once by a failed report, so the action is rescheduled or failed back within a heartbeat instead of waiting for the lease of the worker to run out. */
import {afterEach,expect,test} from "bun:test";
import {startClusterV1,textOfV1,type ClusterV1} from "../🧰️cluster/🟦️.ts";
import {remoteExecutionHostPropertiesV1} from "../../🟦️.ts";

const clusters:ClusterV1[]=[];
afterEach(async()=>{for(const cluster of clusters.splice(0))await cluster.stop();});

test("a rejected result is replaced by a failed report: the action runs again within the lease instead of after it",async()=>{
 const cluster=await startClusterV1({workers:0});clusters.push(cluster);
 let rejected=0;
 const through=((input:Parameters<typeof fetch>[0],init?:Parameters<typeof fetch>[1])=>{
  const url=String(input);
  if(init?.method==="POST"&&/\/tasks\/[^/]+\/result$/u.test(url)&&rejected===0){rejected++;return Promise.resolve(new Response("Closed task result required\n",{status:400}));}
  return fetch(input,init);
 }) as typeof fetch;
 cluster.startWorker({name:"one",fetch:through});
 const action=await cluster.action({arguments:["/bin/sh","-c","echo ran"],platform:remoteExecutionHostPropertiesV1().map(row=>({...row}))});
 const started=Date.now(),run=await cluster.execute(action);
 expect(rejected).toBe(1);
 expect(run.response.status.code).toBe(0);
 expect(textOfV1(run.response.result.stdout_raw)).toBe("ran\n");
 expect(Date.now()-started,"the lease of this cluster is 6 s").toBeLessThan(5000);
 expect(cluster.events.some(line=>line.startsWith("retried")),cluster.events.join("\n")).toBe(true);
},30000);
