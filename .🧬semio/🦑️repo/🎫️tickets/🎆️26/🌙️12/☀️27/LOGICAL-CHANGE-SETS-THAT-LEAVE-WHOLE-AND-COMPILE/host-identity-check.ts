/** 🤝️ Do the plan and the endpoint name the graph service by the same identity? Calls both functions of the given build folder with one held group; exit 0 agree, 1 disagree, 2 not loadable. Usage: bun host-identity-check.ts [build folder] */
import {join,resolve} from "node:path";
const build=resolve(process.argv[2]??"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const group={door:{digest:"d".repeat(64)},kernels:[{entry:"utility",digest:"e".repeat(64),loader:"f".repeat(64)}]};
const attempt=(run:()=>unknown):string=>{try{run();return"accepted";}catch(error){return String((error as Error).message);}};
try{
 const plan=await import(join(build,"🧭️invocation/🛰️plan/🟦️.ts")),host=await import(join(build,"🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs")),retention=await import(join(build,"🏛️sealed/🔀️partition/📌️retention/🟦️.ts"));
 const digest=retention.partitionGroupDigestV1(group),identity=plan.pinnedHostIdentityV1(group,group.door.digest,digest,"utility");
 const own=attempt(()=>host.validateHostPartitionIdentityV1(digest,digest,group.door.digest,group.door.digest,identity)),foreign=attempt(()=>host.validateHostPartitionIdentityV1(digest,digest,group.door.digest,group.door.digest,"0".repeat(64)));
 const agree=own==="accepted"&&foreign!=="accepted";
 console.log((agree?"AGREE":"DISAGREE")+" | plan names "+(identity===digest?"the partition":identity===group.door.digest?"the door":"something else")+" | own identity: "+own+" | foreign identity: "+foreign);
 process.exit(agree?0:1);
}catch(error){console.log("NOT LOADABLE | "+String((error as Error).message).slice(0,300));process.exit(2);}
