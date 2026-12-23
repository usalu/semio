// 🖍️ An independent TypeScript fold of the fill tool's committed marks vector: the Rust ledger publishes these ticks, and
// this reader rebuilds the same candidate counts, marks and changed slots from the published fields alone.

import { describe, expect, it } from "bun:test";
import law from "../🧫️fixtures/🖍️marks.json";

type Tick = {
  readonly delta: boolean;
  readonly cells: Record<string, string>;
  readonly counts: Record<string, number>;
  readonly removed: readonly string[];
  readonly active: string | null;
  readonly wave: readonly string[];
  readonly conflict: string | null;
  readonly undone: readonly string[];
  readonly foldCounts: Record<string, number>;
  readonly laneSlots: string[];
};

const ticks = law.ticks.map((entry) => entry.expect as unknown as Tick);

const marked = (tick: Pick<Tick, "active" | "wave" | "conflict" | "undone">): string[] => [tick.active, ...tick.wave, tick.conflict, ...tick.undone].filter((slot): slot is string => typeof slot === "string");

describe("wfc3d fill marks vector", () => {
  it("rebuilds counts and changed slots from each published tick", () => {
    let cells: Record<string, string> = {};
    let counts: Record<string, number> = {};
    let held: Pick<Tick, "active" | "wave" | "conflict" | "undone"> = { active: null, wave: [], conflict: null, undone: [] };
    const look = (slot: string) => JSON.stringify([cells[slot], counts[slot], held.active === slot, held.wave.includes(slot), held.conflict === slot, held.undone.includes(slot)]);
    for (const [index, tick] of ticks.entries()) {
      const touched = new Set([...Object.keys(tick.counts), ...tick.removed, ...Object.keys(tick.cells), ...Object.keys(cells), ...marked(held), ...marked(tick)]);
      const before = new Map([...touched].map((slot) => [slot, look(slot)]));
      cells = { ...tick.cells };
      counts = Object.fromEntries(Object.entries({ ...(tick.delta ? counts : {}), ...tick.counts }).filter(([, count]) => count !== 1));
      held = tick;
      const changed = tick.delta ? [...touched].filter((slot) => look(slot) !== before.get(slot)) : [...new Set([...Object.keys(cells), ...Object.keys(counts), ...marked(tick)])];
      expect(counts, `tick ${index}`).toEqual(tick.foldCounts);
      expect(changed.sort(), `tick ${index}`).toEqual(tick.laneSlots);
    }
  });
});
