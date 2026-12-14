import {repositoryCacheBudgetV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
const w="/Users/ueli/Documents/semio";
const b=repositoryCacheBudgetV1(w);
const r=b.partitions.rust;
console.log(JSON.stringify({dir:r.directory,fs:r.filesystemBytes,cap:r.capacityBytes,lease:repositoryLeaseDirectoryV1(w)}));
