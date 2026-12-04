import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./🔣️.json";

const root = new URL("../../../🔌️plugins/", import.meta.url);

for (const row of fixture.cases) {
  test(`${row.name} history retains the authored ordinal wire`, () => {
    const db = new Database(":memory:");
    try {
      const agrees = db.query<{ matches: number }, [number, number, number]>("SELECT ?1 = 1 AND ?2 = ?1 AND ?3 = ?1 AS matches");
      const sender = readFileSync(new URL(row.encoder, root), "utf8");
      const store = readFileSync(new URL(row.registration, root), "utf8");
      expect(sender.includes("dsl::variants_binary::encode_op(self)")).toBe(row.wire === "ordinal");
      expect(agrees.get(
        Number(row.wire === "ordinal"),
        Number(store.includes(`original_ordinal_operation_receiving!(${row.name});`)),
        Number(store.includes("wire.with_original_ordinal_binary_receiving()")),
      )).toEqual({ matches: 1 });
    } finally { db.close(); }
  });
}
