/** 🪆️ Contract: a request nested in a retained grant draws its memory from the free part of that grant's reservation (`hostNestedLeaseV1`), never from a lent grant and never more than the request needs, so a nested cargo must not wait for memory its own ancestor holds; the expectations come from an independent Python oracle (the lease replaced the earlier credit view that reduced the ancestors' reservations).
 * @see ./🐍️.py
 * @see ../🪆️nested-lease/🟦️.ts */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {hostNestedLeaseV1,readHostCapacityPolicyV1,type HostGrantV1} from "../../🟦️.ts";
import build from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};

const request=(megabytes:number)=>({minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0});
const policy=readHostCapacityPolicyV1(build.hostCapacity),share=policy.wait.nestedLeaseBasisPoints!,origin=1000000;
const grant=(id:string,reserved:number,extra:object={}):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:reserved,observedMegabytes:155,admittedAtMs:origin-10000,priority:"batch",pid:1,bootAtMs:0,retainReservation:true,session:"s",...extra}) as never;
const cases=[
 {grants:[{id:"a",reserved:6144},{id:"b",reserved:6144}],ancestors:["a"],need:2374,share},
 {grants:[{id:"a",reserved:6144},{id:"b",reserved:1000}],ancestors:["a","b"],need:9000,share},
 {grants:[{id:"a",reserved:6144},{id:"b",reserved:500},{id:"c",reserved:7000,lent:true}],ancestors:["a","b","c"],need:4000,share},
 {grants:[{id:"a",reserved:100}],ancestors:["a"],need:500,share},
 {grants:[{id:"a",reserved:6144},{id:"b",reserved:6144}],ancestors:["a","b"],need:6144,share},
 {grants:[{id:"a",reserved:6144},{id:"n",reserved:4000}],ancestors:["a"],need:3000,share,leases:[{reserved:4000,nestedIn:"a"}]},
];
const python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
test("the lease of a nested request equals the independent oracle",()=>{
 const done=Bun.spawnSync([python,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(cases))});
 expect(done.exitCode,new TextDecoder().decode(done.stderr)).toBe(0);
 const expected=JSON.parse(new TextDecoder().decode(done.stdout)) as ([string,number]|null)[];
 cases.forEach((row,at)=>{
  const ledger=row.grants.map(each=>grant(each.id,each.reserved,"lent" in each?{lentSinceMs:origin-5000}:{})),leases=(row.leases??[]).map(each=>grant("lease"+each.nestedIn,each.reserved,{nestedIn:each.nestedIn}));
  const lease=hostNestedLeaseV1(policy,{request:request(row.need),ancestors:ledger.filter(each=>row.ancestors.includes(each.id)),ledger:[...ledger,...leases]});
  expect(lease===undefined?null:[lease.ancestor,lease.megabytes],`case ${at}`).toEqual(expected[at]!);
 });
});
