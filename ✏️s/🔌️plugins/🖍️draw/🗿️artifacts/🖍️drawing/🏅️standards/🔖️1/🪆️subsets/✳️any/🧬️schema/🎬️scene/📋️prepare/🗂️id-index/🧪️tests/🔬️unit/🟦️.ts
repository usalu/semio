/** 🧪️ Shared lookup cases, checked against a native Map. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { IdIndex, idHash } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import rows from "../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🗂️id-index/🔣️.json";

const build = (ids: readonly string[], seed = 0x5eed): IdIndex => {
  const index = new IdIndex(seed);
  ids.forEach((id, at) => {
    while (index.advance(Number.MAX_SAFE_INTEGER).kind !== "ready");
    expect(index.insert(id, at)).toBe(true);
  });
  return index;
};

const validate = new Ajv({ strict: false, allowUnionTypes: true }).compile(schema);
for (const row of rows) test(`id index: ${row.name}`, () => {
  expect(validate(row)).toBe(true);
  const ids = row.ids as string[];
  for (const index of [0, 1, 0x9e3779b9].map(seed => build(ids, seed))) for (const query of row.queries as { key: string; from?: number; first: number | null }[])
    expect(index.find(query.key, at => ids[at]!, at => at >= (query.from ?? 0)) ?? null).toBe(query.first);
});

test("an index of 20,000 ids agrees with a Map and frees everything", () => {
  const ids = Array.from({ length: 20_000 }, (_, at) => `layer-${at % 101 === 100 ? at - 100 : at}`), map = new Map<string, number>();
  ids.forEach((id, at) => map.has(id) || map.set(id, at));
  const index = build(ids);
  for (const id of ids) expect(index.find(id, at => ids[at]!)).toBe(map.get(id)!);
  let freed = index.release(Number.MAX_SAFE_INTEGER);
  while ("done" in freed && freed.done > 0) freed = index.release(Number.MAX_SAFE_INTEGER);
  expect(index.allocatedBytes).toBe(0);
});

test("ids crowded into one slot under one seed spread under another", () => {
  const crowded: string[] = [];
  for (let at = 0; crowded.length < 256 && at < 1_000_000; at++) if ((idHash(1, `layer-${at}`) & 1023) === 0) crowded.push(`layer-${at}`);
  expect(new Set(crowded.map(id => idHash(2, id) & 1023)).size).toBeGreaterThan(200);
});
