import { fileURLToPath } from "node:url";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url)).replace(/[/\\]$/u, "");
const module = new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts", import.meta.url);
const { retireCheckoutSnapshotV1 } = await import(module.href);
const failed = new Set(["d23e1963074d", "c3ece42be0d6", "327ed32986bf", "dcd02231e687", "52846069cb93", "8bfaeed79ab4"]);
const selected = process.argv.slice(2);
if (selected.length === 0 || selected.some(id => !failed.has(id))) throw Error("Only an obsolete source cut from a failed ticket run can be retired");
for (const id of new Set(selected)) console.log(JSON.stringify({ id, retired: await retireCheckoutSnapshotV1({ workspace, id }) }));
