import {reachedFilesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts";
import {dirname,resolve} from "node:path";
const D=new Set<string>();const dir=dirname(resolve(process.argv[2]));const source=resolve(dir,process.argv[3]);
for(const f of reachedFilesV1(source,undefined,1024,dir,{tests:false,data:D})??[])if(!D.has(f))console.log(f.replace(/.*💻️os\//,""));
