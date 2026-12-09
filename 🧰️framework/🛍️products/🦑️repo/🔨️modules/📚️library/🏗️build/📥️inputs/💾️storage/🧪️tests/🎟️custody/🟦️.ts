/**
 * 🎟️ Adapter of the custody case: the build graph retires optional headroom only inside acquired nonwaiting exclusive
 * maintenance. The subject runs `prepareBuildGraphOptionalHeadroomV1` on a recording image; the oracle restates the
 * decisions as SQL in SQLite after Ajv validated every committed row.
 *
 * @see ./🥒️.feature
 * @see https://sqlite.org/lang_expr.html
 * @see https://ajv.js.org/
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { Database } from "bun:sqlite";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { loadProductFunctionsV1 } from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";

const require = createRequire(import.meta.url);
const Ajv = require("ajv/dist/2020").default;
const VECTORS = "shared://🎟️custody/🔣️.json";
const REFUSAL = "Graph cache cannot admit original required publication headroom:";

type Row = { readonly id: string; readonly group: string; readonly acquired: boolean; readonly usedBytes: number; readonly availableBytes: number; readonly inventoryCalls: number; readonly deleted: number; readonly result: boolean | null; readonly failure: "headroom" | null };
type Vectors = { readonly caseSchema: object; readonly cases: readonly Row[] };
type Policy = { readonly lowWaterBytes: number; readonly minimumAvailableBytes: number };

const quota = schema.definitions.OptionalQuota;
const policy = quota.definitions.DefaultPolicy.const as Policy;

/** 🧫️ The committed rows of one scenario group, each valid under the closed row schema. */
function rows(ctx: AdapterContext, group: string): readonly Row[] {
  const vectors = JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
  const validate = new Ajv({ strict: true }).compile(vectors.caseSchema);
  for (const row of vectors.cases) assert.equal(validate(row), true, row.id);
  return vectors.cases.filter((row) => row.group === group);
}

/** 🎟️ One row run through the product function: what the recording image saw and what the function answered. */
async function observe(row: Row): Promise<unknown> {
  let held = false;
  let inventories = 0;
  let rechecks = 0;
  let deleted = 0;
  const events: string[] = [];
  const control = {};
  const due = row.usedBytes > policy.lowWaterBytes || row.availableBytes < policy.minimumAvailableBytes;
  const retired = row.acquired && due && row.usedBytes > 0 ? 1 : 0;
  const image = {
    root: "/graph",
    recheck: async () => { rechecks++; },
    withExclusiveMaintenance: async (request: unknown, body: Function) => {
      assert.deepEqual(request, { version: 1, wait: false });
      events.push("acquire");
      if (!row.acquired) return { acquired: false };
      held = true;
      try { return { acquired: true, value: await body({}, { control }) }; } finally { held = false; events.push("release"); }
    },
  };
  const ports = {
    validateJsonSchemaSubset,
    quotaSchema: quota,
    schema,
    repositoryCachePartitionNativeImageV1: (actual: unknown) => { assert.equal(actual, image); return image; },
    retireOptionalGraphHeadroomV1: async (actual: unknown, custody: { control: unknown }, request: { minimumAvailableBytes: number }) => {
      assert.equal(held, true, row.id);
      assert.equal(actual, image);
      assert.equal(custody.control, control);
      assert.deepEqual(request, { minimumAvailableBytes: policy.minimumAvailableBytes });
      inventories++;
      deleted = retired;
      events.push("inventory");
      return Object.freeze({ retainedOptionalBytes: row.usedBytes - retired * row.usedBytes, availableBytes: row.availableBytes + retired * row.usedBytes, requiredAvailableBytes: request.minimumAvailableBytes, retiredBytes: retired * row.usedBytes, retiredFiles: retired });
    },
  };
  const run = (await loadProductFunctionsV1(new URL("../../🟨️.mjs", import.meta.url), ["prepareBuildGraphOptionalHeadroomV1"], ports)).prepareBuildGraphOptionalHeadroomV1;
  let failure: string | null = null;
  let result: unknown = null;
  try { result = await run(image, control, { minimumAvailableBytes: policy.minimumAvailableBytes }); } catch (error) { failure = (error as Error).message.startsWith(REFUSAL) ? "headroom" : (error as Error).message; }
  const inside = events.indexOf("inventory") > events.indexOf("acquire") && events.indexOf("release") > events.indexOf("inventory");
  return { id: row.id, inventories, deleted, result: failure === null ? result : null, failure, rechecks, held, custody: inventories === 0 ? "deferred" : inside ? "inside" : "outside" };
}

/** 🗄️ The same decisions as SQL, checked against the committed expectation of each row. */
function decide(rows: readonly Row[]): unknown {
  const database = new Database(":memory:");
  try {
    return rows.map((row) => {
      const decided = database.query("SELECT inventories, deleted, CASE WHEN inventories = 1 AND ?4 + deleted * ?2 < ?5 THEN 1 ELSE 0 END AS refused FROM (SELECT ?1 AS inventories, CASE WHEN ?1 = 1 AND (?2 > ?3 OR ?4 < ?5) AND ?2 > 0 THEN 1 ELSE 0 END AS deleted)").get(+row.acquired, row.usedBytes, policy.lowWaterBytes, row.availableBytes, policy.minimumAvailableBytes) as { inventories: number; deleted: number; refused: number };
      assert.equal(decided.inventories, row.inventoryCalls, row.id);
      assert.equal(decided.deleted, row.deleted, row.id);
      assert.equal(decided.refused === 1 ? "headroom" : null, row.failure, row.id);
      return { id: row.id, inventories: decided.inventories, deleted: decided.deleted, result: decided.refused === 1 ? null : decided.deleted === 1, failure: decided.refused === 1 ? "headroom" : null, rechecks: 1, held: false, custody: decided.inventories === 1 ? "inside" : "deferred" };
    });
  } finally { database.close(); }
}

const scenario = (group: string) => ({
  subject: async (ctx: AdapterContext) => ({ projection: { rows: await Promise.all(rows(ctx, group).map(observe)) } }),
  oracle: (ctx: AdapterContext) => ({ projection: { rows: decide(rows(ctx, group)) } }),
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "deferred-custody-performs-no-optional-inventory": scenario("deferred"),
    "healthy-or-boundary-state-is-a-no-op": scenario("no-op"),
    "pressure-retires-optional-leaves-through-the-custody": scenario("retirement"),
    "unavailable-required-headroom-refuses": scenario("refusal"),
  },
});
