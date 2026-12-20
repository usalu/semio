/** 🧮️ A dependencies partition grown inside its declared growth ceiling stays consistent with the global budget: the budget reads the grown capacity from the receipt, every other partition (the Products charge cap included) keeps its own, and the plan never grows beyond the ceiling; the expected capacities come from an independent Python model. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync,realpathSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryCacheBudgetV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import policy from "../../../../💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import schema from "../../🚦️concurrent/🧬️schema/🔣️.json" with {type:"json"};
import {concurrentGrowthV1} from "../../🚦️concurrent/🟦️.ts";

const GiB=1073741824,growth=schema.$defs.Protocol.const.admission.growth;
const oracle=`import json,sys
d=json.loads(sys.argv[1]);out=[]
for c in d["cases"]:
    cap=c["receipt"]
    out.append({"dependencies":cap,"productsArtifact":d["productsReceipt"]-1048576,"headroom":d["headroom"]-0})
print(json.dumps(out))`;

test("grown receipts inside [declared, ceiling] are the capacity of the dependencies partition and leave the Products cap and the headroom untouched",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"dgb-"))),products=16106127360,declared=policy.partitions.dependencies.capacityBytes;
 try{
  const cases=[declared,declared+growth.stepBytes,declared+2*growth.stepBytes,growth.maximumBytes].map(receipt=>({receipt}));
  const set=(id:string,bytes:number)=>{mkdirSync(join(root,".cache/b",id),{recursive:true});writeFileSync(join(root,".cache/b",id,"image.json"),JSON.stringify({version:1,maximumPhysicalBytes:bytes}));};
  set("p",products);
  const first=(()=>{set("d",declared);return repositoryCacheBudgetV1(root);})();
  const run=spawnSync("python3",["-I","-c",oracle,JSON.stringify({cases,productsReceipt:products,headroom:first.headroomBytes})],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as {dependencies:number;productsArtifact:number;headroom:number}[];
  cases.forEach((row,index)=>{
   set("d",row.receipt);const budget=repositoryCacheBudgetV1(root);
   expect(budget.partitions.dependencies.capacityBytes,String(row.receipt)).toBe(expected[index]!.dependencies);
   expect(budget.partitions.products.maximumArtifactBytes,String(row.receipt)).toBe(expected[index]!.productsArtifact);
   expect(budget.headroomBytes,String(row.receipt)).toBe(expected[index]!.headroom);
  });
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the growth plan never goes beyond the declared ceiling",()=>{
 expect(concurrentGrowthV1({capacityBytes:growth.maximumBytes,freeBytes:0,requiredBytes:5*GiB,hostFreeBytes:200*GiB,hostFloorBytes:24*GiB})).toEqual({kind:"none",reason:"maximum"});
 const plan=concurrentGrowthV1({capacityBytes:growth.maximumBytes-GiB,freeBytes:0,requiredBytes:GiB/2,hostFreeBytes:200*GiB,hostFloorBytes:24*GiB});
 expect(plan.kind==="grow"&&plan.toBytes<=growth.maximumBytes).toBe(true);
});
