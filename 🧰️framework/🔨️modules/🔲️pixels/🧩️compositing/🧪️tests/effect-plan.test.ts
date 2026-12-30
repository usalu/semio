/** 🧮️ Effect scope planning quotes work without allocating the later filter's pixel buffers. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { CompositeJob, type CompositeInput, type CompositeEffect } from "../🟦️.ts";
import fixture from "./effect-plan.json";

for (const effect of fixture.effects) test(`effect planning allocates no filter buffers: ${JSON.stringify(effect)}`, async () => {
  const { width, height, rgba } = fixture;
  const image = { width, height, pixels: Uint8Array.from(rgba) };
  const style = { opacity: 1, blend: "normal" as const, visible: true, transform: [1, 0, 0, 1, 0, 0] as const, mask: null };
  const input: CompositeInput = { width, height, origin: [0, 0], images: { image }, layers: [{ ...style, kind: "group", effect: effect as CompositeEffect, children: [{ ...style, kind: "pixels", image: "image" }] }] };
  const original = globalThis.Float32Array;
  let allocations = 0;
  globalThis.Float32Array = new Proxy(original, { construct(target, args, newTarget) { allocations++; return Reflect.construct(target, args, newTarget); } });
  let job: CompositeJob;
  try { job = new CompositeJob(input); } finally { globalThis.Float32Array = original; }
  expect(allocations).toBe(fixture.expectedPlanningFloatAllocations);
  let result = job.advance(fixture.grants[0]);
  while (!result.done) result = job.advance(fixture.grants[1]);
  expect(result.completed).toBe(result.total);
  if (effect.blur === 0 && !("shadow" in effect)) {
    const oracle = await sharp(image.pixels, { raw: { width, height, channels: 4 } }).raw().toBuffer();
    expect([...job.result().pixels]).toEqual([...oracle]);
  }
});
