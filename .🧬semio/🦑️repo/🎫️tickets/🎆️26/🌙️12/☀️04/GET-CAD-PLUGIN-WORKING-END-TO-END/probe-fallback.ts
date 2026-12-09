import{acquirePartitionGroupV1,partitionUsableV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import{repositoryCommandKernelKeyV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧭️selection/🟦️.ts";
import{sealedPolicyV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
import kernelSchema from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧭️selection/🧬️schema/🔣️.json"with{type:"json"};
const root="/Users/ueli/Documents/semio",base="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/";
const kernels=Object.values(kernelSchema.properties.kernels.const).map(p=>repositoryCommandKernelKeyV1(base+p));
const door=repositoryCommandKernelKeyV1("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚪️entry/🟦️.ts");
console.log(door.slice(-30),kernels.map(k=>k.slice(-30)));
try{const r=acquirePartitionGroupV1(root,door,kernels,undefined,sealedPolicyV1);console.log("ok",r.missing,r.committed);}catch(e){console.log("ERR",String(e))}
