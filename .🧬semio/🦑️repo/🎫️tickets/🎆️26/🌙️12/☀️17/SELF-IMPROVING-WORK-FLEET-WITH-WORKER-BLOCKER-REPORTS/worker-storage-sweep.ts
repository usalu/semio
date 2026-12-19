import {mkdtempSync,mkdirSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryStrictStorageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🟦️.ts";
import {repositoryCacheBudgetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {pinHostFreeBytesForSizingV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts";
const root=mkdtempSync(join(tmpdir(),"sweep-"));mkdirSync(join(root,".cache","b"),{recursive:true});
for(const gib of [6,8,10,10.4,11,12,16,20,25,30,40,60,100,200]){
 pinHostFreeBytesForSizingV1(Math.floor(gib*2**30));
 try{const b=repositoryCacheBudgetV1(root).partitions.rust.capacityBytes,s=repositoryStrictStorageV1(root).capacityBytes;console.log(gib,b/2**30,s/2**30,b===s?"ok":"MISMATCH");}catch(e){console.log(gib,"ERR",(e as Error).message.slice(0,120));}
}
import {pinnedCapacityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
for(const gib of [10,16,20,30,50]){pinHostFreeBytesForSizingV1(Math.floor(gib*2**30));const b=repositoryCacheBudgetV1(root);
 for(const [id,d] of Object.entries(policy.partitions) as any){if(id==="darwinCompilerParent")continue;const want=pinnedCapacityV1(repositoryPartitionBaseDirectoryV1(root,id as any),d.capacityBytes,d.hostSharePercent,d.needBytes?.[process.platform]??0);const got=(b.partitions as any)[id].capacityBytes;if(want!==got)console.log("PARTITION MISMATCH",gib,id,want/2**30,got/2**30);}}
