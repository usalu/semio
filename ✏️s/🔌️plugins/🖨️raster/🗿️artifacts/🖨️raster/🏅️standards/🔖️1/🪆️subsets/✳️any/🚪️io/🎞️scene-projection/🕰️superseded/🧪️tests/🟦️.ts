/** 🕰️ Superseded images, the TypeScript twin of `🦀️.rs`: the shared transfers replayed. Oracles: lodash derives the named parts,
 * the distinct held bytes and their sum; lru-cache keeps the surfaces least recently published first. */
import { describe, expect, test } from "bun:test";
import { LRUCache } from "lru-cache";
import intersection from "lodash/intersection.js";
import sortBy from "lodash/sortBy.js";
import sumBy from "lodash/sumBy.js";
import uniqBy from "lodash/uniqBy.js";
import fixture from "./🧫️fixtures/🔣️.json";

type Held = { reference: string; fetched: boolean };
type Slot = { current: string; held?: Held };
type Slots = Map<string, Slot>;

const bytes = (reference: string) => Number(reference.slice(reference.lastIndexOf(".") + 1));
const named = (reference: string, asked: readonly string[]) => intersection(reference.split("+"), asked).length > 0;

function advance(slot: Slot | undefined, image: string, asked: readonly string[]): Slot {
  if (!slot) return { current: image };
  let held = slot.held && (named(slot.held.reference, asked) ? { ...slot.held, fetched: true } : !slot.held.fetched && !asked.length ? slot.held : undefined);
  const fetched = named(slot.current, asked);
  if (slot.current !== image && !held && (fetched || !asked.length)) held = { reference: slot.current, fetched };
  return { current: image, held: held?.reference === image ? undefined : held };
}

function createSuperseded(budget: number) {
  const surfaces = new LRUCache<string, Slots>({ max: 32 });
  const oldestFirst = () => [...surfaces.rvalues()];
  const heldBytes = () => sumBy(uniqBy(oldestFirst().flatMap((slots) => [...slots.values()].flatMap((slot) => slot.held ?? [])), "reference"), (held) => bytes(held.reference));
  return (surface: string, current: Record<string, string>, asked: readonly string[]) => {
    const before = surfaces.get(surface);
    const after: Slots = new Map(sortBy(Object.entries(current), ([name]) => name).map(([name, image]) => [name, advance(before?.get(name), image, asked)]));
    surfaces.set(surface, after);
    while (heldBytes() > budget) {
      const slot = oldestFirst().flatMap((slots) => [...slots.values()]).find((candidate) => candidate.held);
      if (!slot) break;
      slot.held = undefined;
    }
    return [...after.values()].flatMap((slot) => (slot.held ? [slot.held.reference] : []));
  };
}

describe("superseded raster images", () => {
  test.each(fixture.cases.map((row) => [row.name, row] as const))("%s", (_name, row) => {
    const publish = createSuperseded(fixture.budget);
    for (const step of row.steps) expect(publish(step.window, step.current as Record<string, string>, step.asked)).toEqual(step.served);
  });
});
