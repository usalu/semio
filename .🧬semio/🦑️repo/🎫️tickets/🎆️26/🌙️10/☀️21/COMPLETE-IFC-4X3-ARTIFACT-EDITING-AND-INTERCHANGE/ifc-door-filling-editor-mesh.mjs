/** 🖼️ Verifies the editor's triangle extraction for a hosted door and its deletion. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import plan from "./ifc-door-filling-browser.json";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
const { extractIfc4x3Triangles } = await import(pathToFileURL(resolve(root, "geometry.ts")).href);
const { parseIfc4x3Step } = await import(pathToFileURL(resolve(root, "step.ts")).href);

function volume(mesh) {
  assert.ok(mesh.indices.length >= 36 && mesh.indices.length % 3 === 0);
  let integral = 0;
  for (let index = 0; index < mesh.indices.length; index += 3) {
    const [a, b, c] = mesh.indices.slice(index, index + 3).map(vertex => mesh.positions[vertex]);
    integral += (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6;
  }
  return { volume: Math.abs(integral), triangles: mesh.indices.length / 3 };
}

const fixtures = [
  ["./" + plan.fixture, false],
  ["./🗑️generated/ifc-door-filled.ifc", true],
  ["./🗑️generated/ifc-door-filling-deleted-neutral.ifc", false],
];
const host = BigInt(plan.host);
for (const [file, filled] of fixtures) {
  const snapshot = await parseIfc4x3Step(await readFile(new URL(file, import.meta.url), "utf8"));
  const geometry = await extractIfc4x3Triangles(snapshot, { booleanEvaluation: { maxWork: 8_000_000 } });
  assert.ok(geometry.artifact);
  assert.equal(geometry.diagnostics.filter(finding => finding.code.startsWith("geometry.opening-")).length, 0);
  const wall = geometry.artifact.find(candidate => candidate.productId === host);
  assert.ok(wall);
  const wallMesh = volume(wall);
  assert.ok(Math.abs(wallMesh.volume - plan.wallVolume) < 1e-10);
  const door = snapshot.entities.find(entity => entity.name === "IFCDOOR");
  assert.equal(!!door, filled);
  let doorMesh;
  if (door) {
    const product = geometry.artifact.find(candidate => candidate.productId === door.id);
    assert.ok(product);
    doorMesh = volume(product);
    assert.ok(Math.abs(doorMesh.volume - plan.doorVolume) < 1e-10);
  }
  console.log(JSON.stringify({ file, filled, wallMesh, doorMesh }));
}
