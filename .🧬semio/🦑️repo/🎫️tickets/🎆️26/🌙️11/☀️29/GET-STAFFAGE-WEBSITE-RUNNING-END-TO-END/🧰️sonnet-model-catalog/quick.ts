/** Runs the quick scenarios of the model-catalog case directly (same checks as `repo test-file --level=quick`): bun quick.ts */
import adapter from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🟦️.ts";
let failed = 0;
const scenarios = (adapter as unknown as { scenarios: Record<string, { oracle: () => Promise<{ projection: { failures: string[]; ran: unknown[] } }> }> }).scenarios;
for (const [name, scenario] of Object.entries(scenarios)) {
  const t = performance.now();
  try {
    const verdict = (await scenario.oracle()).projection;
    if (verdict.failures.length > 0) { failed += 1; console.log(`[quick] ${name} RED ${verdict.failures.join(" | ")}`); }
    else console.log(`[quick] ${name} green (${verdict.ran.length} checks, ${Math.round(performance.now() - t)} ms)`);
  } catch (error) { failed += 1; console.log(`[quick] ${name} RED ${(error as Error).message}`); }
}
process.exitCode = failed === 0 ? 0 : 1;
