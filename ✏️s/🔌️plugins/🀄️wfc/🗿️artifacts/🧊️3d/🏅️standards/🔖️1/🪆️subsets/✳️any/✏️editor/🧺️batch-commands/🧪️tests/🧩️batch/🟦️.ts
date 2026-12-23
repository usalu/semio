// 🧺️ An independent model of the multi-slot commands over the committed batch vector the Rust editor answers.

import { describe, expect, it } from "bun:test";
import law from "../🧫️fixtures/🧺️batch.json";

type Slot = { id: string; pin: string | null; restriction: string[] };

function apply(command: string, targets: readonly string[], named: readonly string[]): { slots: Slot[]; mutations: number } {
  let mutations = 0;
  const tiles = [...new Set(named)].sort();
  const slots = law.slots.map((source) => {
    const slot: Slot = { id: source.id, pin: source.pin, restriction: [...source.restriction] };
    const set = (pin: string | null, restriction: string[]): void => {
      mutations += Number(pin !== slot.pin) + Number(restriction.join() !== slot.restriction.join());
      slot.pin = pin;
      slot.restriction = restriction;
    };
    if (!targets.includes(slot.id) && !(command === "keep" && targets.length === 0)) return slot;
    if (command === "pin") set(tiles[0]!, slot.restriction.length === 0 || slot.restriction.includes(tiles[0]!) ? slot.restriction : []);
    if (command === "release") set(null, []);
    if (command === "keep") set((law.shown as Record<string, string>)[slot.id] ?? slot.pin, slot.restriction);
    if (command === "restrict") {
      const restriction = tiles.length === law.tiles.length ? [] : tiles;
      set(slot.pin !== null && restriction.length > 0 && !restriction.includes(slot.pin) ? null : slot.pin, restriction);
    }
    return slot;
  });
  return { slots, mutations: command === "keep" ? Math.min(mutations, 1) : mutations };
}

describe("wfc3d batch command vector", () => {
  it.each(law.cases)("$command on $slots with $tiles", ({ command, slots, tiles, expected, mutations }) => {
    const result = apply(command, slots as string[], tiles as string[]);
    expect(result.slots.map((slot) => [slot.pin, slot.restriction])).toEqual(expected as unknown as [string | null, string[]][]);
    expect(result.mutations).toBe(mutations);
  });
});
