import { expect, test } from "bun:test";
import sharp from "sharp";
import { paintStroke, paintAlphaStroke } from "../../../../../../../../../🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { blankPendingPictureV1, pendingStrokeBaseV1 } from "../🟦️.tsx";
import { PendingLayers, type PendingPaint, type Target } from "../📌️pending-layers/🟦️.ts";
import fixture from "./pending-blank.json";

test("blank pending pictures allocate only on demand and a waiting layer wins", async () => {
  for (const target of fixture.targets as Target[]) {
    const pending = new PendingLayers(), { width, height } = fixture;
    let allocations = 0;
    const blank = () => blankPendingPictureV1(width, height, size => { allocations++; return new Uint8Array(size); });
    const held = blank();
    expect(held.key).toBe("");
    expect(allocations).toBe(0);
    const base = pendingStrokeBaseV1(pending, "layer", target, () => held)!;
    expect(allocations).toBe(1);
    expect(held.image).toBe(base.image);
    expect(allocations).toBe(1);
    expect(base.image.pixels).toEqual(new Uint8Array(Buffer.alloc(width * height * 4)));
    const png = await sharp(Buffer.from(base.image.pixels), { raw: { width, height, channels: 4 } }).png().toBuffer();
    expect(new Uint8Array(await sharp(png).raw().toBuffer())).toEqual(base.image.pixels);
    const paint: PendingPaint = target === "pixels"
      ? { kind: "stroke", points: [[1, 1]], brush: { size: 1, hardness: 1, opacity: 1, color: [20, 40, 60, 255] } }
      : { kind: "stroke", points: [[1, 1]], brush: { size: 1, hardness: 1, opacity: 1, alpha: 128 } };
    expect(pending.add("first", "layer", target, base, paint)).toBe(true);
    const waiting = pending.image("layer", target)!;
    const again = pendingStrokeBaseV1(pending, "layer", target, blank)!;
    expect(again.image).toBe(waiting);
    expect(allocations).toBe(1);
    for (let i = 0; i < 3; i++) pending.settle(new Set(), () => blank());
    expect(allocations).toBe(1);
    if (paint.kind !== "stroke") throw new Error("Stroke expected");
    const expected = "color" in paint.brush ? await paintStroke(base.image, [[1, 1]], paint.brush) : await paintAlphaStroke(base.image, [[1, 1]], paint.brush);
    expect(waiting.pixels).toEqual(expected.pixels);
    pending.settle(new Set(["first"]), () => blank());
    while (pending.advance(() => false)) continue;
    expect(pending.empty).toBe(true);
    expect(allocations).toBe(1);
  }
});

test("a newly published blank picture is materialized when its key changes", async () => {
  const pending = new PendingLayers(), { width, height } = fixture;
  const image = { width, height, pixels: new Uint8Array(width * height * 4).fill(33) };
  const paint: PendingPaint = { kind: "stroke", points: [[1, 1]], brush: { size: 1, hardness: 1, opacity: 1, color: [20, 40, 60, 255] } };
  expect(pending.add("first", "layer", "pixels", { key: "old", image }, paint)).toBe(true);
  let allocations = 0;
  pending.settle(new Set(), () => blankPendingPictureV1(width, height, size => { allocations++; return new Uint8Array(size); }));
  expect(allocations).toBe(1);
  while (pending.advance(() => false)) continue;
  const expected = { width, height, pixels: new Uint8Array(width * height * 4) };
  if (paint.kind !== "stroke" || !("color" in paint.brush)) throw new Error("Color stroke expected");
  expect(pending.image("layer", "pixels")?.pixels).toEqual((await paintStroke(expected, [[1, 1]], paint.brush)).pixels);
  expect(allocations).toBe(1);
});

test("blank backing is admitted before allocation against the owner budget", () => {
  for (const target of fixture.targets as Target[]) for (const row of fixture.budgets) {
    const pending = new PendingLayers(row.bytes);
    let allocations = 0;
    const base = pendingStrokeBaseV1(pending, "layer", target, () => blankPendingPictureV1(fixture.width, fixture.height, size => { allocations++; return new Uint8Array(size); }));
    expect(base !== null).toBe(row.admitted);
    expect(allocations).toBe(row.admitted ? 1 : 0);
    if (base) expect(base.image.pixels).toEqual(new Uint8Array(Buffer.alloc(fixture.width * fixture.height * 4)));
  }
});

test("blank admission accounts for other waiting layers and retains them on refusal", () => {
  const pending = new PendingLayers(fixture.width * fixture.height * 8);
  const paint: PendingPaint = { kind: "stroke", points: [[1, 1]], brush: { size: 1, hardness: 1, opacity: 1, color: [20, 40, 60, 255] } };
  let allocations = 0;
  const blank = () => blankPendingPictureV1(fixture.width, fixture.height, size => { allocations++; return new Uint8Array(size); });
  for (const id of ["one", "two"]) {
    const base = pendingStrokeBaseV1(pending, id, "pixels", blank)!;
    expect(base).not.toBeNull();
    expect(pending.add(id, id, "pixels", base, paint)).toBe(true);
  }
  expect(allocations).toBe(2);
  expect(pendingStrokeBaseV1(pending, "three", "pixels", blank)).toBeNull();
  expect(allocations).toBe(2);
  expect(pendingStrokeBaseV1(pending, "one", "pixels", blank)?.image).toBe(pending.image("one", "pixels"));
  expect(allocations).toBe(2);
  expect(pending.has("one")).toBe(true);
  expect(pending.has("two")).toBe(true);
});
