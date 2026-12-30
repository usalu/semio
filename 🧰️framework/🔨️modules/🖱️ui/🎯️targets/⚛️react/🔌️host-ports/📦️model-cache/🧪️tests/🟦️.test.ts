/** 🧪️ Checks decoded geometry accounting and byte-limited recency against independent libraries. */
import { expect, test } from "bun:test";
import { LRUCache } from "lru-cache";
import { BufferGeometry, DataTexture, Float32BufferAttribute, Group, Mesh, MeshBasicMaterial } from "three";
import { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { DecodedModelCache } from "../🟦️.ts";
import { estimateModelBytes } from "../🧊️estimate/🟦️.ts";
import vectors from "./🔣️.json";

test("recency, byte eviction and oversize admission agree with the cache contract", () => {
  const { models, bytes } = vectors.limits;
  const cache = new DecodedModelCache<string>(models, bytes);
  const reference = new LRUCache<string, string>({ max: models, maxSize: bytes });
  for (const step of vectors.steps) {
    if (step.store !== undefined) {
      cache.set(step.store, step.store, step.bytes!);
      reference.set(step.store, step.store, { size: step.bytes! });
    } else {
      expect(cache.get(step.read!) ?? null).toBe(step.expected);
      expect(reference.get(step.read!) ?? null).toBe(step.expected);
    }
  }
});

test("shared Three.js geometry and image data are measured once", async () => {
  const { positions, imageWidth, imageHeight, copies } = vectors.geometry;
  const geometry = new BufferGeometry();
  const attribute = new Float32BufferAttribute(positions, 3);
  geometry.setAttribute("position", attribute);
  const pixels = new Uint8Array(imageWidth * imageHeight * 4);
  const texture = new DataTexture(pixels, imageWidth, imageHeight);
  const material = new MeshBasicMaterial({ map: texture });
  const alternate = material.clone();
  alternate.map = texture.clone();
  const sharedImage = alternate.map;
  const shared = new Group().add(new Mesh(geometry, material), new Mesh(geometry, alternate));
  const slices = new Slices();
  const budget = Number.MAX_SAFE_INTEGER;
  const pair = await estimateModelBytes([shared], budget, slices);
  const blank = await estimateModelBytes([new Group()], budget, slices);
  expect(pair).toBeGreaterThan(attribute.array.byteLength + pixels.byteLength);
  for (let index = 2; index < copies; index++) shared.add(new Mesh(geometry, material));
  const all = await estimateModelBytes([shared], budget, slices);
  expect(all - pair).toBe((copies - 2) * blank);
  const independentPixels = new DataTexture(pixels.slice(), imageWidth, imageHeight);
  alternate.map = independentPixels;
  expect(await estimateModelBytes([shared], budget, slices)).toBe(all + pixels.byteLength);
  expect(await estimateModelBytes([shared], 50, slices)).toBe(Infinity);
  geometry.dispose(); material.dispose(); alternate.dispose(); texture.dispose(); sharedImage.dispose(); independentPixels.dispose();
});


test("retains exact accounting near the safe integer limit", () => {
  const limit = Number.MAX_SAFE_INTEGER;
  const cache = new DecodedModelCache<string>(4, limit);
  cache.set("a", "a", limit - 1);
  cache.set("b", "b", 3);
  cache.set("c", "c", limit - 3);
  cache.set("d", "d", 1);
  expect(cache.get("b")).toBeUndefined();
  expect(cache.get("c")).toBe("c");
  expect(cache.get("d")).toBe("d");
});
