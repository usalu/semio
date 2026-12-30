import { expect, test } from "bun:test";
import { resolve } from "node:path";
import cases from "./🧫️copy-command-pages.json";
const framework = resolve("🧰️framework/🔨️modules/🎭️actor");
const { createShardCommandIngressPages, shardCommandMaximumPages } = await import(resolve(framework, "📮️shard-client/📜️wire/🟦️.ts"));
const candidate = process.env.SEMIO_REMODEL_EXPLORATORY_COPY_CEILING === "1";
const { ACTOR_BYTE_PAGE_BYTES } = await import(resolve(framework, "📃️page/🟦️.ts"));

for (const row of cases) test(`command ${row.tag} with ${row.bytes} bytes`, () => {
  const count = Math.ceil(row.bytes / ACTOR_BYTE_PAGE_BYTES);
  const expected = !candidate && row.tag === 52 ? row.bytes <= 8 * 1024 * 1024 : row.admit;
  expect(count <= shardCommandMaximumPages(row.tag)).toBe(expected);
  if (!expected || !("split" in row)) return;
  const command = new Uint8Array(row.bytes).map((_, index) => index % 251);
  command[0] = row.tag;
  const pages = createShardCommandIngressPages({ owner: 5n, generation: 9n, commandIndex: 0, commandCount: 1, instance: 13, seq: 21n, command });
  expect(pages).toHaveLength(count);
  const joined = new Uint8Array(row.bytes);
  for (const [index, page] of pages.entries()) {
    expect(page.cursor).toMatchObject({ kind: row.tag, pageIndex: index, pageCount: count, owner: 5n, generation: 9n, instance: 13, seq: 21n });
    joined.set(page.bytes, index * ACTOR_BYTE_PAGE_BYTES);
  }
  expect(Buffer.compare(joined, command)).toBe(0);
});
