import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./🔣️.json";

const plugins = new URL("../../../🔌️plugins/", import.meta.url);

for (const row of fixture.cases) {
  test(`${"case" in row ? row.case : row.name} history selects the authored tagged frame`, () => {
    const source = new URL(row.source, plugins);
    const protocol = readFileSync(new URL("📡️.protocol.semio", source), "utf8");
    const codec = readFileSync(new URL("🦀️.rs", source), "utf8");
    const registration = "registration" in row ? readFileSync(new URL(row.registration, plugins), "utf8") : codec;
    const records = Array.from(protocol.matchAll(/^record (\S+) tag=(\d+)$/gm), ([, kind, tag]) => ({ kind, tag: Number(tag) }));
    const db = new Database(":memory:");
    try {
      const expected = db.query<{ header: string }, [string, string]>(`
        SELECT hex(char(1, json_extract(value, '$.tag'))) AS header
        FROM json_each(?1)
        WHERE json_extract(value, '$.kind') = ?2 AND json_extract(value, '$.tag') BETWEEN 0 AND 127
      `);
      expect(expected.get(JSON.stringify(records), row.kind)).toEqual({ header: row.header });
      expect(codec).toContain("dsl::variants_binary::encode_tagged_op(");
      const receiver = "receiver" in row ? ", " + row.receiver : "";
      const protocolSource = "registration" in row ? "include_str!(\"../../🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio\")" : "COMPONENT_PROTOCOL_SEMIO";
      expect(registration).toContain(`dsl::artifact_persisted_tagged_binary_operation!(${row.name}, ${protocolSource}${receiver});`);
    } finally { db.close(); }
  });
}
