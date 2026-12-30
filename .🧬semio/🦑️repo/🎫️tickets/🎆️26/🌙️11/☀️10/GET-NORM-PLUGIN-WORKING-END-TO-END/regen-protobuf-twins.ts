import { writeFileSync, readFileSync } from "node:fs";
import { planTwins } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts";
const base = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any";
for (const plan of planTwins(base, ["protobuf"])) { const old = readFileSync(plan.path, "utf8"); if (old !== plan.text) { writeFileSync(plan.path, plan.text); console.log("wrote", plan.path.split("✳️any/")[1]); } }
