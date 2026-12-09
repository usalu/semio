import {acquirePartitionGroupV1,partitionGroupV1,releasePartitionPinV1,withPartitionStoreV1} from "../../🔀️partition/📌️retention/🟦️.ts";
import {sealedPolicyV1} from "../../🟦️.ts";
const [role,root,groupText,count]=process.argv.slice(2),policy={...sealedPolicyV1,quietMilliseconds:0,maximumBytes:1,keepPrevious:0};
if(!role||!root||!groupText)throw Error("Role, root and group required");
const group=JSON.parse(groupText) as {door:never;kernels:never[]};
if(role==="hog"){withPartitionStoreV1(root,policy,()=>{process.stdout.write("held\n");Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,Number(count));});process.stdout.write("done\n");}
else{let released=0;for(let index=0;index<Number(count);index++){const admission=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(group.door,group.kernels),policy);if(releasePartitionPinV1(root,admission.token,policy,{deadlineMilliseconds:60_000}))released++;}process.stdout.write(JSON.stringify({released})+"\n");}
