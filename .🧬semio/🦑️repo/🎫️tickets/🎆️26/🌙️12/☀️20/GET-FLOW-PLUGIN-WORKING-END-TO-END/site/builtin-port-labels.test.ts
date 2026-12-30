import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import fixture from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗂️catalogue/🧪️tests/🔣️ports.json" with { type: "json" };
import words from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗂️catalogue/🌐️translations/🔣️.json" with { type: "json" };
const root = new URL("../../../../../../../../", import.meta.url);
const source = (path: string) => readFileSync(new URL(path, root), "utf8");
test("built-in scene ports use shared bilingual catalogue words", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE ports(kind TEXT, port TEXT, en TEXT, de TEXT, PRIMARY KEY(kind,port))");
    const insert = db.query("INSERT INTO ports VALUES (?1,?2,?3,?4)");
    for (const row of fixture) insert.run(row.kind,row.port,row.en,row.de);
    for (const row of db.query("SELECT kind, port, en, de FROM ports ORDER BY kind").all() as typeof fixture) {
      const entry = (words as Record<string, {channels?: Record<string, {en:string;de:string}>}>)[row.kind];
      expect(entry?.channels?.[row.port]).toEqual({ en: row.en, de: row.de });
    }
    const catalogue = source("🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗂️catalogue/🦀️.rs");
    expect(catalogue).toContain("pub fn flow_label_builtin_ports(");
    for (const mode of ["✏️editor/🎭️modes/✏️edit", "👁️viewer/🎭️modes/👁️view"]) {
      const file = `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/${mode}/🪟️windows/🌊️main/🦀️.rs`;
      expect(source(file)).toContain("flow::catalogue::flow_label_builtin_ports(");
    }
  } finally { db.close(); }
});
