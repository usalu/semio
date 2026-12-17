import{collectBuildOutputsV1,realBuildOutputsPortsV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🏗️build-outputs/🟦️.ts";
import{homedir}from"node:os";import{join}from"node:path";
const root=process.cwd(),t=Date.now();
const out=await collectBuildOutputsV1(root,realBuildOutputsPortsV1(root),{dryRun:true,signal:new AbortController().signal,advance:()=>{}});
console.log(JSON.stringify({ms:Date.now()-t,...out},null,1));
