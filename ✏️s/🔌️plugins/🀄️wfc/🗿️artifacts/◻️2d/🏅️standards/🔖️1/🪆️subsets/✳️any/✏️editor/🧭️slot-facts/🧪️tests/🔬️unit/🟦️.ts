/** 🧪️ Independent check of `🧫️fixtures/🧭️slot-facts.json`: set comprehension over rules and a fixpoint closure, no code shared with the Rust implementation. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🧭️slot-facts.json";

const { slots, edges, tiles, rules } = fixture.document;
type Rule = (typeof rules)[number] & { relation?: string };
const naming = (relation: string, a: string, b: string) => (rules as Rule[]).filter((rule) => (rule.relation ?? relation) === relation && [`${a}|${b}`, `${b}|${a}`].includes(`${rule.tileAId}|${rule.tileBId}`));
const compatible = (relation: string, a: string, b: string) => naming(relation, a, b).length > 0 && naming(relation, a, b).every((rule) => rule.allowed);
const touching = (ids: string[]) => edges.flatMap((edge) => [...(ids.includes(edge.fromSlotId) ? [edge.toSlotId] : []), ...(ids.includes(edge.toSlotId) ? [edge.fromSlotId] : [])]);
const ordered = (ids: string[]) => slots.map((slot) => slot.id).filter((id) => ids.includes(id));
const closure = (ids: string[]): string[] => {
  const grown = ordered([...ids, ...touching(ids)]);
  return grown.length === ordered(ids).length ? grown : closure(grown);
};

test("compatibility and authored candidates", () => {
  for (const row of fixture.compatible) expect(compatible(row.relation, row.a, row.b)).toBe(row.expected);
  for (const [id, expected] of Object.entries(fixture.authored)) {
    const slot = slots.find((candidate) => candidate.id === id) as { pinnedTileId?: string; allowedTileIds?: string[] };
    const all = tiles.map((tile) => tile.id);
    expect(slot.pinnedTileId ? [slot.pinnedTileId] : all.filter((tile) => !slot.allowedTileIds || slot.allowedTileIds.includes(tile))).toEqual(expected);
  }
});

test("neighbours, neighbourhood, connectivity and support", () => {
  for (const [id, expected] of Object.entries(fixture.neighbours)) {
    const rows = edges.filter((edge) => edge.fromSlotId === id || edge.toSlotId === id).map((edge) => [edge.id, edge.relation, edge.fromSlotId === id ? edge.toSlotId : edge.fromSlotId]);
    expect(rows.sort((l, r) => `${l[1]}|${l[2]}`.localeCompare(`${r[1]}|${r[2]}`))).toEqual(expected);
  }
  for (const row of fixture.withNeighbours) expect(ordered([...row.selected, ...touching(row.selected)])).toEqual(row.expected);
  for (const row of fixture.connected) expect(closure(row.selected)).toEqual(row.expected);
  for (const row of fixture.supported) expect(row.theirs.filter((other) => row.mine.some((own) => compatible(row.relation, own, other)))).toEqual(row.expected);
});
