/** Runs one shard of the model sweep directly, with the same unit code and the same ledger as `repo test-file`: bun direct.ts <shard 1..N> (set SEMIO_STAFFAGE_MODEL_LEDGER); exit 0 when every unit is green. */
import { shardScenarios } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🟦️.ts";
const n = Number(process.argv[2]);
process.env.SEMIO_STAFFAGE_MODEL_ROUTE ??= "direct";
const started = performance.now();
try {
  const verdict = await shardScenarios(n - 1)["asset-model-sets"].oracle();
  console.log(`[direct] shard ${n} green ${Math.round((performance.now() - started) / 1000)} s ${JSON.stringify(verdict.projection.ran?.length ?? "")}`);
} catch (error) {
  console.log(`[direct] shard ${n} red: ${(error as Error).message}`);
  process.exitCode = 1;
}
