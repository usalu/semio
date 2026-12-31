/** 📐️ Validates the large grid using the Khronos glTF validator and glTF Transform. */
import { test, expect } from "bun:test";
import { readFile, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import validator from "gltf-validator";
import { NodeIO } from "@gltf-transform/core";
import { writeGridV1 } from "./🐍️large-grid.mjs";

for (const [size, vertices, triangles] of [["normal", 80320, 159500], ["large", 250000, 498002]]) test(size + " grid is a valid indexed GLB with the declared mesh size", async () => {
  const folder = await mkdtemp(join(import.meta.dir, "🗑️generated", "grid-test-"));
  try {
  const path = join(folder, "grid.glb");
  await writeGridV1(path, size);
  const bytes = await readFile(path);
  const report = await validator.validateBytes(new Uint8Array(bytes));
  expect(report.issues.numErrors).toBe(0);
  const document = await new NodeIO().readBinary(new Uint8Array(bytes));
  const primitive = document.getRoot().listMeshes()[0].listPrimitives()[0];
  expect(primitive.getAttribute("POSITION").getCount()).toBe(vertices);
  expect(primitive.getIndices().getCount()).toBe(triangles * 3);
  } finally { await rm(folder, { recursive: true, force: true }); }
});
