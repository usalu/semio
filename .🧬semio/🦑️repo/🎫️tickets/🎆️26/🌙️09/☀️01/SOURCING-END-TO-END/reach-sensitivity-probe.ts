import {reachedFilesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts";
import {embeddedPathValuesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🔍️embedding/🟦️.ts";
import {pathSensitiveV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🔍️embedding/🟦️.ts";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
const [manifest]=process.argv.slice(2);
const text=readFileSync(manifest,"utf8"),rel=/^\s*path\s*=\s*"([^"]+)"/mu.exec(text.slice(text.indexOf("[lib]")))?.[1]??"src/lib.rs";
const dir=dirname(resolve(manifest)),source=resolve(dir,rel);
for(const limit of [4096]){for(const f of [source,...(reachedFilesV1(source,undefined,limit,dir)??[]).filter(p=>p.endsWith(".rs"))]){const n=embeddedPathValuesV1(readFileSync(f,"utf8"));if(n>0)console.log("  USE",n,f.slice(-90));}const r=reachedFilesV1(source,undefined,limit,dir);const v=r===undefined?undefined:[source,...r.filter(p=>p.endsWith(".rs"))].map(f=>embeddedPathValuesV1(readFileSync(f,"utf8"))).reduce((a,b)=>a+b,0);console.log(manifest.split("/").slice(-4).join("/"),limit,r===undefined?"TOO-LARGE":r.length,"embedded values",v);}

console.log("  SENSITIVE tests=true",pathSensitiveV1({source,manifest:dir,cwd:dir}).length>0,"tests=false",pathSensitiveV1({source,manifest:dir,cwd:dir,tests:false}).length>0);
