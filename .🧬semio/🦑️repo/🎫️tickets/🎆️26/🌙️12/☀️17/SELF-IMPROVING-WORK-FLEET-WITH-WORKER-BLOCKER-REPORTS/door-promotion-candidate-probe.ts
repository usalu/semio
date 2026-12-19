import{promoteLiveTreeV1,discardStagedLiveTreeV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts";
import{partitionEntryKeysV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📍️establish/🟦️.ts";
import{createNxAuthorizerReadSessionV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{partitionGroupV1,partitionGroupDigestV1,pinPartitionCandidateV1,releasePartitionPinV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import{runCandidateDoorV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/✅️verification/🏃️promote/🟦️.ts";
import{sealedEntryOfV1,sealedPolicyV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
const root=process.cwd(),keys=partitionEntryKeysV1(),generation=createNxAuthorizerReadSessionV1(1<<30),env={...process.env,SEMIO_LANGUAGE:"en"};
const staged=new Map<string,any>();
for(const entry of [keys.door,...keys.kernels]){const r=await promoteLiveTreeV1(root,entry,env,t=>process.stderr.write(t),undefined,{stage:true,generation,current:true});console.log(entry.split("/").slice(-2).join("/"),r.status,r.pointer?.digest.slice(0,8));if(r.pointer)staged.set(entry,r);}
const pointer=(e:string)=>staged.get(e)?.pointer;
const group=partitionGroupV1(pointer(keys.door),keys.kernels.map(pointer));
const pin=pinPartitionCandidateV1(root,group,sealedPolicyV1);console.log("pin",pin!==undefined);
if(pin){const status=await runCandidateDoorV1(root,["repo","leases","status"],env,sealedPolicyV1,{store:sealedEntryOfV1(root,keys.door,sealedPolicyV1),pointer:pointer(keys.door),pin,pinned:partitionGroupDigestV1(group)});console.log("status",status);releasePartitionPinV1(root,pin,sealedPolicyV1);}
for(const[entry,r]of staged)try{await discardStagedLiveTreeV1(root,entry,r);}catch{}
