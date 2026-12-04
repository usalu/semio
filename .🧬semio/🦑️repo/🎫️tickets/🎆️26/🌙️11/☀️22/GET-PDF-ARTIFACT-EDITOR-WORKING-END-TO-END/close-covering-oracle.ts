import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";

const axes = ["copy", "capacity", "release", "depth"] as const;
type Axis = typeof axes[number];
type Demand = Record<Axis, number>;
type Grant = Demand & { items: number };
type Vector = { id: string; loan: Grant; ceiling: Grant; demand: Demand; expected: Grant; admitted: boolean; baseline?: Grant };

const extent = { type: "integer", minimum: 0, maximum: 4294967295 };
const demand = Object.fromEntries(axes.map(axis => [axis, extent]));
const grant = { items: extent, ...demand };
const record = (properties: Record<string, unknown>, optional: string[] = []) => ({
  type: "object", properties, required: Object.keys(properties).filter(key => !optional.includes(key)), additionalProperties: false,
});
const schema = {
  type: "array", minItems: 3, items: record({
    id: { type: "string", minLength: 1 }, loan: record(grant), ceiling: record(grant),
    demand: record(demand), expected: record(grant), admitted: { type: "boolean" }, baseline: record(grant),
  }, ["baseline"]),
};
const path = join(import.meta.dir, "../../../../../../..", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏇️mounted-owner/🧪️tests/🧫️fixtures/close-covering.json");
const rows: unknown = JSON.parse(readFileSync(path, "utf8"));
const validate = new Ajv().compile<Vector[]>(schema);
if (!validate(rows)) throw new Error(JSON.stringify(validate.errors));
if (new Set(rows.map(row => row.id)).size !== rows.length) throw new Error("Duplicate close grant vector");

const db = new Database(":memory:");
try {
  const solve = db.query<{ granted: number }, [number, number, number, number]>(`
    WITH RECURSIVE powers(value) AS (
      VALUES (1)
      UNION ALL SELECT value * 2 FROM powers WHERE value < 4294967296
    )
    SELECT CASE WHEN ?1 <= ?4 THEN ?2 ELSE max(?2, min(?3, (
      SELECT min(value) FROM powers WHERE value >= ?1
    ))) END AS granted
  `);
  for (const row of rows) {
    const actual = { items: row.loan.items } as Grant;
    for (const axis of axes) {
      const current = row.loan[axis];
      actual[axis] = solve.get(row.demand[axis], current, row.ceiling[axis], (row.baseline ?? row.loan)[axis])!.granted;
    }
    const admitted = actual.items > 0 && axes.every(axis => row.demand[axis] <= actual[axis]);
    if (admitted !== row.admitted || (["items", ...axes] as const).some(axis => actual[axis] !== row.expected[axis])) {
      throw new Error(JSON.stringify({ id: row.id, actual, admitted, expected: row.expected }));
    }
    console.log(JSON.stringify({ id: row.id, grant: actual, admitted }));
  }
} finally {
  db.close();
}
