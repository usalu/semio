import {writeFileSync} from "node:fs";
import {CAPACITY_RUNTIME_FILE_V1,capacityRuntimeTextV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🟦️.ts";
writeFileSync(CAPACITY_RUNTIME_FILE_V1,capacityRuntimeTextV1());
console.log("regenerated",String(CAPACITY_RUNTIME_FILE_V1));
