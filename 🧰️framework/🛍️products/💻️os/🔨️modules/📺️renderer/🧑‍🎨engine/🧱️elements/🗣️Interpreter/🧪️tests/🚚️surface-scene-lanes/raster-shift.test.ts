import { expect, test } from "bun:test";
import { parseWindowResourcePage, windowResourceOwner, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { SceneLaneResourceReader } from "../../🚚️surface-scene-lanes/📥️resources/🟦️.ts";

test("raster segments retain verified bytes when their ordinal changes", () => {
  const held = new Map<string, string>();
  const plan = (texts: string[]) => ({
    bodyKey: "framework.scene.canvas2d.rasterSources",
    ref: { lane: "rasterSources", bytes: Buffer.byteLength(texts.join("")), hash: windowResourceTextDigest(texts) },
    segments: texts.map((text, index) => {
      const owner = windowResourceOwner("window", `surface/framework.scene.canvas2d.rasterSources/${index}`);
      const resource = parseWindowResourcePage(`framework.resource.v1.${owner}.${windowResourceTextDigest([text])}.${Buffer.byteLength(text)}.1`)!.resource;
      return { carrier: {} as any, page: { resource, index: 1 }, generation: 0 };
    }),
  });
  const first = ['[["first", "old"]', ',["雪\\\"", "source"]', ',["third", "stable"]]'];
  const original = new SceneLaneResourceReader(plan(first), held);
  while (original.request) {
    const request = original.request;
    const index = plan(first).segments.findIndex((segment) => segment.page.resource.key === request.resource.key);
    expect(original.accept(request, first[index]!)).toBe(true);
  }
  expect(JSON.parse(original.text!)).toEqual([["first", "old"], ["雪\"", "source"], ["third", "stable"]]);
  const changed = ['[["first", "a longer replacement"]', ',["new", "inserted"]', ...first.slice(1)];
  const next = new SceneLaneResourceReader(plan(changed), held);
  expect(next.requests.map((request) => request.resource.key)).toEqual(plan(changed).segments.slice(0, 2).map((segment) => segment.page.resource.key));
  expect(next.text).toBeUndefined();
  const heldBytes = Buffer.byteLength(first.slice(1).join(""));
  expect(next.completedBytes).toBe(heldBytes);
  const request = next.request!;
  expect(next.accept(request, "forged")).toBe(false);
  expect(next.completedBytes).toBe(heldBytes);
  expect(next.accept(request, changed[0]!)).toBe(true);
  expect(next.completedBytes).toBe(heldBytes + Buffer.byteLength(changed[0]!));
  expect(next.text).toBeUndefined();
  expect(next.accept(next.request!, changed[1]!)).toBe(true);
  expect(next.text).toBe(changed.join(""));
  expect(JSON.parse(next.text!)).toEqual([["first", "a longer replacement"], ["new", "inserted"], ["雪\"", "source"], ["third", "stable"]]);
});
