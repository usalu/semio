import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { createShardCommandIngressPages } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📜️wire/🟦️.ts";
import { ACTOR_BYTE_PAGE_BYTES, readActorBytePage } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📃️page/🟦️.ts";

const source = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/", import.meta.url);
const fixture: unknown = JSON.parse(readFileSync(new URL("🧪️metadata-cases.json", source), "utf8"));
const schema = JSON.parse(readFileSync(new URL("🧪️metadata-cases.schema.json", source), "utf8"));
type Row = {kind: number; metadata: number; negotiated: boolean; accepted: boolean; witness: boolean};

test("the browser shaper preserves negotiated demand and exact bytes on every fragment", () => {
  const valid = new Ajv().compile<Row[]>(schema);
  expect(valid(fixture)).toBe(true);
  if (!valid(fixture)) throw new Error(JSON.stringify(valid.errors));
  for (const row of fixture) {
    const bytes = Buffer.alloc(ACTOR_BYTE_PAGE_BYTES + 7, 0x6a);
    bytes[0] = row.kind;
    const owner = 19n;
    const generation = 23n;
    const seq = 29n;
    const create = () => createShardCommandIngressPages({
      owner, generation, seq, commandIndex: 0, commandCount: 1, instance: 5,
      command: bytes, metadata: row.metadata, commitWitnessNegotiated: row.negotiated,
    });
    if (!row.accepted) {
      expect(create).toThrow();
      continue;
    }
    const pages = create();
    expect(pages).toHaveLength(2);
    expect(pages.map(page => page.cursor)).toEqual([0, 1].map(pageIndex => ({
      owner, generation, seq, commandIndex: 0, commandCount: 1, instance: 5, kind: row.kind,
      itemCount: 0, metadata: row.witness ? 1 : 0, pageIndex, pageCount: 2,
    })));
    const expected = Buffer.from(bytes);
    bytes.fill(0);
    expect(Buffer.concat(pages.map(page => page.bytes)).equals(expected)).toBe(true);
    expect(Buffer.concat(pages.map(page => readActorBytePage(page.page))).equals(expected)).toBe(true);
  }
  const ordinary = createShardCommandIngressPages({
    owner: 19n, generation: 23n, seq: 29n, commandIndex: 0, commandCount: 1, instance: 5,
    command: Uint8Array.of(1, 0, 0),
  });
  expect(ordinary[0]?.cursor.metadata).toBe(0);
});
