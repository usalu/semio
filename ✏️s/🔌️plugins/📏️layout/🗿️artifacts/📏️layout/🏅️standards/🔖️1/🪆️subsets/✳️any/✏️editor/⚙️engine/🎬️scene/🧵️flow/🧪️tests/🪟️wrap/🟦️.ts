/** 🪟️ The wrap corpus recomputed with polygon-clipping: each line's free gaps are what the obstacles clipped to that line leave. */
import polygonClipping from "polygon-clipping";
import { describe, expect, it } from "vitest";
import corpus from "../wrap.json" with { type: "json" };
import { obstacleQuad, TextFlowCursor, wrapSlot, type FlowBounds, type FlowFrame, type FlowObstacle, type WrapPosition } from "../../🟦️.ts";

type Pair = [number, number];
const NARROWEST_GAP = 3;

function slots(obstacles: Pair[][]): number[][] {
  const [left, top, width, height] = corpus.column as [number, number, number, number], line = corpus.line, right = left + width;
  const found: number[][] = [];
  let open: number[] | null = null;
  for (let row = 0; (row + 1) * line <= height; row++) {
    const y = top + row * line;
    const band: Pair[] = [[left, y], [right, y], [right, y + line], [left, y + line]];
    const taken = obstacles
      .flatMap((obstacle) => polygonClipping.intersection([band], [obstacle]).map((piece) => piece[0]!.map(([x]) => x)))
      .map((xs): Pair => [Math.min(...xs), Math.max(...xs)])
      .sort((a, b) => a[0] - b[0]);
    if (!taken.length) {
      if (open) open[3]! += line;
      else found.push((open = [left, y, width, line]));
      continue;
    }
    open = null;
    let start = left;
    for (const [from, to] of [...taken, [right, right] as Pair]) {
      if (from - start >= line * NARROWEST_GAP) found.push([start, y, from - start, line]);
      start = Math.max(start, to);
    }
  }
  return found;
}

describe("layout wrap corpus", () => {
  it("expects the gaps an independent clipper leaves on every line", () => {
    for (const row of corpus.cases) {
      const actual = slots(row.obstacles as Pair[][]);
      expect(actual.length, row.name).toBe(row.slots.length);
      actual.forEach((slot, at) => slot.forEach((value, column) => expect(value, row.name).toBeCloseTo(row.slots[at]![column]!, 4)));
    }
  });
});

const bounds = ([x, y, width, height, rotation]: number[]): FlowBounds => ({ x: x!, y: y!, width: width!, height: height!, rotation: rotation! });
const near = (actual: readonly (readonly number[])[], wanted: readonly (readonly number[])[], name: string) => {
  expect(actual.length, name).toBe(wanted.length);
  actual.forEach((row, at) => row.forEach((value, column) => expect(value, name).toBeCloseTo(wanted[at]![column]!, 4)));
};

describe("layout wrap twin", () => {
  it("cuts the portable slots", () => {
    const [x, y, width, height] = corpus.column as [number, number, number, number];
    for (const row of corpus.cases) {
      const obstacles = row.obstacles as unknown as FlowObstacle[], found: number[][] = [];
      let from: WrapPosition = { line: 0, x: 0 };
      for (let slot; found.length < 64 && (slot = wrapSlot({ x, y, width, height }, corpus.line, obstacles.length, (at) => obstacles[at], from)); from = slot.after) found.push([slot.rect.x, slot.rect.y, slot.rect.width, slot.rect.height]);
      near(found, row.slots, row.name);
    }
  });

  it("turns obstacles into the text frame's space", () => {
    for (const row of corpus.quads) near(obstacleQuad(bounds(corpus.turned.obstacle), row.contour, bounds(corpus.turned.text)), row.quad, row.name);
  });

  it("flows round obstacles and ends a covered frame overset", () => {
    const frame: FlowFrame = { pageIndex: 0, frameIndex: 0, parent: false, storyIndex: 0, next: null, columns: 1, gutter: 0, bounds: { x: 0, y: 0, width: 200, height: 100, rotation: 0 }, inset: { x: 0, y: 0, width: 200, height: 100 } };
    for (const row of corpus.flows) {
      const obstacles = row.obstacles as unknown as FlowObstacle[], text = new TextEncoder().encode("abc"), cursor = new TextFlowCursor(0), regions: number[][] = [];
      const source = { length: 1, get: () => frame, lineHeight: () => 10, obstacleCount: () => obstacles.length, obstacle: (_: number, at: number) => obstacles[at] };
      let status = "progress";
      for (let turn = 0; turn < 16 && (status === "progress" || status === "region"); turn++) {
        const step = cursor.advanceSource(source, text, 1);
        status = step.kind;
        if (step.kind !== "region") continue;
        regions.push([step.region.rect.x, step.region.rect.y, step.region.rect.width, step.region.rect.height]);
        cursor.accept(text, Math.min(regions.length, text.length));
      }
      near(regions, row.regions, row.name);
      expect(status, row.name).toBe(row.status);
    }
  });
});

