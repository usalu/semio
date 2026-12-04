import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=resolve(process.argv[2]??".");
const scheduler=pathToFileURL(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🟦️.ts"));
const {semioInventoryV1}=await import(scheduler.href);
const started=performance.now(),rows=await semioInventoryV1(root),digest=createHash("sha256");
for(const row of rows)digest.update(row).update("\0");
console.log(JSON.stringify({paths:rows.length,sha256:digest.digest("hex"),milliseconds:Math.round(performance.now()-started)}));
