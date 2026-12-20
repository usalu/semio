/** 📸️ Writes the mended snapshot of the store (replay of the retained journal, running head of a held batch) as `snapshots/<origin>/<hlc>.json` through the compaction's own `snapshotV1`.
 * Usage: bun snapshot-write.ts <store> <origin> */
import {snapshotV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts";
const [store,origin]=process.argv.slice(2);
console.error(JSON.stringify(await snapshotV1(store!,origin!,undefined,event=>{if(event.event!=="progress")console.error(JSON.stringify(event));})));
