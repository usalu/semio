import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../../../../../../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📐️edit-elevation/🧪️tests/🔣️.json" with { type: "json" };
import { TerrainStrokePreview } from "../../../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🖌️brush/👁️preview/🟦️.ts";
import { MAX_TERRAIN_STROKE_SAMPLES, TerrainBrushStroke, type TerrainBrushSample } from "../👆️stroke.ts";

const coordinate = { type: "integer", minimum: 0, maximum: 128 };
const pathValidator = new Ajv().compile({
  type: "array", minItems: 1, maxItems: MAX_TERRAIN_STROKE_SAMPLES,
  items: { type: "array", minItems: 2, maxItems: 2, items: coordinate },
});

test("one pointer yields one bounded stroke or cancels it", () => {
  for (const row of fixture.strokeGestures) {
    const gesture = new TerrainBrushStroke();
    let releases = 0;
    const sample = (value: number[]) => value as unknown as TerrainBrushSample;
    expect(gesture.begin(7, row.radius, sample(row.down), () => ++releases)).toBe(true);
    expect(gesture.begin(8, row.radius, sample(row.down), () => ++releases)).toBe(false);
    gesture.move(8, [32, 32]);
    for (const move of row.moves) gesture.move(7, move ? sample(move) : undefined);
    if ("cancel" in row && row.cancel) gesture.cancel(7);
    const path = gesture.finish(7, sample(row.up));
    expect(path ?? null, row.id).toEqual(row.anchors as unknown as NonNullable<typeof path> | null);
    if (path) expect(pathValidator(path), row.id).toBe(true);
    expect(gesture.finish(7, sample(row.up))).toBeUndefined();
    expect(releases).toBe(1);
    expect(gesture.limited, row.id).toBe("limited" in row);
  }
});

test("capture loss discards only the original pointer session", () => {
  const gesture = new TerrainBrushStroke();
  const deferred: Array<() => void> = [];
  expect(gesture.begin(7, 2, [4, 4], () => undefined)).toBe(true);
  gesture.captureLost(7, cancel => deferred.push(cancel));
  expect(gesture.finish(7, [4, 4])).toEqual([[4, 4]]);
  expect(gesture.begin(7, 2, [6, 6], () => undefined)).toBe(true);
  deferred.shift()?.();
  expect(gesture.owns(7)).toBe(true);
  gesture.captureLost(7, cancel => deferred.push(cancel));
  deferred.shift()?.();
  expect(gesture.finish(7, [6, 6])).toBeUndefined();
});

test("independent brush arithmetic matches the neutral stroke elevations", () => {
  for (const row of fixture.strokeEdits) {
    const { operation, radius, value, stroke } = row.command;
    expect(pathValidator(stroke)).toBe(true);
    const columns = Array.from({ length: fixture.columns }, (_, index) => index);
    const rows = Array.from({ length: fixture.rows }, (_, index) => index);
    const original = rows.map(() => columns.map(() => fixture.initialHeightMillimetres));
    for (const [x, y, height] of fixture.seed) original[y]![x] = height;
    let current = original;
    const stamps = [stroke[0]!];
    for (let index = 1; index < stroke.length; index++) {
      const from = stroke[index - 1]!;
      const to = stroke[index]!;
      const delta = to.map((value, axis) => value - from[axis]!);
      const steps = Math.ceil(Math.max(...delta.map(Math.abs)) / Math.max(1, Math.floor((radius + 1) / 2)));
      for (let step = 1; step <= steps; step++) stamps.push(delta.map((value, axis) => Math.round(from[axis]! + value * step / steps)));
    }
    for (const [centerX, centerY] of stamps) {
      const previous = current;
      current = rows.map(y => columns.map(x => {
        const height = previous[y]![x]!;
        const normalized = Math.max(0, 1 - ((x - centerX!) ** 2 + (y - centerY!) ** 2) / (radius + 1) ** 2);
        if (operation === "level") return normalized > 0 ? original[stroke[0]![1]!]![stroke[0]![0]!]! : height;
        let delta = value * 1000 * normalized;
        if (operation === "smooth") {
          const neighbors = previous.slice(Math.max(0, y - 1), y + 2).flatMap(row => row.slice(Math.max(0, x - 1), x + 2));
          const average = neighbors.reduce((total, height) => total + height, 0) / neighbors.length;
          delta = (average - height) * normalized * value / 100;
        }
        return height + Math.sign(delta) * Math.round(Math.abs(delta));
      }));
    }
    const baseline = original.flat();
    const changed = current.flat().filter((height, index) => height !== baseline[index]).length;
    expect(changed).toBe(row.changed);
    for (const [x, y, height] of row.samples) expect(current[y]![x]).toBe(height);
    const preview = TerrainStrokePreview.create(original.flat(), fixture.columns, undefined, row.command, stroke[0] as unknown as TerrainBrushSample)!;
    const touched = new Set<number>();
    for (let count = 1; count <= stroke.length; count++) for (const ordinal of preview.follow(stroke.slice(0, count) as unknown as TerrainBrushSample[])) touched.add(ordinal);
    expect([...preview.heights]).toEqual(current.flat());
    expect(touched.size).toBeGreaterThanOrEqual(row.changed);
  }
  for (const command of fixture.invalidActions) {
    if ("stroke" in command && (command.operation === "raise-lower" || command.stroke === null)) {
      expect(pathValidator(command.stroke)).toBe(false);
    }
  }
  const overflow = fixture.overflowStroke[0]!;
  expect(pathValidator(overflow.command.stroke)).toBe(true);
  expect(overflow.seed[2]! + overflow.command.value * 1000).toBeGreaterThan(2147483647);
});

test("ramp and noise previews match the independent vectors the edit is checked against", () => {
  const original = Array.from({ length: fixture.rows }, () => Array<number>(fixture.columns).fill(fixture.initialHeightMillimetres));
  for (const [x, y, height] of fixture.seed) original[y!]![x!] = height!;
  for (const row of fixture.terrainEdits.filter((entry) => !("seed" in entry.command))) {
    const samples = row.command.stroke as unknown as TerrainBrushSample[];
    const preview = TerrainStrokePreview.create(original.flat(), fixture.columns, undefined, row.command, samples[0]!)!;
    for (let count = 1; count <= samples.length; count++) preview.follow(samples.slice(0, count));
    expect(preview.heights.reduce((sum, height) => sum + height, 0), JSON.stringify(row.command)).toBe(row.checksum);
    expect(original.flat().filter((height, index) => preview.heights[index] !== height).length).toBe(row.changed);
    for (const [x, y, height] of row.samples) expect(preview.heights[y! * fixture.columns + x!]).toBe(height);
  }
});

test("the preview leaves missing samples alone and refuses an edit the artifact would refuse", () => {
  const heights = [0, 0, 0, 0, 0, 0, 0, 0, 0];
  const brush = { operation: "raise-lower", radius: 1, value: 1 };
  const preview = TerrainStrokePreview.create(heights, 3, "1000", brush, [1, 1])!;
  preview.follow([[1, 1]]);
  expect([...preview.heights]).toEqual([500, 750, 500, 750, 0, 750, 500, 750, 500]);
  expect(TerrainStrokePreview.create(heights, 3, "1000", { ...brush, operation: "level" }, [1, 1])).toBeUndefined();
  expect(TerrainStrokePreview.create(heights, 3, undefined, { ...brush, operation: "flatten" }, [1, 1])).toBeUndefined();
});
