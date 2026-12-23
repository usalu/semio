/** 🧪️ Independent model of preview picking checked against `🧫️fixtures/👆️pick.json`. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/👆️pick.json";

const { slots, edges } = fixture.document;
const corners = slots.flatMap((slot) => [[slot.x, slot.y], [slot.x + slot.width, slot.y + slot.height]]);
const [minX, maxX] = [Math.min(...corners.map((c) => c[0]!)), Math.max(...corners.map((c) => c[0]!))];
const [minY, maxY] = [Math.min(...corners.map((c) => c[1]!)), Math.max(...corners.map((c) => c[1]!))];
const scale = 640 / Math.max(maxX - minX, maxY - minY);
const world = (x: number, y: number) => [(x - (minX + maxX) / 2) * scale, (y - (minY + maxY) / 2) * scale] as const;

const pick = (x: number, y: number, zoom: number) => {
  const slot = [...slots].reverse().find((s) => {
    const [left, top] = world(s.x, s.y);
    const [right, bottom] = world(s.x + s.width, s.y + s.height);
    return x >= left && x <= right && y >= top && y <= bottom;
  });
  if (slot) return slot.id;
  const centre = (id: string) => {
    const s = slots.find((candidate) => candidate.id === id)!;
    return world(s.x + s.width / 2, s.y + s.height / 2);
  };
  const near = edges
    .map((edge) => {
      const [from, to] = [centre(edge.fromSlotId), centre(edge.toSlotId)];
      const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
      const along = Math.max(0, Math.min(1, ((x - from[0]) * dx + (y - from[1]) * dy) / (dx * dx + dy * dy)));
      return { id: edge.id, away: Math.hypot(x - from[0] - along * dx, y - from[1] - along * dy) };
    })
    .filter((hit) => hit.away <= 8 / zoom)
    .sort((left, right) => left.away - right.away)[0];
  return near ? `edge:${near.id}` : null;
};

test("every preview click", () => {
  for (const click of fixture.clicks) expect(pick(click.x, click.y, click.zoom), JSON.stringify(click)).toBe(click.picked);
});
