/** 🔲️ The marquee fixture re-decided by `polygon-clipping`: a frame is hit when its turned outline and the rectangle share area or an edge. */
import { test, expect } from "bun:test";
import polygonClipping, { type Ring } from "polygon-clipping";
import cases from "../🧫️fixtures/🔣️.json";

const GRACE = 1e-6;

function outline(frame: { x: number; y: number; w: number; h: number; rotation: number }): Ring {
  const cx = frame.x + frame.w / 2, cy = frame.y + frame.h / 2, cos = Math.cos(frame.rotation), sin = Math.sin(frame.rotation);
  return [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([sx, sy]) => {
    const dx = (sx! * frame.w) / 2, dy = (sy! * frame.h) / 2;
    return [cx + dx * cos - dy * sin, cy + dx * sin + dy * cos];
  });
}

const selectable = (frame: (typeof cases.frames)[number]) => {
  const layer = cases.layers.find((layer) => layer.id === frame.layer)!;
  return layer.visible && !layer.locked && !("locked" in frame && frame.locked) && !("visible" in frame && frame.visible === false);
};

for (const row of cases.cases)
  test(`marquee: ${row.name}`, () => {
    const [ax, ay, bx, by] = row.rect as [number, number, number, number];
    const x0 = Math.min(ax, bx) - GRACE, y0 = Math.min(ay, by) - GRACE, x1 = Math.max(ax, bx) + GRACE, y1 = Math.max(ay, by) + GRACE;
    const rect: Ring = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    expect(cases.frames.filter((frame) => selectable(frame) && polygonClipping.intersection([outline(frame)], [rect]).length > 0).map((frame) => frame.id)).toEqual(row.hits);
  });
