/** 🧮 Compare authored neutral Cargo request rows with the retained implementation and Ajv. */
import {readFileSync,writeFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
import Ajv from "ajv";
const root=process.cwd(),host="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity",library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const load=(p:string)=>import(pathToFileURL(root+"/"+p).href);
const decision=await load(host+"/📏️decision/🟦️.ts"),estimate=await load(host+"/📐️estimates/🟦️.ts"),cargo=await load(host+"/🦀️cargo-grant/🟦️.ts"),policy=(await load(library+"/🌡️host-capacity/🎛️control/🟦️.ts")).BUILD_HOST_CAPACITY_POLICY_V1;
const schema=JSON.parse(readFileSync(root+"/"+host+"/🧬️schema/🔣️.json","utf8")),ajv=new Ajv({strict:false});ajv.addSchema(schema,"host");
const fixture=root+"/"+host+"/📏️decision/🧭️run/🧪️tests/cargo-tools.json",data=JSON.parse(readFileSync(fixture,"utf8"));
const requireSchema=(name:string,value:unknown)=>{const check=ajv.getSchema("host#/definitions/"+name);if(!check||!check(value))throw Error(name+": "+JSON.stringify(check?.errors));};
for(const row of data.cases){
 requireSchema("EstimateStore",row.store);
 const env={...row.environment,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:String(row.totalMegabytes),SEMIO_HOST_CAPACITY_CORES:String(row.cores)};
 const hostSample={totalMegabytes:row.totalMegabytes},lineage=cargo.cargoGrantLineageV1(row.args),preferredJobs=cargo.cargoGrantJobsV1(row.args,env,row.cores);
 const base=decision.sizeHostRequestV1(policy,{id:"cargo-test-identity",operation:"cargo",host:hostSample,environment:env,preferredJobs,kinds:["build"]});
 const capacity=Math.max(0,row.totalMegabytes-decision.hostFloorMegabytesV1(policy,hostSample)),measured=estimate.hostClassBoundV1(policy,row.store,lineage,row.nowMs).source==="measured",learned=estimate.estimateHostRatioV1(policy,row.store,lineage,row.nowMs);
 const scaled=estimate.scaleHostRequestV1(policy,base,learned.ratioBasisPoints,capacity),ramped=estimate.rampHostRequestV1(base,scaled,learned,measured),request=cargo.boundCargoRequestV1(ramped,Math.floor(capacity*policy.estimates.maximumShareBasisPoints/10000));
 const one=decision.planHostCapacityV1(policy,hostSample,request,1),preferred=decision.planHostCapacityV1(policy,hostSample,request,request.preferredJobs);
 for(const v of [base,scaled,ramped,request])requireSchema("Request",v);for(const v of [one,preferred])requireSchema("Plan",v);
 const result={lineage,preferredJobs,learned,measured,base,scaled,ramped,request,one,preferred};
 if(process.argv.includes("--write"))row.expected=result;else if(JSON.stringify(row.expected)!==JSON.stringify(result))throw Error(row.id+": "+JSON.stringify({actual:result,expected:row.expected}));
}
if(process.argv.includes("--write"))writeFileSync(fixture,JSON.stringify(data,null,2)+"\n");
console.log(JSON.stringify({cases:data.cases.length,fixtureSha256:createHash("sha256").update(readFileSync(fixture)).digest("hex"),schema:"Ajv EstimateStore/Request/Plan"}));
