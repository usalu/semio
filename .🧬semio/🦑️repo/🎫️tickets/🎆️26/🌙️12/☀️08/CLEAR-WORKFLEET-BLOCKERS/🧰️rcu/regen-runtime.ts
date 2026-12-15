import {writeFileSync} from "node:fs";
import {FLEET_RUNTIME_FILE_V1,fleetRuntimeTextV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/🗜️runtime/🟦️.ts";
writeFileSync(FLEET_RUNTIME_FILE_V1,fleetRuntimeTextV1());
console.log("written",FLEET_RUNTIME_FILE_V1);
