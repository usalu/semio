/** 🧪️ Independent model of the inspector's subject and tile toggles checked against `🧫️fixtures/🔍️inspection.json`. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔍️inspection.json";

const { slots, edges, tiles, rules } = fixture.document as { slots: { id: string; allowedTileIds?: string[] }[]; edges: { id: string }[]; tiles: { id: string }[]; rules: { id: string }[] };

const subject = (selection: string[]) => {
  const picked = slots.filter((slot) => selection.includes(slot.id)).map((slot) => slot.id);
  if (picked.length) return ["slots", ...picked];
  for (const [kind, items] of [["edge", edges], ["tile", tiles], ["rule", rules]] as const) {
    const found = items.find((item) => selection.includes(`${kind}:${item.id}`));
    if (found) return [kind, found.id];
  }
  return ["nothing"];
};

test("the selection names one subject with slots first", () => {
  for (const row of fixture.subjects) expect(subject(row.selection), row.selection.join()).toEqual(row.subject);
});

test("excluding and allowing a tile", () => {
  for (const row of fixture.toggles) {
    const held = slots.filter((slot) => row.ids.includes(slot.id)).map((slot) => tiles.map((tile) => tile.id).filter((id) => !slot.allowedTileIds?.length || slot.allowedTileIds.includes(id)));
    const allowed = held.every((set) => set.includes(row.tile));
    const union = new Set(held.flat());
    if (allowed) union.delete(row.tile);
    else union.add(row.tile);
    expect([allowed, [...union].sort()]).toEqual([row.allowed, row.next]);
  }
});

test("each neighbour row selects the slot at the other end of its edge", () => {
  const ends = fixture.document.edges as { id: string; fromSlotId: string; toSlotId: string }[];
  const [picked] = fixture.neighbourRows.selection;
  const rows = ends.flatMap((edge) => (edge.fromSlotId === picked ? [{ edge: edge.id, selects: edge.toSlotId }] : edge.toSlotId === picked ? [{ edge: edge.id, selects: edge.fromSlotId }] : []));
  expect(rows.sort((a, b) => a.edge.localeCompare(b.edge))).toEqual(fixture.neighbourRows.rows);
});
