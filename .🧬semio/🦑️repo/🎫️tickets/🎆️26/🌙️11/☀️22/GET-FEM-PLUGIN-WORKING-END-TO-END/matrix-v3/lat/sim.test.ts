import { it } from "vitest";
import { readFileSync } from "node:fs";
import { decodePackValue } from "C:/semio/🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
const vs = JSON.parse(readFileSync("C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/lat/viewstates.json", "utf8"));
it("dec", () => {
  for (const v of vs) { const d: any = decodePackValue(new Uint8Array(v)); console.log("KEYS", Object.keys(d).join(","), "rows", d.treeViewportRows); console.log(JSON.stringify(d.treeWindows, (k, x) => typeof x === "bigint" ? Number(x) : x)); }
});
