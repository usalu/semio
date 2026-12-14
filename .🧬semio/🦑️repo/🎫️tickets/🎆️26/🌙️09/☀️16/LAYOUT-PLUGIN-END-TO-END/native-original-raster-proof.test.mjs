import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { canvasRasterEvidence, matchingRasterFrames } from "./native-original-raster-proof.mjs";

const source = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🔖️identity-and-types/📦️original-diagnostic.json", "utf8"));

test("the neutral original selector resolves only the exact corresponding GPU raster keys", () => {
  const hex = (bytes) => Buffer.from(blake3(bytes)).toString("hex");
  const parts = [source.surface, source.link, source.source].flatMap((value) => {
    const bytes = Buffer.from(value);
    const length = Buffer.alloc(8);
    length.writeBigUInt64LE(BigInt(bytes.length));
    return [length, bytes];
  });
  const tileOwner = hex(Buffer.concat(parts));
  const derived = canvasRasterEvidence(source, [0, 2]);
  assert.equal(derived.selector, source.selectorDigest);
  assert.equal(derived.single, hex(Buffer.from(`canvas-image:${source.surface}:document-original:${source.link}:${source.source}`)));
  assert.deepEqual(derived.tiles, [0, 2].map((index) => hex(Buffer.from(`canvas-original-tile:${tileOwner}:${index}`))));
  assert.notEqual(canvasRasterEvidence({ ...source, surface: "different" }, [0]).tiles[0], derived.tiles[0]);
});

test("frame and texture observations must share scene, preview and operation", () => {
  const key = "a".repeat(64);
  const frames = [
    { frame: "20", scene: "8", preview: "2", rasterOperation: "4" },
    { frame: "21", scene: "8", preview: "3", rasterOperation: "4" },
    { frame: "22", scene: "8", preview: "2", rasterOperation: "5" },
  ];
  const observations = [
    { scene: "8", preview: "2", operation: "4", retained: [key], retired: [] },
    { scene: "8", preview: "2", operation: "5", retained: [], retired: [key] },
  ];
  assert.deepEqual(matchingRasterFrames(frames, observations, [key]), [
    { ...frames[0], retained: [key], retired: [] },
    { ...frames[2], retained: [], retired: [key] },
  ]);
});
