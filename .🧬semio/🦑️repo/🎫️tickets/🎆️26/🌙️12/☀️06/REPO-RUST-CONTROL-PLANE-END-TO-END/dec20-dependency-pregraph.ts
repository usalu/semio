import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv from "ajv/dist/2020";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./dec20-dependency-pregraph.cases.json" with { type: "json" };
import shape from "./dec20-dependency-pregraph.schema.json" with { type: "json" };

const home = process.cwd();
const load = path => import(pathToFileURL(resolve(home, path)).href);
const [{ parseBuildInvocationV1, resolveBuildInvocationV1 }, { machineWideIdentityV1 }, { planOnlyInvocationV1 }] = await Promise.all([
  load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🟦️.ts"),
  load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts"),
  load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/📥️options/🟦️.ts"),
]);
const policy = JSON.parse(readFileSync(resolve(home, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🔣️.json"), "utf8"));
const validate = new Ajv({ strict: true });
assert.equal(validate.compile(shape)(vectors), true);
const validReceipt = validate.compile(policy.definitions.Observation);
const clock = 50000, maximumAge = vectors.maximumMeasurementAgeMilliseconds;

function selected(row) {
  if (row.handoff) return false;
  const parsed = parseBuildInvocationV1(row.args, {});
  const boundary = parsed.args.indexOf("--"), head = parsed.args.slice(0, boundary < 0 ? undefined : boundary);
  if (!["nx", "semio"].includes(parsed.tool) || head.some(word => word === "--help" || word === "-h") || planOnlyInvocationV1(parsed.args)) return false;
  const resolution = resolveBuildInvocationV1(home, parsed.args, {});
  return resolution.env.SEMIO_BUILD_MODE === "release" &&
    machineWideIdentityV1(resolution.args)?.[1] === "repo-mcp:install";
}

async function preflight(row, read, signal) {
  try {
    if (!selected(row)) return "skip";
  } catch {
    return "invalid";
  }
  signal.throwIfAborted();
  let recorded;
  try {
    recorded = await read();
  } catch {
    signal.throwIfAborted();
    return "unknown";
  }
  signal.throwIfAborted();
  if (!validReceipt(recorded) || recorded.atMs > clock || clock - recorded.atMs > maximumAge) return "unknown";
  const knownReclaim = row.reclaim === "after" ? clock - row.age + 1 : row.reclaim === "before" ? clock - row.age - 1 : undefined;
  if (knownReclaim !== undefined && knownReclaim > recorded.atMs) return "unknown";
  return recorded.bytes > recorded.maximumPhysicalBytes ? "advisory-over" : "continue";
}

using oracle = new Database(":memory:");
const evaluate = oracle.query(`
 WITH input AS (SELECT CASE WHEN json_extract($row,'$.args[0]')='--tool=semio' THEN json_remove(value,'$[0]') ELSE value END AS v FROM json_each($row,'$') WHERE key='args'),
      options AS (
        SELECT value FROM input, json_each(input.v) opt
        WHERE opt.key < COALESCE((SELECT key FROM json_each(input.v) WHERE value = '--' LIMIT 1), json_array_length(input.v))
      ),
      initial AS (
        SELECT json_extract($row,'$.handoff') OR json_extract(v,'$[0]') <> 'run'
           OR json_extract(v,'$[1]') NOT IN ('repo-mcp:install', 'repo-mcp:install:release')
           OR EXISTS (SELECT 1 FROM options WHERE value IN ('--help','--dry-run') OR value LIKE '--graph=%') AS skipped,
          EXISTS (SELECT 1 FROM options WHERE value = '--configuration=prototype') AS invalid,
          json_extract($row,'$.source') AS origin,
          json_extract($row,'$.age') AS age,
          json_extract($row,'$.bytes') AS used,
          json_extract($row,'$.cap') AS cap
        FROM input
      )
 SELECT CASE WHEN skipped THEN 'skip' WHEN invalid THEN 'invalid'
        WHEN origin IN ('cancel-before','cancel-in-read') THEN 'cancel'
        WHEN origin<>'owned' OR age NOT BETWEEN 0 AND $fresh OR used<0 OR cap<=0 OR json_extract($row,'$.reclaim')='after' THEN 'unknown'
        WHEN used>cap THEN 'advisory-over' ELSE 'continue' END AS result,
        NOT skipped AND NOT invalid AND origin <> 'cancel-before' AS reads FROM initial
`);
for (const row of vectors.cases) {
  let reads = 0;
  const controller = new AbortController();
  if (row.source === "cancel-before") controller.abort();
  let result;
  try {
    result = await preflight(row, async () => {
      reads++;
      if (row.source === "busy") throw Error("shared wait bound reached");
      if (row.source === "cancel-in-read") controller.abort();
      if (row.source === "absent" || row.source === "changed") return;
      return { bytes: row.bytes, atMs: clock - row.age, maximumPhysicalBytes: row.cap };
    }, controller.signal);
  } catch (error) {
    if (error !== controller.signal.reason) throw error;
    result = "cancel";
  }
  assert.deepEqual({ result, reads }, { result: row.result, reads: row.reads }, row.name);
  assert.deepEqual(evaluate.get({ $row: JSON.stringify(row), $fresh: maximumAge }), { result: row.result, reads: row.reads }, row.name);
}
console.log(`${vectors.cases.length} dependency pre-graph preflight cases match the SQLite oracle`);
