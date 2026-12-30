/** 🧷️ Holds a verified component source until stdin is released. */
import { holdRunSourceV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";
const source = await holdRunSourceV1(process.argv[2]!, "/Users/ueli/Documents/semio");
console.log("NEST_LEASED_SOURCE " + JSON.stringify(source));
process.stdin.resume();
await new Promise<void>(resolve => process.stdin.once("data", () => resolve()));
