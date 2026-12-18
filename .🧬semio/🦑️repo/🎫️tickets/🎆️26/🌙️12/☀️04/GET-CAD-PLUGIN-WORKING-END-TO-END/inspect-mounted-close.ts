import{readFileSync}from"node:fs";
import{resolve}from"node:path";
const root=resolve(import.meta.dir,"../../../../../../.."),file=resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts"),s=readFileSync(file,"utf8").split("\n");for(const [i,x] of s.entries())if(/stage="closed"|guardOwner=undefined|receiver\.guard=undefined|requireFixedFundedMountedParentCleanupFinalV1/.test(x))console.log(`${i+1}: ${x.slice(0,4000)}`);
