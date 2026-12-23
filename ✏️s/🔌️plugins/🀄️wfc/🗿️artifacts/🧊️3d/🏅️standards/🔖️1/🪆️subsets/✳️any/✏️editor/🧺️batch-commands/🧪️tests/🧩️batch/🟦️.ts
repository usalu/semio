// 🧺️ An independent model of the multi-slot commands over the committed batch vector the Rust editor answers.

import { describe, expect, it } from "bun:test";
import law from "../🧫️fixtures/🧺️batch.json";

type Slot = { id: string; pin: string | null; restriction: string[] };

function apply(command: string, targets: readonly string[], named: readonly string[], shown: Record<string, string>): { slots: Slot[]; mutations: number; refused: number } {
  let mutations = 0;
  let refused = 0;
  const tiles = [...new Set(named)].sort();
  const slots = law.slots.map((source) => {
    const slot: Slot = { id: source.id, pin: source.pin, restriction: [...source.restriction] };
    const set = (pin: string | null, restriction: string[]): void => {
      mutations += Number(pin !== slot.pin) + Number(restriction.join() !== slot.restriction.join());
      slot.pin = pin;
      slot.restriction = restriction;
    };
    if (!targets.includes(slot.id) && !(command === "keep" && targets.length === 0)) return slot;
    const pin = (tile: string): void => {
      if (slot.restriction.length === 0 || slot.restriction.includes(tile)) set(tile, slot.restriction);
      else refused += 1;
    };
    if (command === "pin") pin(tiles[0]!);
    if (command === "release") set(null, []);
    if (command === "keep") {
      const tile = shown[slot.id];
      if (tile !== undefined && tile !== slot.pin) pin(tile);
    }
    if (command === "restrict") {
      const restriction = tiles.length === law.tiles.length ? [] : tiles;
      mutations += Number(restriction.join() !== slot.restriction.join());
      if (slot.pin !== null && restriction.length > 0 && !restriction.includes(slot.pin)) slot.pin = null;
      slot.restriction = restriction;
    }
    return slot;
  });
  if (refused > 0) return { slots: law.slots.map((source) => ({ id: source.id, pin: source.pin, restriction: [...source.restriction] })), mutations: 0, refused };
  return { slots, mutations: command === "keep" ? Math.min(mutations, 1) : mutations, refused };
}

describe("wfc3d batch command vector", () => {
  it.each(law.cases)("$command on $slots with $tiles", (item) => {
    const { command, slots, tiles, expected, mutations } = item;
    const result = apply(command, slots as string[], tiles as string[], ("shown" in item ? item.shown : law.shown) as Record<string, string>);
    expect(result.refused).toBe("refused" in item ? (item.refused as number) : 0);
    expect(result.slots.map((slot) => [slot.pin, slot.restriction])).toEqual(expected as unknown as [string | null, string[]][]);
    expect(result.mutations).toBe(mutations);
  });
});
