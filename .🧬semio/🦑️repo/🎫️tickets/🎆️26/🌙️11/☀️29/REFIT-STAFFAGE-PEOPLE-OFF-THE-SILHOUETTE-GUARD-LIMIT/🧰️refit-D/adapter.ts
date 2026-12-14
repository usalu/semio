/** 🔌️ The scenarios of one staffage test case run outside the suite runner of the repo, for the hours in which that runner ends a long case with `ResourceLoanDeadlineExhausted`: `bun adapter.ts <case> [scenario…]` loads the adapter of `🧪️tests/🧊️<case>/🟦️.ts`, runs the subject and the oracle of every scenario (or of the named ones) and holds their projections against each other, as the differential mode of the case does. A scenario passes when neither side throws and both projections are equal. Exit code 1 when a scenario fails.
 *
 * @see ../../../../../../../../🧰️framework/🔨️modules/🧪️test/🔌️adapter/🟦️.ts */
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";

const S = process.env.S!;
const [name, ...asked] = process.argv.slice(2);
const adapter = (await import(join(S, "🧪️tests", `🧊️${name}`, "🟦️.ts"))).default as { scenarios: Record<string, { subject: () => unknown; oracle: () => unknown }> };
const plain = (value: unknown): unknown => JSON.parse(JSON.stringify(value ?? null));
let failed = 0;
for (const id of asked.length > 0 ? asked : Object.keys(adapter.scenarios)) {
  const started = Date.now();
  let verdict = "passed";
  try {
    const subject = plain(((await adapter.scenarios[id]!.subject()) as { projection: unknown }).projection);
    const oracle = plain(((await adapter.scenarios[id]!.oracle()) as { projection: unknown }).projection);
    if (!isDeepStrictEqual(subject, oracle)) verdict = `FAILED: the projections differ (subject ${JSON.stringify(subject).slice(0, 400)} against oracle ${JSON.stringify(oracle).slice(0, 400)})`;
  } catch (error) {
    verdict = `FAILED: ${String((error as Error).message ?? error).slice(0, 1200)}`;
  }
  if (verdict !== "passed") failed++;
  console.log(`scenario ${id}: ${verdict} (${Math.round((Date.now() - started) / 1000)} s)`);
}
console.log(`adapter ${name}: ${failed === 0 ? "all scenarios passed" : `${failed} scenarios FAILED`}`);
process.exit(failed === 0 ? 0 : 1);
