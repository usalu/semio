/** 🧪️ Brute-force oracle for `🧫️fixtures/🔁️search-ends.json`: which documents have a solution at all and how many decisions a scanline search needs. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔁️search-ends.json";

type Document = (typeof fixture.cases)[number]["document"];

const allowed = (document: Document, a: string, b: string) => document.rules.some((rule) => rule.allowed && ((rule.tileAId === a && rule.tileBId === b) || (rule.tileAId === b && rule.tileBId === a)));

const fits = (document: Document, assigned: Map<string, string>) => document.edges.every((edge) => !assigned.has(edge.fromSlotId) || !assigned.has(edge.toSlotId) || allowed(document, assigned.get(edge.fromSlotId)!, assigned.get(edge.toSlotId)!));

const satisfiable = (document: Document, assigned = new Map<string, string>()): boolean => {
  const open = document.slots.find((slot) => !assigned.has(slot.id));
  if (!open) return true;
  return document.tiles.some((tile) => {
    const next = new Map(assigned).set(open.id, tile.id);
    return fits(document, next) && satisfiable(document, next);
  });
};

const propagate = (document: Document, domains: Map<string, string[]>) => {
  for (let changed = true; changed; ) {
    changed = false;
    for (const edge of document.edges)
      for (const [from, to] of [[edge.fromSlotId, edge.toSlotId], [edge.toSlotId, edge.fromSlotId]]) {
        const kept = domains.get(to)!.filter((tile) => domains.get(from)!.some((other) => allowed(document, other, tile)));
        if (kept.length !== domains.get(to)!.length) changed = !!domains.set(to, kept);
      }
  }
};

const decisionLevels = (document: Document) => {
  const domains = new Map(document.slots.map((slot) => [slot.id, document.tiles.map((tile) => tile.id)]));
  let levels = 0;
  for (;;) {
    if ([...domains.values()].some((tiles) => tiles.length === 0)) return levels;
    const open = document.slots.find((slot) => domains.get(slot.id)!.length > 1);
    if (!open) return levels;
    domains.set(open.id, [domains.get(open.id)![0]!]);
    levels += 1;
    propagate(document, domains);
  }
};

test("the cases state which documents have a solution and how deep the search goes", () => {
  for (const row of fixture.cases) {
    expect(satisfiable(row.document), row.id).toBe(row.satisfiable);
    expect(decisionLevels(row.document), row.id).toBe(row.decisionLevels);
    expect(row.end === "solved", row.id).toBe(row.satisfiable);
  }
  expect(satisfiable(fixture.resume.document as Document)).toBe(true);
});
