/** 👥️ The oracle of held values between people: what each sees, what is marked, what presence carries and what is committed. */
import { describe, expect, it } from "bun:test";
import fixture from "../../🧫️fixtures/🫳️hold/🔣️.json";

type Event = readonly [string, (string | number)?, (string | number)?, number?];

const sums: Record<string, readonly string[]> = fixture.graph.sums;

/** 🧮️ One replica: peers lie over the committed values, the own held value over the peers, and a run publishes what is held. */
function replica(events: readonly Event[]) {
  const committed = new Map<string, number>(Object.entries(fixture.graph.sliders));
  const peers = new Map<string, [string, number]>();
  let own: [string, number] | undefined;
  let published: [string, number][] = [];
  let commits = 0;
  for (const [kind, first, second, third] of events) {
    if (kind === "peer") peers.set(String(first), [String(second), third!]);
    else if (kind === "gone") peers.delete(String(first));
    else if (kind === "hold") own = [String(first), Number(second)];
    else if (kind === "release") {
      committed.set(own![0], Number(first));
      own = undefined;
      commits += 1;
    } else if (kind === "committed") committed.set(String(first), Number(second));
    else if (kind === "escape") own = undefined;
    else published = own ? [own] : [];
  }
  const rows = [...[...peers.keys()].sort().map((peer) => peers.get(peer)!), ...(own ? [own] : [])];
  const values = new Map([...committed, ...rows]);
  const value = (id: string): number => values.get(id) ?? sums[id]!.reduce((total, input) => total + value(input), 0);
  const provisional = new Set(rows.map(([id]) => id));
  for (const [id, inputs] of Object.entries(sums)) if (inputs.some((input) => provisional.has(input))) provisional.add(id);
  return { value, provisional: [...provisional], published, commits };
}

describe("values held by several people", () => {
  for (const row of fixture.peers) {
    it(row.name, () => {
      const result = replica(row.events as unknown as Event[]);
      expect(Object.fromEntries(Object.keys(row.shown).map((id) => [id, result.value(id)]))).toEqual(row.shown);
      expect([...result.provisional].sort()).toEqual([...row.provisional].sort());
      expect(result.published).toEqual(row.published as [string, number][]);
      expect(result.commits).toBe(row.commits);
    });
  }
});
