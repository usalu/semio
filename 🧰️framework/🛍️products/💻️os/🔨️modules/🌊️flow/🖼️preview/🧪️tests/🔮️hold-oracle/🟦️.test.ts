/** 🔮️ The oracle of evaluation during a held interaction: what is computed, shown, committed and written. */
import { describe, expect, it } from "bun:test";
import fixture from "../../🧫️fixtures/🫳️hold/🔣️.json";

type Event = readonly [string, (string | number)?, number?];

const sums: Record<string, readonly string[]> = fixture.graph.sums;
const order = Object.keys(sums);

/** 🧮️ Runs one case: a pass computes one node per slice from the values of the moment, and keeps results whose inputs did not change. */
function run(events: readonly Event[]) {
  const committed: Record<string, number> = { ...fixture.graph.sliders };
  let held: Record<string, number> = {};
  const cache = new Map<string, { readonly inputs: string; readonly value: number }>();
  const computed: string[] = [];
  const written: number[] = [];
  let commits = 0;
  let dragged = "";
  const value = (id: string): number => held[id] ?? committed[id] ?? cache.get(id)!.value;
  const stale = () => order.find((id) => cache.get(id)?.inputs !== JSON.stringify(sums[id]!.map(value)));
  const slice = () => {
    const id = stale();
    if (id === undefined) return false;
    const inputs = sums[id]!.map(value);
    cache.set(id, { inputs: JSON.stringify(inputs), value: inputs.reduce((total, next) => total + next, 0) });
    computed.push(id);
    return true;
  };
  const drain = () => {
    while (slice());
    if (commits > written.length && Object.keys(held).length === 0) written.push(value(fixture.graph.writers.document));
  };
  while (slice());
  computed.length = 0;
  for (const [kind, first, second] of events) {
    if (kind === "hold") held = { ...held, [(dragged = String(first))]: second! };
    else if (kind === "release") {
      committed[dragged] = Number(first);
      held = {};
      commits += 1;
    } else if (kind === "escape") held = {};
    else if (kind === "slice") slice();
    else drain();
  }
  return { computed, value, commits, written };
}

describe("evaluation while a control is held", () => {
  for (const row of fixture.cases) {
    it(row.name, () => {
      const result = run(row.events as unknown as Event[]);
      expect(result.computed).toEqual(row.computed);
      expect(Object.fromEntries(Object.keys(row.shown).map((id) => [id, result.value(id)]))).toEqual(row.shown);
      expect(result.commits).toBe(row.commits);
      expect(result.written).toEqual(row.written);
    });
  }
});
