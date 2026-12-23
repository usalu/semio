/** 🧪️ Oracle for `🧫️fixtures/📏️large-documents.json`: the split into parts, the headless budgets and the refusal texts, recomputed independently. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/📏️large-documents.json";

const quoted = (text: string) => new TextEncoder().encode(JSON.stringify(text)).length;

test("a list over the limit is split in order into the stated parts", () => {
  const { payload, limit } = fixture.parts;
  const entries: [string, string, number][] = [
    ...Object.entries(payload.assignments).map(([slot, tile]): [string, string, number] => ["assignments", slot, quoted(slot) + quoted(tile) + 2]),
    ...payload.removed.map((slot): [string, string, number] => ["removed", slot, quoted(slot) + 1]),
    ...Object.entries(payload.open).map(([slot, open]): [string, string, number] => ["open", slot, quoted(slot) + open.tiles.reduce((sum, tile) => sum + quoted(tile) + 1, 0) + 24]),
    ...payload.trace.map((event): [string, string, number] => ["trace", event.slotId, quoted(event.slotId) + quoted(event.tileId) + 48]),
    ...payload.scope.map((slot): [string, string, number] => ["scope", slot, quoted(slot) + 1]),
  ];
  const parts: Record<string, string[]>[] = [{}];
  let used = 0;
  for (const [list, name, cost] of entries) {
    if (used > 0 && used + cost > limit) {
      parts.push({});
      used = 0;
    }
    used += cost;
    (parts.at(-1)![list] ??= []).push(name);
  }
  expect(parts).toEqual(fixture.parts.expected as Record<string, string[]>[]);
});

test("a headless budget grows with slots times tiles", () => {
  for (const row of fixture.headless) {
    const cells = row.slots * row.tiles;
    expect([row.fuel, row.items, row.bytes, row.microseconds]).toEqual([100_000_000 + 256 * cells, 16_000_000 + 64 * cells, Math.max(2 ** 30, cells * 256), 60_000_000 + 16 * cells]);
  }
});

test("every refusal has a notice code and both texts", () => {
  const notices = Object.values(fixture.refusals).map((row) => row.notice);
  expect(new Set(notices).size).toBe(notices.length);
  for (const row of Object.values(fixture.refusals)) for (const text of [row.en, row.de]) expect(text.length).toBeGreaterThan(10);
});
