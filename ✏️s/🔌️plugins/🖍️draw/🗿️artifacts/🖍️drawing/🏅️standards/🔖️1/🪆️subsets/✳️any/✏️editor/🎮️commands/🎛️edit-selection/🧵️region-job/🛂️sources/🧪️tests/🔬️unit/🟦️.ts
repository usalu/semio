/** 🧪️ Source comparison cases shared with the Rust module. */
import { expect, test } from "bun:test";
import fixture from "../../🧫️fixtures/🔣️.json";
import { refusal, sourceChanged, sources, type SourceLayer } from "../../🟦️.ts";

type Edit = { set?: string; delete?: string; move?: string; to?: number; wrap?: string; in?: string } & Partial<SourceLayer>;
function apply(layers: SourceLayer[], edit: Edit): SourceLayer[] {
  const { set, delete: removed, move, to, wrap, in: group, ...values } = edit;
  const next = layers.filter(layer => layer.id !== removed).map((layer): SourceLayer => layer.id === wrap ? { id: group!, kind: "group", x: values.x, children: [layer] } : ({ ...layer, ...(layer.id === set ? values : {}), ...(layer.children ? { children: apply(layer.children, edit) } : {}) }));
  const at = next.findIndex(layer => layer.id === move);
  if (at >= 0) next.splice(to!, 0, ...next.splice(at, 1));
  return next;
}

for (const row of fixture.cases as unknown as { name: string; reads: string[]; ids: string[]; edits: Edit[]; answer: string[]; items?: number; minimumTurns?: number }[]) test("source comparison: " + row.name, () => {
  const base = fixture.layers as unknown as SourceLayer[], current = row.edits.reduce(apply, base);
  const reads = { stroke: row.reads.includes("stroke"), fill: row.reads.includes("fill"), rule: row.reads.includes("rule") };
  const items = row.items ?? 65536;
  let answer = ["settled"], turns = 1, left = items;
  sources: for (const id of sources(base, row.ids)) {
    let position = 0;
    for (;;) {
      const cursor = { position, items: left };
      const result = sourceChanged(base, current, id, reads, cursor);
      position = cursor.position;
      left = cursor.items;
      if (result === false) break;
      if (result === true) { answer = ["refused", id, refusal(base, current, id)]; break sources; }
      left = items;
      expect(++turns).toBeLessThan(1_000_000);
    }
  }
  expect(answer).toEqual(row.answer);
  expect(turns).toBeGreaterThanOrEqual(row.minimumTurns ?? 1);
});
