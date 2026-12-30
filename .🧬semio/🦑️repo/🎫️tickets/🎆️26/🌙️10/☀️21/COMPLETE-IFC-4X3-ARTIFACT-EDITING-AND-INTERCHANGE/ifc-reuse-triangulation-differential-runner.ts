import assert from "node:assert/strict";
import { resolve } from "node:path";
import { registerIfcTriangulationVariant } from "./ifc-triangulation-test-sources.ts";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
registerIfcTriangulationVariant(root, process.argv[2] === "optimized");
const { ifcMappingFixture } = await import(resolve(root, "🧪️tests/mapping-fixtures.ts"));
const cases = (await import(resolve(root, "🧪️tests/mapping-cases.json"))).default;
const { ifcReal } = await import(resolve(root, "step.ts"));
const { extractIfc4x3Triangles } = await import(resolve(root, "geometry.ts"));
const row = cases.cases.find((entry: { id: string }) => entry.id === "reflected-nonuniform");
assert.ok(row);
const fixture = ifcMappingFixture({ ...row, repeatedSource: true }, cases.baseBounds, "triangles");
fixture.solid.args[1] = { kind: "aggregate", value: Array.from({ length: 8 }, (_, at) => ({
  kind: "aggregate", value: [at + 1, 2, 3].map(ifcReal),
})) };
const ref = (entity: { id: bigint }) => ({ kind: "reference" as const, value: entity.id });
const put = (name: string, args: any[]) => {
  fixture.add(name, args);
  return fixture.snapshot.entities.at(-1)!;
};
const point = put("IFCCARTESIANPOINT", [{ kind: "aggregate", value: [7, 0, 0].map(ifcReal) }]);
const axis = put("IFCAXIS2PLACEMENT3D", [ref(point), { kind: "unset" }, { kind: "unset" }]);
const placement = put("IFCLOCALPLACEMENT", [{ kind: "unset" }, ref(axis)]);
const products = fixture.snapshot.entities.filter((entity: { name: string }) => entity.name === "IFCBUILDINGELEMENTPROXY");
assert.equal(products.length, 2);
products[1]!.args[5] = ref(placement);
const before = structuredClone(fixture.snapshot);
const full = await extractIfc4x3Triangles(fixture.snapshot, { batchSize: 64 });
const limits = [];
for (const maxValues of [64, 128, 256, 512, 1024, 4096]) {
  limits.push({ maxValues, outcome: await extractIfc4x3Triangles(fixture.snapshot, { batchSize: 64, maxValues }) });
}
const abort = new AbortController();
let starts = 0;
let cancelled: unknown;
try {
  await extractIfc4x3Triangles(fixture.snapshot, {
    batchSize: 1,
    signal: abort.signal,
    progress(event: { phase: string; completed: number }) {
      if (event.phase !== "triangulation-validation") return;
      if (event.completed === 0) starts++;
      if (starts === 2 && event.completed > 0) abort.abort();
    },
  });
} catch (error) {
  cancelled = { name: (error as Error).name, code: (error as { code?: string }).code, message: (error as Error).message };
}
assert.deepEqual(fixture.snapshot, before);
assert.equal(starts, 2);
assert.ok(cancelled);
console.log(JSON.stringify({ full, limits, cancelled }, (_, value) => typeof value === "bigint" ? value.toString() : value));
