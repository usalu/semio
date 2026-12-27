/** ⏱️ Measures the TypeScript STEP and geometry paths on checked-in IFC4.3 models. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.argv[2];
assert.ok(root);
const io = resolve(root, "🚪️io");
const { parseIfc4x3Step, writeIfc4x3Step } = await import(pathToFileURL(resolve(io, "step.ts")));
const { extractIfc4x3Triangles } = await import(pathToFileURL(resolve(io, "geometry.ts")));
const inputs = [
  "📚️examples/🎬️demo/🏗️.ifc",
  "🧪️fixtures/official/beam-curved-i-shape-tessellated.ifc",
  "🧪️fixtures/official/tessellation-with-pixel-texture.ifc",
];
const sampleCount = 9;
function timing(values) {
  const sorted = values.toSorted((left, right) => left - right);
  return {
    medianMs: Number(sorted[Math.floor(sorted.length / 2)].toFixed(2)),
    maximumMs: Number(sorted.at(-1).toFixed(2)),
  };
}

for (const input of inputs) {
  const source = await readFile(resolve(root, input), "utf8");
  const parse = [], geometry = [], write = [];
  let observed;
  for (let attempt = 0; attempt <= sampleCount; attempt++) {
    const start = performance.now();
    const snapshot = await parseIfc4x3Step(source);
    const parsedAt = performance.now();
    const preview = await extractIfc4x3Triangles(snapshot);
    const geometryAt = performance.now();
    const saved = await writeIfc4x3Step(snapshot);
    const writtenAt = performance.now();
    const current = {
      entities: snapshot.entities.length,
      triangles: (preview.artifact ?? []).reduce((count, mesh) => count + mesh.indices.length / 3, 0),
      diagnostics: preview.diagnostics.map(item => item.code),
      fidelity: preview.fidelity,
      outputBytes: Buffer.byteLength(saved),
    };
    if (attempt === 0) observed = current;
    else {
      assert.deepEqual(current, observed);
      parse.push(parsedAt - start);
      geometry.push(geometryAt - parsedAt);
      write.push(writtenAt - geometryAt);
    }
  }
  console.log(JSON.stringify({input, sourceBytes:Buffer.byteLength(source), ...observed, parse:timing(parse), geometry:timing(geometry), write:timing(write)}));
}
