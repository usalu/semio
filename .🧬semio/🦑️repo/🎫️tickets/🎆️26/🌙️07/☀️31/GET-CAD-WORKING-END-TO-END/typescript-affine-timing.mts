import { readFileSync } from "node:fs";
import { SemioGeometrySession } from "../../../../../../../✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/🧪️tests/🧫️fixtures/🔁️affine-transforms/🔣️.json", import.meta.url), "utf8"));
const session = new SemioGeometrySession();
const totals = new Map<string, { n: number; ms: number }>();
const call = async (method: string, args: Record<string, unknown>) => {
  const start = performance.now();
  try { return await session.invoke<any>(method, args); } finally {
    const row = totals.get(method) ?? { n: 0, ms: 0 };
    row.n += 1; row.ms += performance.now() - start; totals.set(method, row);
  }
};
const begin = performance.now();
for (const row of fixture.cases) {
  const { kind, ...args } = row.solid;
  let shape = (await call(kind, args)).handle;
  for (const verb of ["volume", "centerOfMass"]) await call(verb, { shape });
  await call("tessellate", { shape, tolerance: fixture.tessellationTolerance });
  await call("deconstruct", { shape });
  for (const step of row.steps) { const { kind: stepKind, ...stepArgs } = step; shape = (await call(stepKind, { shape, ...stepArgs })).handle; }
  for (const verb of ["volume", "centerOfMass"]) await call(verb, { shape });
  await call("tessellate", { shape, tolerance: fixture.tessellationTolerance });
  await call("deconstruct", { shape });
}
for (const row of fixture.refusals) {
  const { kind, ...args } = row.solid;
  const shape = (await call(kind, args)).handle;
  const { kind: stepKind, ...stepArgs } = row.step;
  await call(stepKind, { shape, ...stepArgs }).catch(() => undefined);
}
const work = performance.now() - begin;
const closeStart = performance.now();
await session.close();
console.log("work ms", Math.round(work), "close ms", Math.round(performance.now() - closeStart));
for (const [method, row] of [...totals].sort((a, b) => b[1].ms - a[1].ms).slice(0, 8)) console.log(method, row.n, Math.round(row.ms), "ms");
