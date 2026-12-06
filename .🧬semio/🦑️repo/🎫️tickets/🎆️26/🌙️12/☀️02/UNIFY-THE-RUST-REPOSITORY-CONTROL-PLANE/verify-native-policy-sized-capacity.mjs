import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const [root, ajv] = process.argv.slice(2);
const framework=resolve(root,"🧰️framework");
const base=resolve(framework,"🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const selection=resolve(base,"🎫️gate/🚪️selection");
const load=path=>JSON.parse(readFileSync(path,"utf8"));
const mod=path=>import(pathToFileURL(path).href);
const { default:Ajv }=await mod(ajv);
const { evaluateHostCapacityV1, withUnmanagedHostV1, planHostCapacityV1, sizeHostRequestV1 }=await mod(resolve(base,"📏️decision/🟦️.ts"));
const policy=load(resolve(framework,"🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).hostCapacity;
const schema=load(resolve(selection,"🧬️schema/🔣️.json"));
const rows=load(resolve(selection,"🧪️tests/plan-policy.json"));
const validate=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PolicyCase"});
const now=1_000_000;
for(const row of rows){
  assert.equal(validate(row),true,JSON.stringify(validate.errors));
  const host={version:1,atMs:now,platform:"darwin",cores:row.cores,totalMegabytes:row.total,availableMegabytes:row.available,
    pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:250000,attachedImages:0};
  const request=sizeHostRequestV1(policy,{id:"pending-1234",operation:row.operation,preferredJobs:row.wantedJobs});
  const waiter={request,arrivedAtMs:now,pid:1,startMs:now-50};
  const result=evaluateHostCapacityV1(policy,withUnmanagedHostV1(host,[]),[],[waiter],now).decisions[0];
  const plan=result.verdict==="admit"?planHostCapacityV1(policy,host,request,result.jobs):null;
  const evidence={jobs:result.jobs,cpu:plan?.cpu,booked:result.reservedMegabytes,fixed:plan?.fixedMegabytes,
    variable:plan?.memoryMegabytes,minimum:request.minimumMegabytes??(request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes),reason:result.reason};
  assert.deepEqual(evidence,Object.fromEntries(Object.keys(evidence).map(key=>[key,row[key]])),row.name);
}
console.log("Policy grant Ajv/retained evaluator vectors " + rows.length);
