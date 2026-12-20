import {mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {startRemoteCacheServerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
const base=mkdtempSync(join(tmpdir(),"rcache-cpu-"));
const server=await startRemoteCacheServerV1({directory:join(base,"cache"),host:"127.0.0.1",port:Number(process.argv[2]??17094),maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{read:"t",write:"t"},validation:"off"});
console.log("listening",server.url);
setTimeout(()=>process.exit(0),Number(process.argv[3]??30)*1000);
