import {repositoryStrictStorageV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🟦️.ts";
import {readAuthoredNxCacheDirectoryV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/🟦️.ts";
const w=process.argv[2];console.log(repositoryStrictStorageV1(w).directory);
try{console.log(readAuthoredNxCacheDirectoryV1(w,JSON.parse(require("fs").readFileSync(w+"/nx.json","utf8")).cacheDirectory))}catch(e){console.log(String(e).slice(0,500))}
