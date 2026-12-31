/** 📏️ One snapshot preparation of the scratch checkout, as the front door runs it, with a child that ends at once: bun capture.ts <mirror> <directory> <label>. */
import {join} from "node:path";
import {writeFileSync} from "node:fs";

const [mirror,directory,label]=process.argv.slice(2) as [string,string,string];
const library=join(mirror,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const {snapshotRunV1}=await import(join(library,"🏗️build/📸️snapshot/🟦️.ts"));
const {storeGateV1}=await import(join(mirror,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts"));
const store=join(directory,"store"),root=join(directory,"live"),entry=join(directory,"child.ts");
await storeGateV1.settle(store);
writeFileSync(entry,"process.exit(0);\n");
process.stderr.write("[origin] "+label+" "+process.pid+" "+performance.timeOrigin+"\n");
const outcome=await snapshotRunV1({root,cwd:root,operation:["test-file","x"],arguments:["test-file","x"],entry,runtime:process.execPath,environment:{...process.env,SEMIO_SOURCE_SNAPSHOT_MODE:"on"},mode:"root"},
 {base:join(directory,"base"),store,heavyMembers:["🔌️plugins"],link:async()=>{},feed:async()=>undefined,notice:(line:string)=>process.stderr.write(line+"\n")});
process.stderr.write("[outcome] "+JSON.stringify({kind:outcome.kind,code:outcome.code})+" rss "+process.memoryUsage.rss()+"\n");
process.exit(0);
