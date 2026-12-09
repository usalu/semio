import {readFileSync,writeFileSync} from "node:fs";
import {CAPACITY_RUNTIME_FILE_V1,capacityRuntimeTextV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🟦️.ts";
const next=capacityRuntimeTextV1(),old=readFileSync(CAPACITY_RUNTIME_FILE_V1,"utf8");
console.log("RUNTIME",CAPACITY_RUNTIME_FILE_V1.slice(-60),old===next?"same":"differs "+old.length+"->"+next.length);
if(old!==next)writeFileSync(CAPACITY_RUNTIME_FILE_V1,next);
