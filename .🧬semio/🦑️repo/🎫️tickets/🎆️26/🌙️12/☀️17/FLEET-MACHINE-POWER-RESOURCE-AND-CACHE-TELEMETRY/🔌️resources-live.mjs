import {mkdirSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {readFleetResourcesV1,sampleLocalResourcesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🌡️resources/🟨️.mjs";

const out=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated");
mkdirSync(out,{recursive:true});
const started=performance.now(),fleet=await readFleetResourcesV1({storeRoot:"/Users/Shared/semio-store"}),local=await sampleLocalResourcesV1();
writeFileSync(join(out,"resources-live.json"),JSON.stringify({elapsedMs:Math.round(performance.now()-started),fleet,local},null,1));
const gib=value=>value===null?"-":(value/2**30).toFixed(1);
console.log("origin\tbusy\tused/total GiB\tfresh");
for(const [origin,machine] of Object.entries(fleet.machines))console.log(`${origin}\t${machine.cpu.busy===null?"-":Math.round(machine.cpu.busy*100)+"%"}\t${gib(machine.memory.usedBytes)}/${gib(machine.memory.totalBytes)}\t${machine.fresh}`);
console.log(`local\t${Math.round(local.cpu.busy*100)}%\t${gib(local.memory.usedBytes)}/${gib(local.memory.totalBytes)}\ttrue\npartial=${fleet.partial} machines=${Object.keys(fleet.machines).length}`);
