/** 📌️ A burst of strokes against a picture that arrives late: in no frame is a stroke missing or doubled, and each frame is
 * within one level of the finished picture. The surface is the published picture with the drawn tiles on top. */
import { expect, test } from "bun:test";
import { RasterStackJob, type RasterStackLayer } from "../../../../../../../../../../🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
import { applyStroke, paintStroke, type PixelBrush } from "../../../../../../../../../../🔨️modules/🔲️pixels/✍️editing/🟦️.ts";
import { HeldPreviews, type PressLedger } from "../../📌️held-previews/🟦️.ts";
import { regionImageKeys } from "../../🖌️live-stroke/🗺️regions/🟦️.ts";
import { applyPaint, PendingLayers, type PendingPaint } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const side = fixture.side;
type Image = { width: number; height: number; pixels: Uint8Array };
const image = (at: (x: number, y: number) => number[]): Image => ({ width: side, height: side, pixels: Uint8Array.from({ length: side * side * 4 }, (_, i) => at((i >> 2) % side, Math.floor((i >> 2) / side))[i % 4]!) });
const ground = image(() => [40, 90, 140, 255]), painted = image((x, y) => [x * 2, y * 2, 60, 255]), mask = image((x) => { const v = x < side / 2 ? 255 : 120; return [v, v, v, 255]; });
const identity = { x: 0, y: 0, a: 1, b: 0, c: 0, d: 1 }, centre = { ...identity, x: side / 2, y: side / 2 };
const layer = (id: string, extra: object = {}) => ({ kind: "pixel", id, visible: true, opacity: 1, blendMode: "normal", width: side, height: side, imageKey: id, transform: centre, ...extra });
const layersWith = (key: string) => [layer("ground"), { kind: "group", id: "g", visible: true, opacity: 1, blendMode: "normal", transform: identity, children: [layer("p", { imageKey: key }), layer("clip", { imageKey: "ground", clipping: true, opacity: 0.3, blendMode: "screen" })] }, { kind: "adjustment", id: "a", visible: true, opacity: 1, blendMode: "normal", transform: identity, adjustmentKind: "brightnessContrast", params: { brightness: 0.1, contrast: 0 } }];
const documentOf = (key: string, presses: object) => JSON.stringify({ canvas: { x: 0, y: 0, width: side, height: side }, presses, layers: layersWith(key) });
const composite = (picture: Image, masked = mask) => {
  const job = new RasterStackJob({ layers: layersWith("p") as unknown as RasterStackLayer[], images: { ground, p: picture, mask: masked }, canvas: { x: 0, y: 0, width: side, height: side } });
  while (!job.advance(1048576).done);
  return job.result().image.pixels;
};

const paintOf = (index: number): PendingPaint => {
  const tool = fixture.tools[index % fixture.tools.length]!, from = [10 + (index * 13) % 70, 12 + (index * 29) % 66] as const, to = [from[0] + 14, from[1] + 9] as const;
  if (tool === "clone") return { kind: "retouch", retouch: { kind: "clone", offset: [-9, -5] }, settings: { size: fixture.size * 16, hardness: Math.round(fixture.hardness * 255), strength: Math.round(fixture.opacity * 255) }, path: [from, to].map(([x, y]) => [x * 16, y * 16] as const) };
  return { kind: "stroke", points: [from, to], brush: { size: fixture.size, hardness: fixture.hardness, opacity: fixture.opacity, color: [220, (index * 40) % 255, 30, 255], erase: tool === "eraser" } };
};
const finished = (presses: readonly number[]) => { const picture = { ...painted, pixels: painted.pixels.slice() }; for (const index of presses) applyPaint(paintOf(index), picture); return picture; };

test("the in-place stroke equals the edit's own stroke", async () => {
  const brush: PixelBrush = { size: 21, hardness: 0.3, opacity: 0.7, color: [200, 10, 90, 180] };
  for (const erase of [false, true]) {
    const points = [[5, 5], [40, 22], [-3, 90]] as const, picture = { ...painted, pixels: painted.pixels.slice() };
    applyStroke(picture, points, { ...brush, erase });
    expect(Array.from(picture.pixels)).toEqual(Array.from((await paintStroke(painted, points, { ...brush, erase })).pixels));
  }
});

test("20 strokes in 2 s with a 500 ms picture delay show every stroke exactly once", () => {
  const held = new HeldPreviews(), pending = new PendingLayers(), canvas = new Uint8Array(side * side * 4), covered = new Uint8Array(side * side);
  const ledger = { applied: [] as string[], refused: [] as string[], withdrawn: [] as string[] }, applied: number[] = [], drawn: number[] = [], dead = new Set<number>();
  const pictures = new Map<string, number[]>([["d", []]]);
  let named = "d", shown = "d", coming: { key: string; at: number } | null = null, swaps = 0, frames = 0, largest = 0;
  const images = () => new Map(regionImageKeys(documentOf(shown, ledger)).map(key => [key, key === "ground" ? ground : key === "mask" ? mask : finished(pictures.get(key)!)]));
  const events: { at: number; run: () => void }[] = [];
  const publish = () => { named = "d" + applied.join(","); pictures.set(named, [...applied]); };
  for (let index = 0; index < fixture.strokes; index++) {
    events.push({ at: index * fixture.interval, run: () => {
      drawn.push(index);
      held.add(`p${index}`, "p", "pixels", shown);
      const waiting = pending.image("p", "pixels");
      expect(pending.add(`p${index}`, "p", "pixels", { key: shown, image: waiting ?? finished(pictures.get(shown)!) }, paintOf(index))).toBe(true);
    } });
    events.push({ at: index * fixture.interval + fixture.confirm, run: () => {
      if (fixture.refused.includes(index)) { ledger.refused.push(`p${index}`); dead.add(index); return; }
      applied.push(index); ledger.applied.push(`p${index}`); publish();
    } });
  }
  for (const index of fixture.undone) events.push({ at: index * fixture.interval + 260, run: () => {
    applied.splice(applied.indexOf(index), 1); ledger.applied.splice(ledger.applied.indexOf(`p${index}`), 1); ledger.withdrawn.push(`p${index}`); dead.add(index); publish();
  } });
  const ended = new Set<string>();
  for (let now = 0; now <= 4000; now += 20) {
    for (const event of events.filter(event => event.at === now)) event.run();
    if (coming && now >= coming.at) { shown = coming.key; coming = null; swaps++; }
    if (!coming && shown !== named) coming = { key: named, at: now + fixture.transfer };
    for (const gone of held.observe({ presses: { p: ledger as PressLedger }, picture: () => ({ named, shown }) })) ended.add(gone.press);
    if (!pending.empty) {
      pending.settle(ended, () => ({ key: shown, image: finished(pictures.get(shown)!) }));
      while (pending.advance(() => true)) continue;
      const json = documentOf(shown, ledger), preview = pending.preview(json, images(), json)!;
      expect(preview).not.toBeNull();
      preview.paint((tile, x, y) => { for (let line = 0; line < tile.height; line++) { canvas.set(tile.pixels.subarray(line * tile.width * 4, (line + 1) * tile.width * 4), ((y + line) * side + x) * 4); covered.fill(1, (y + line) * side + x, (y + line) * side + x + tile.width); } }, () => false);
    }
    if (pictures.get(shown)!.some(index => dead.has(index))) continue;
    const surface = composite(finished(pictures.get(shown)!));
    if (!pending.empty) for (let at = 0; at < side * side; at++) if (covered[at]) surface.set(canvas.subarray(at * 4, at * 4 + 4), at * 4);
    const expected = composite(finished(drawn.filter(index => !dead.has(index))));
    for (let at = 0; at < surface.length; at++) largest = Math.max(largest, Math.abs(surface[at]! - expected[at]!));
    expect(`${now} ms: ${largest}`).toBe(`${now} ms: ${Math.min(largest, 1)}`);
    frames++;
  }
  expect(pending.empty).toBe(true);
  expect(held.entries).toEqual([]);
  expect(swaps).toBeGreaterThan(2);
  expect(frames).toBeGreaterThan(100);
});

test("a redraw goes one stroke a turn and the buffer changes only when it is done", () => {
  const pending = new PendingLayers(), base = { key: "k", image: painted };
  for (const index of [0, 1, 2]) pending.add(`p${index}`, "p", "pixels", base, paintOf(index));
  const before = Array.from(pending.image("p", "pixels")!.pixels);
  pending.settle(new Set(["p0"]), () => undefined);
  expect(pending.advance(() => true)).toBe(true);
  expect(Array.from(pending.image("p", "pixels")!.pixels)).toEqual(before);
  pending.add("p3", "p", "pixels", base, paintOf(3));
  while (pending.advance(() => true)) continue;
  expect(Array.from(pending.image("p", "pixels")!.pixels)).toEqual(Array.from(finished([1, 2, 3]).pixels));
  expect(pending.has("p0")).toBe(false);
});

test("a full budget refuses a new layer and keeps every waiting stroke until its picture arrives", () => {
  const pending = new PendingLayers(side * side * 4 * 2), stroke = paintOf(0), base = { key: "k", image: painted };
  for (const id of ["one", "two"]) expect(pending.add(id, id, "pixels", base, stroke)).toBe(true);
  expect(pending.add("three", "three", "pixels", base, stroke)).toBe(false);
  expect(pending.add("again", "one", "pixels", base, paintOf(1))).toBe(true);
  expect(pending.drawn().map(entry => entry.id)).toEqual(["one", "two"]);
  for (const press of ["one", "two", "again"]) expect(pending.has(press)).toBe(true);
  pending.settle(new Set(["two"]), () => undefined);
  while (pending.advance(() => true)) continue;
  expect(pending.add("three", "three", "pixels", base, stroke)).toBe(true);
  expect(pending.drawn().map(entry => entry.id)).toEqual(["one", "three"]);
  expect(new PendingLayers(16).add("x", "x", "pixels", base, stroke)).toBe(false);
});
