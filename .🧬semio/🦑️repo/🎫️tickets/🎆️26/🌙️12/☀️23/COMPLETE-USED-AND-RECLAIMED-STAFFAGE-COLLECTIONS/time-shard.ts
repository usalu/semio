/** ⏱️ Runs one silhouette shard directly, with its time per asset: `$BUN time-shard.ts <number from 1> [subject|oracle]`. */
import { join, resolve } from "node:path";
const STAFFAGE = resolve(import.meta.dir, "../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const { shardScenarios } = await import(join(STAFFAGE, "🧪️tests/🧊️catalog-silhouette/🟦️.ts"));
const scenarios = shardScenarios(Number(process.argv[2]) - 1) as Record<string, Record<string, () => Promise<unknown>>>;
for (const [name, phases] of Object.entries(scenarios)) for (const phase of process.argv[3] ? [process.argv[3]] : ["subject", "oracle"]) {
  const started = performance.now();
  try { await phases[phase]!(); console.log(`${name} ${phase} ok ${((performance.now() - started) / 1000).toFixed(0)} s`); }
  catch (error) { console.log(`${name} ${phase} FAILED ${error instanceof Error ? error.message.slice(0, 1500) : error}`); }
}
