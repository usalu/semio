import { policyArgSetterScan } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧩️plugin-consistency/🧷️arg-setters/🟦️.ts";
const { breaches, skipped } = policyArgSetterScan(process.cwd());
for (const b of breaches) console.log(`${b.scope}:${b.line} ${b.summary!.replace(/^.*? sets/, "sets")}`);
console.log("skipped", skipped, "breaches", breaches.length);
