import assert from "node:assert/strict";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import type { GeometryEntity, GeometryGraph } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/📖️graph/🟦️.ts";
import type { LengthUnitControl } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/📏️units/🟦️.ts";
import cases from "./ifc-length-unit-retirement.json";

type Value = bigint | string | null | bigint[];

function model(length: number): GeometryGraph<Value> {
  const identity = {};
  const borrowed = [
    { id: 1n, name: "IFCPROJECT", args: [null, null, null, null, null, null, null, null, 2n] },
    { id: 2n, name: "IFCUNITASSIGNMENT", args: [[3n, 4n]] },
    { id: 3n, name: "IFCSIUNIT", args: ["*", "LENGTHUNIT", null, "METRE"] },
    { id: 4n, name: "IFCMONETARYUNIT", args: ["EUR"] },
  ];
  return {
    standard: "IFC4",
    length,
    sourceIdentity: () => identity,
    entity(index): GeometryEntity<Value> {
      return { ...(borrowed[index] ?? { id: BigInt(index + 1), name: "IFCWALL", args: [] }), constituentCount: 1 };
    },
    constituent: () => undefined,
    values: {
      reference: value => typeof value === "bigint" ? value : undefined,
      enumeration: value => typeof value === "string" ? value : undefined,
      aggregate: value => Array.isArray(value) ? value : undefined,
      derived: value => value === "*",
      unset: value => value === null,
      absent: value => value === undefined,
      text: () => undefined,
      real: () => undefined,
      integer: () => undefined,
      typed: () => undefined,
    },
  };
}

const live = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/📏️units/🟦️.ts");
type UnitModule = typeof import("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/📏️units/🟦️.ts");
const load = async (path: string): Promise<UnitModule> => import(resolve(path));
const { LengthUnitWork } = await load(process.env.IFC_LENGTH_UNIT_SOURCE ?? live);

function opened(Work: UnitModule["LengthUnitWork"], source: GeometryGraph<Value>) {
  const cursor = new Work(1n, 0n);
  assert.deepEqual(cursor.advance(source, 0n, source.length + 20), { status: "resolved", project: "1", unit: "3", metresPerUnit: 1 });
  return cursor;
}

function time(Work: UnitModule["LengthUnitWork"], source: GeometryGraph<Value>): number {
  const cursor = opened(Work, source);
  const started = performance.now();
  const before = cursor.work;
  while (!cursor.close(cases.benchmark.grant)) {}
  const elapsed = performance.now() - started;
  assert.equal(cursor.work - before, source.length + cases.source.assigned + cases.source.visited);
  return elapsed;
}

if (process.argv[2] === "--benchmark") {
  const baseline = (await load(process.argv[3]!)).LengthUnitWork;
  const median = (data: number[]) => data.sort((a, b) => a - b)[Math.floor(data.length / 2)]!;
  time(baseline, model(4096));
  time(LengthUnitWork, model(4096));
  for (const entries of cases.benchmark.entries) {
    const source = model(entries);
    const before: number[] = [];
    const after: number[] = [];
    for (let i = 0; i < cases.benchmark.samples; i++) {
      if (i % 2 === 0) {
        before.push(time(baseline, source));
        after.push(time(LengthUnitWork, source));
      } else {
        after.push(time(LengthUnitWork, source));
        before.push(time(baseline, source));
      }
    }
    console.log(JSON.stringify({ entries, samples: cases.benchmark.samples, beforeMedianMs: median(before), afterMedianMs: median(after), closeWork: entries + 3 }));
  }
  process.exit(0);
}

const source = model(cases.source.ordinaryEntities);
const cursor = opened(LengthUnitWork, source);
const index = new Database(":memory:");
index.exec("CREATE TABLE lookup (ordinal INTEGER PRIMARY KEY)");
index.query("WITH RECURSIVE seq(id) AS (SELECT 1 UNION ALL SELECT id+1 FROM seq WHERE id < ?) INSERT INTO lookup SELECT id FROM seq").run(source.length + cases.source.assigned + cases.source.visited);
const remove = index.query("DELETE FROM lookup WHERE ordinal IN (SELECT ordinal FROM lookup ORDER BY ordinal LIMIT ?)");
const remaining = index.query("SELECT COUNT(*) AS remaining FROM lookup");
const keys = Map.prototype.keys;
const values = Set.prototype.values;
let map = 0;
let set = 0;
const originalWork = cursor.work;
try {
  for (const grant of cases.grants) {
    const budget = grant.control === "yield" ? 0 : grant.maximum;
    assert.equal(remove.run(budget).changes, grant.used);
    const expected = (remaining.get() as { remaining: number }).remaining === 0;
    const before = cursor.work;
    let closed: boolean;
    Map.prototype.keys = function () { map++; return keys.call(this); };
    Set.prototype.values = function () { set++; return values.call(this); };
    try {
      closed = cursor.close(grant.maximum, () => grant.control as LengthUnitControl);
    } finally {
      Map.prototype.keys = keys;
      Set.prototype.values = values;
    }
    assert.equal(closed, expected);
    assert.equal(cursor.work - before, grant.used);
  }
  assert.equal(cursor.work - originalWork, cases.expected.retained);
  assert.equal(cursor.close(0), cases.expected.closed);
  assert.equal(cursor.advance(source, 0n, 1).status, cases.expected.postClose);
  assert.deepEqual({ map, set }, cases.typescriptMaximumIteratorStarts, "each owned lookup must keep its retirement cursor across grants");
} finally {
  index.close();
}
console.log(JSON.stringify({ grants: cases.grants.length, exactWork: cursor.work - originalWork, iteratorStarts: { map, set }, sqlite: "matched" }));
