/** 🏷️ Prints the digest the cache program of this checkout's text must carry in its name (`rustc-wrapper-<digest>-…`): seals live's files into an empty folder of its own and removes it. usage, from the checkout root: bun wrapper-name.ts */
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const root=mkdtempSync(join(realpathSync(tmpdir()),"wrapper-name-"));
try{
 const launch=await import(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts"));
 for(const mode of["fleet","local"])console.log(mode,String(launch.ensureUnitCacheShimV1(root,undefined,undefined,process.platform,undefined,undefined,mode)).split("/").pop());
}finally{rmSync(root,{recursive:true,force:true});}
