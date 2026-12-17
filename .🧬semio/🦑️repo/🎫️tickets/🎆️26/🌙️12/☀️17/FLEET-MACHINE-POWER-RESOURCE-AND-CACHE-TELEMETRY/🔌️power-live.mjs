import {writeFileSync} from "node:fs";
import {readFleetPowerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🔌️power/🟨️.mjs";
const result = readFleetPowerV1({storeRoot: "/Users/Shared/semio-store"});
writeFileSync(process.argv[2], JSON.stringify(result, null, 2));
console.log(JSON.stringify({observers: result.observers, machines: result.machines, outlets: result.outlets.length}));
