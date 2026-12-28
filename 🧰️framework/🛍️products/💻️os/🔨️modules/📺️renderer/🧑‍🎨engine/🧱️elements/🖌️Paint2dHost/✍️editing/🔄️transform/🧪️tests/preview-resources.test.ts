/** 🖼️ Transform previews release decoded pictures and canvas storage on close or supersession. */
import { expect, test } from "bun:test";
import { createTransformPreviewResourcesV1 } from "../🫙️preview-resources/🟦️.ts";
import cases from "./preview-resources.json" with { type: "json" };

for (const row of cases) test(row.name, async () => {
  let closed = 0;
  const bitmap = { close: () => { closed++; } } as ImageBitmap;
  const canvas = { width: 100, height: 100 } as HTMLCanvasElement;
  const resources = createTransformPreviewResourcesV1();
  expect(await resources.add("a", async () => bitmap, row.split ? async () => ({ lifted: canvas, remainder: new Uint8Array([1]) }) : undefined)).toBe(true);
  expect(closed).toBe(row.split ? 1 : 0);
  expect(resources.sources.size).toBe(1);
  resources.dispose();
  resources.dispose();
  expect(closed).toBe(1);
  expect(resources.sources.size).toBe(0);
  expect(resources.remainders.size).toBe(0);
  if (row.split) expect([canvas.width, canvas.height]).toEqual([0, 0]);
});

test("a decode that finishes after close releases its bitmap", async () => {
  let complete!: (value: ImageBitmap) => void, closed = 0;
  const resources = createTransformPreviewResourcesV1();
  const pending = resources.add("a", () => new Promise(resolve => { complete = resolve; }));
  resources.dispose();
  complete({ close: () => { closed++; } } as ImageBitmap);
  expect(await pending).toBe(false);
  expect(closed).toBe(1);
  expect(resources.sources.size).toBe(0);
});

test("a selected image finishing after close releases both buffers", async () => {
  let complete!: (value: { lifted: HTMLCanvasElement; remainder: Uint8Array }) => void, closed = 0;
  const canvas = { width: 10, height: 10 } as HTMLCanvasElement;
  const resources = createTransformPreviewResourcesV1();
  const pending = resources.add("a", async () => ({ close: () => { closed++; } }) as ImageBitmap, () => new Promise(resolve => { complete = resolve; }));
  await Promise.resolve();
  resources.dispose();
  complete({ lifted: canvas, remainder: new Uint8Array([1]) });
  expect(await pending).toBe(false);
  expect(closed).toBe(1);
  expect([canvas.width, canvas.height]).toEqual([0, 0]);
});

test("a failed selection lift closes the decoded picture", async () => {
  let closed = 0;
  const resources = createTransformPreviewResourcesV1();
  await expect(resources.add("a", async () => ({ close: () => { closed++; } }) as ImageBitmap, async () => { throw new Error("failed"); })).rejects.toThrow("failed");
  expect(closed).toBe(1);
  resources.dispose();
});
