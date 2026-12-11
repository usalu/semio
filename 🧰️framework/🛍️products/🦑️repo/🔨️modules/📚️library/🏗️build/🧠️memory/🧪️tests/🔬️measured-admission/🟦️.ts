/** 🔬️ Contract: the admission of one more owner charges in-flight owners by what they measurably hold once they are observed (older than the ramp), and by their estimate only as a cold prior; summed estimates of owners that hold little never block while the measured headroom fits. Oracle: an independent Python model of the same law over the vector.
 * @see ../../🟨️.mjs `graphOwnerAdmissionV1` */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import vector from"./🔣️.json"with{type:"json"};
import{graphOwnerAdmissionV1,GRAPH_MEMORY_POLICY_V1}from"../../🟨️.mjs";

const MB=1048576;

test("the shipped policy carries the measured-use constants of the vector",()=>{
 for(const[key,value]of Object.entries(vector.policy))expect(GRAPH_MEMORY_POLICY_V1[key as keyof typeof GRAPH_MEMORY_POLICY_V1],key).toBe(value);
});

test("every row of the vector is decided as the independent model decides it",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as boolean[];
 vector.rows.forEach((row,index)=>{
  const actual=graphOwnerAdmissionV1({headroom:row.headroomMegabytes*MB,running:row.running,learned:row.learned,estimate:row.estimateMegabytes*MB,inflight:row.inflight.map(owner=>({estimate:owner.estimateMegabytes*MB,taken:owner.takenMegabytes*MB,...("ageMilliseconds"in owner?{ageMilliseconds:owner.ageMilliseconds}:{})}))});
  expect(actual,row.name).toBe(row.expect);expect(model[index],row.name).toBe(row.expect);
 });
});
