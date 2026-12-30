/** 🏃️ Runs the TypeScript subjects of staffage test adapters outside the repo scheduler and prints their projections as JSON lines. Run: `<bun> styled-solids-scenarios.ts <out.json> <case> [scenario…]`. */
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const S = resolve(import.meta.dir, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const [out, name, ...wanted] = process.argv.slice(2);
const adapter = (await import(join(S, "🧪️tests", name!, "🟦️.ts"))).default;
const scenarios = adapter.scenarios as Record<string, { subject: (ctx: unknown) => Promise<{ projection: unknown }> }>;
const results: Record<string, unknown> = {};
let failed = 0;
for (const id of wanted.length > 0 ? wanted : Object.keys(scenarios)) {
  try {
    results[id] = (await scenarios[id]!.subject({})).projection;
    console.log("pass", id);
  } catch (error) {
    failed++;
    console.log("FAIL", id, (error as Error).message.slice(0, 1500));
  }
}
writeFileSync(out!, JSON.stringify(results));
process.exit(failed === 0 ? 0 : 1);
