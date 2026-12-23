/** 🧪️ Independent model of manual collapse checked against `🧫️fixtures/✋️manual-collapse.json`. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/✋️manual-collapse.json";

type Held = { pinnedTileId?: string; allowedTileIds?: string[] };
const tiles = fixture.document.tiles.map((tile) => tile.id);
const held = (slot: Held): Held => ({ ...(slot.pinnedTileId ? { pinnedTileId: slot.pinnedTileId } : {}), ...(slot.allowedTileIds?.length ? { allowedTileIds: slot.allowedTileIds } : {}) });

test("every manual collapse case", () => {
  for (const row of fixture.cases as { action: string; ids: string[]; tile?: string; tiles?: string[]; refused?: number; shown?: Record<string, string>; after: Record<string, Held>; steps: number; name: string }[]) {
    let steps = 0;
    const bars = (slot: Held, tile: string) => !!slot.allowedTileIds?.length && !slot.allowedTileIds.includes(tile);
    const barring = row.action === "pin" ? (fixture.document.slots as (Held & { id: string })[]).filter((slot) => row.ids.includes(slot.id) && bars(slot, row.tile!)).length : 0;
    expect(barring, row.name).toBe(row.refused ?? 0);
    const after: Record<string, Held> = {};
    for (const slot of fixture.document.slots as (Held & { id: string })[]) {
      const next = held(slot);
      const picked = row.ids.includes(slot.id) || (row.action === "keep" && row.ids.length === 0);
      if (picked && row.action === "pin" && !barring) {
        if (next.pinnedTileId !== row.tile) (next.pinnedTileId = row.tile), steps++;
      }
      if (picked && row.action === "keep" && row.shown?.[slot.id] && !bars(next, row.shown[slot.id]) && next.pinnedTileId !== row.shown[slot.id]) (next.pinnedTileId = row.shown[slot.id]), steps++;
      if (picked && (row.action === "release" || row.action === "restrict")) {
        const unique = [...new Set(row.tiles ?? [])].sort();
        const kept = row.action === "release" || tiles.every((tile) => unique.includes(tile)) ? [] : unique;
        if (row.action === "release" && next.pinnedTileId) delete next.pinnedTileId, steps++;
        if (kept.length && next.pinnedTileId && !kept.includes(next.pinnedTileId)) delete next.pinnedTileId;
        if ((next.allowedTileIds ?? []).join() !== kept.join()) (next.allowedTileIds = kept), steps++;
      }
      after[slot.id] = held(next);
    }
    if (row.action === "keep") steps = Math.min(steps, 1);
    expect(after, row.name).toEqual(row.after);
    expect(steps, row.name).toBe(row.steps);
  }
});
