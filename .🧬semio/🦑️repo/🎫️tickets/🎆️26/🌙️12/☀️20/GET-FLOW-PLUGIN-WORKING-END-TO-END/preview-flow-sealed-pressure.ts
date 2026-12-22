import {reclaimSealedModulesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🏛️seal/🟦️.ts";

const root=process.argv[2];
if(!root?.startsWith("/")||!root.endsWith("/m/u"))throw Error("Exact mounted compiler unit-cache path required");
const result=await reclaimSealedModulesV1(root,{dryRun:true,needBytes:1400*1024*1024});
console.log(JSON.stringify(result));
