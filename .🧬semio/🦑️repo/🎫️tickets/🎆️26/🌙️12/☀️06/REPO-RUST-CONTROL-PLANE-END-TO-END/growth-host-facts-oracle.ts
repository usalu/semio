/** 🌡️ TypeScript oracle of the native growth host facts: the free-memory floor, the interactive reserve and the holdable memory of hosts of several sizes under the host-capacity policy, from `hostFloorMegabytesV1`, `hostInteractiveReserveMegabytesV1` and `hostHoldableMegabytesV1`.
 * Run: node --experimental-transform-types growth-host-facts-oracle.ts
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const library = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library");
const decision = await import(join(framework, "🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts"));
const ceiling = await import(join(framework, "🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts"));
const out = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🌱️growth/🧪️tests/🧫️fixtures/🔣️.json");
const policy = JSON.parse(readFileSync(join(library, "🏗️build/🔣️policy.json"), "utf8")).hostCapacity;
const rows = [4096, 8192, 12288, 16384, 24576, 32768, 65536, 131072].map((totalMegabytes) => {
  const host = { totalMegabytes };
  const floorMegabytes = decision.hostFloorMegabytesV1(policy, host), interactiveReserveMegabytes = decision.hostInteractiveReserveMegabytesV1(policy, host);
  const holdableMegabytes = ceiling.hostHoldableMegabytesV1({ totalMegabytes, floorMegabytes, interactiveReserveMegabytes, budgetBasisPoints: policy.memory.budgetBasisPoints });
  return { totalMegabytes, floorMegabytes, interactiveReserveMegabytes, budgetBasisPoints: policy.memory.budgetBasisPoints, holdableMegabytes };
});
writeFileSync(out, JSON.stringify({ version: 1, description: "Host facts of growth hosts of several sizes under the host-capacity policy, from the TypeScript functions (`growth-host-facts-oracle.ts` of the REPO-RUST-CONTROL-PLANE-END-TO-END ticket).", hosts: rows }, null, 1) + "\n");
console.log(rows.length);
