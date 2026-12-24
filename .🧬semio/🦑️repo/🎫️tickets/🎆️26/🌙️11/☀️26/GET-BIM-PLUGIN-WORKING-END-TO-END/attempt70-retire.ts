/** 🔚️ Retires one managed checkout snapshot the way the tool does (refused while held).
 * usage: repo tools exec --light bun -- <this file> <snapshot-id> */
import {resolve} from "node:path";
import {retireCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

console.log("retired", await retireCheckoutSnapshotV1({workspace: resolve(import.meta.dirname, "../../../../../../.."), id: process.argv[2]!}));
