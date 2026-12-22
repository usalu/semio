import {resolve} from "node:path";
import {setTimeout} from "node:timers/promises";

const [root,digest] = process.argv.slice(2);
if (!root || !/^[a-f0-9]{64}$/.test(digest ?? "")) throw Error("Exact Flow checkout and digest required");
const snapshotPath = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const {withExistingCheckoutSnapshotV1} = await import(snapshotPath);
const controller = new AbortController();
for (const name of ["SIGINT","SIGTERM"] as const) process.once(name,()=>controller.abort());
await withExistingCheckoutSnapshotV1(process.cwd(),root,controller.signal,async snapshot=>{
 if (snapshot.digest !== digest) throw Error("Flow checkout digest changed");
 console.log(`Retained Flow checkout ${snapshot.digest}`);
 await setTimeout(1_800_000,undefined,{signal:controller.signal}).catch(error=>{if (!controller.signal.aborted) throw error;});
});
