import {readFileSync} from "node:fs";
import {join} from "node:path";
import {requestHostStatusV1,retireHostServiceV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs";

const root=process.cwd();
const id="20261217T060804424Z-66016-glj6xh";
const run=JSON.parse(readFileSync(join(root,".cache","f","runs",id,"run.json"),"utf8"));
if(run.id!==id||run.command!=="repo run @semio-tech/cad-cad-rs:build"||run.state!=="cancelled"||run.exitCode!==130||run.signal!==2)throw Error("Exact cancelled CAD run required");
const implementation="307dac06bc4de2b79025c6196fac33916be3de328d5b53d2213cd0e0b151529a",only=66202;
let inspected=false;
const status=async(input:Parameters<typeof requestHostStatusV1>[0])=>{
 const row=await requestHostStatusV1(input);
 if(!inspected){
  if(!row||row.pid!==only||row.identity?.root!==root||row.clients!==1||row.queue!==0||row.inFlight!==0||row.sliceWorkers?.length!==0||!(row.reload?.sinceMs>=run.startedAtMs&&row.reload?.sinceMs<=run.finishedAtMs))throw Error("Exact idle graph of the cancelled CAD run required");
  inspected=true;
 }
 return row;
};
const result=await retireHostServiceV1({root,implementation,only,status});
console.log(JSON.stringify(result));
if(!result.retired)process.exitCode=1;
