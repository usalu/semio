import { writeFileSync, readFileSync } from "node:fs";
import { planTwins } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts";
const [base, mode, ...langs] = process.argv.slice(2);
const plans = planTwins(base, langs as never);
console.log(plans.length, "plans");
for (const plan of plans) {
  const old = readFileSync(plan.path, "utf8");
  if (old === plan.text) continue;
  console.log(mode === "write" ? "wrote" : "drift", plan.path.replace(base, ""));
  if (mode === "write") writeFileSync(plan.path, plan.text);
}
