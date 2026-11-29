import {readFileSync} from "node:fs";
import buildPolicy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {decideHostCapacityV1,readHostCapacityPolicyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),input=JSON.parse(readFileSync(process.argv[2]!,"utf8"));
const foreign=process.argv[3]===undefined?input.host.unmanagedMegabytes??input.evaluation.unmanagedMegabytes:Number(process.argv[3]);
const host={...input.host,unmanagedMegabytes:foreign},at=input.host.atMs;
const grants=input.grants.map((grant:Record<string,unknown>)=>({...grant}));
const result=decideHostCapacityV1(policy,host,grants,input.waiters,at);
const charges=grants.map((grant:{operation:string;reservedMegabytes:number;observedMegabytes:number})=>`${grant.operation}:${grant.reservedMegabytes}/${grant.observedMegabytes}`).join(" ");
const verdicts=new Map<string,number>();for(const row of result.decisions)verdicts.set(row.verdict+"/"+row.reason,(verdicts.get(row.verdict+"/"+row.reason)??0)+1);
console.log(JSON.stringify({foreign,grants:charges,unrealized:result.unrealizedMegabytes,headroom:result.headroomMegabytes,binding:result.binding,verdicts:Object.fromEntries(verdicts)}));
