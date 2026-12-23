// 🕸️ An independent breadth-first search over the committed neighbourhood vector the Rust editor answers.

import { describe, expect, it } from "bun:test";
import law from "../../🧫️fixtures/🕸️within.json";

function within(seeds: readonly string[], depth: number | null): string[] {
  const declared = new Set(law.slots);
  const distance = new Map(seeds.filter((seed) => declared.has(seed)).map((seed) => [seed, 0]));
  const queue = [...distance.keys()];
  for (let head = 0; head < queue.length; head += 1) {
    const slot = queue[head]!;
    if (depth !== null && distance.get(slot)! >= depth) continue;
    for (const [from, to] of law.edges) {
      const next = from === slot ? to : to === slot ? from : undefined;
      if (next === undefined || !declared.has(next) || distance.has(next)) continue;
      distance.set(next, distance.get(slot)! + 1);
      queue.push(next);
    }
  }
  return [...distance.keys()].sort();
}

describe("wfc3d neighbourhood vector", () => {
  it.each(law.cases)("finds $expected from $seeds up to $depth", ({ seeds, depth, expected }) => {
    expect(within(seeds as string[], depth)).toEqual(expected as string[]);
  });
});
