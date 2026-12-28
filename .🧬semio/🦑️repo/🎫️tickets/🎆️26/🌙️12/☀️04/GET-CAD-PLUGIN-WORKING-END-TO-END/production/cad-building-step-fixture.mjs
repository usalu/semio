/** 🧊️ Adds names and presentation layers to the repository’s existing STEP admission fixture. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const sourcePath = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📥️import-admission/📦️base.step";
export const buildingStepCases = [
  { id: "building-wall", pane: "building", label: "Classification Witness A", layer: "Walls", typology: "Wall" },
  { id: "building-unknown", pane: "building", label: "Classification Witness B", layer: "STEP Witness Reference", typology: "spatial.shape.imported" },
  { id: "shape-wall", pane: "shape", label: "Classification Witness C", layer: "Walls", typology: "spatial.shape.imported" },
];

export async function buildingStepFixture(test, root = process.cwd()) {
  const source = await readFile(join(root, sourcePath), "utf8");
  const solids = [...source.matchAll(/^#(\d+)\s*=\s*MANIFOLD_SOLID_BREP\('',/gmu)];
  assert.equal(solids.length, 1, "The existing STEP fixture must hold one unnamed solid");
  assert.doesNotMatch(source, /PRESENTATION_LAYER_ASSIGNMENT/u);
  const marker = /ENDSEC;\r?\nEND-ISO-10303-21;\s*$/u;
  assert.match(source, marker);
  assert.match(test.label, /^[A-Za-z ]+$/u);
  assert.match(test.layer, /^[A-Za-z ]+$/u);
  const nextId = 1 + Math.max(...[...source.matchAll(/^#(\d+)\s*=/gmu)].map(match => Number(match[1])));
  const [unlabelled, solidId] = solids[0];
  const text = source.replace(unlabelled, "#" + solidId + " = MANIFOLD_SOLID_BREP('" + test.label + "',")
    .replace(marker, end => "#" + nextId + " = PRESENTATION_LAYER_ASSIGNMENT('" + test.layer + "','',(#" + solidId + "));\n" + end);
  return { name: test.id + ".step", mimeType: "application/step", buffer: Buffer.from(text, "utf8") };
}
