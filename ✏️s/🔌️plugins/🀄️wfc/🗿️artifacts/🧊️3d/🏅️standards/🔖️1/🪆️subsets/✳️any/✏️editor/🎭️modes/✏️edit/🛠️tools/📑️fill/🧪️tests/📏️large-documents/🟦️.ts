// 📏️ An independent reading of the large-document vector: every engine stop code has both texts, a tick lists only what changed and the headless budget follows slots times tiles.

import { describe, expect, it } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import law from "../🧫️fixtures/📏️large-documents.json";

const engine = join(import.meta.dir, "../../../../../../../../../../../../../⚙️engine/💼️job");

const sources = readdirSync(engine, { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .flatMap((entry) => readdirSync(join(engine, entry.name)).filter((name) => name.endsWith(".rs")).map((name) => readFileSync(join(engine, entry.name, name), "utf8")));

describe("wfc3d large documents", () => {
  it("has an English and a German text for every engine stop code", () => {
    const codes = new Set(sources.flatMap((source) => [...source.matchAll(/"(wfc-[a-z-]+)"/g)].map((match) => match[1]!)));
    expect(codes.size).toBeGreaterThan(20);
    const refusals: Record<string, { notice: string; en: string; de: string }> = law.refusals;
    for (const code of codes) {
      expect(refusals[code]?.en, code).toBeTruthy();
      expect(refusals[code]?.de, code).toBeTruthy();
    }
    for (const [code, refusal] of Object.entries(refusals)) expect(refusal.notice, code).toMatch(/^[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*){2,}$/);
    expect(new Set(Object.values(refusals).map((refusal) => refusal.notice)).size).toBe(Object.keys(refusals).length);
  });

  it("lists only the changed slots in a tick", () => {
    const decided = new Map<number, number>();
    const counts = new Map<number, number>();
    for (const change of law.ledger.changes) {
      counts.set(change.node, change.count);
      if (change.pattern === null) decided.delete(change.node);
      else decided.set(change.node, change.pattern);
    }
    expect(Object.fromEntries([...decided].map(([node, pattern]) => [`slot-${node}`, law.ledger.tiles[pattern]]))).toEqual(law.ledger.expect.assignments);
    expect(Object.fromEntries([...counts].filter(([, count]) => count !== 1).map(([node, count]) => [`slot-${node}`, count]))).toEqual(law.ledger.expect.counts);
  });

  it("derives the headless budget from slots times tiles", () => {
    for (const { slots, tiles, ...expected } of law.budgets) {
      const cells = Math.max(slots, 1) * Math.max(tiles, 1);
      expect({ fuel: 100_000_000 + 256 * cells, items: 16_000_000 + 64 * cells, bytes: Math.max(2 ** 30, cells * 256), microseconds: 60_000_000 + 16 * cells }).toEqual(expected);
    }
  });
});
