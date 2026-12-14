import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { join, sep } from "node:path";
import fixture from "./private-pdf-roots.json" with { type: "json" };
import { privatePdfRoot } from "./pdf-private-root.mjs";

test("private roots match the independent fixture oracle", () => {
  const db = new Database(":memory:");
  try {
    db.exec("create table expected (id text primary key, accepted integer not null)");
    const insert = db.query("insert into expected values (?, ?)");
    for (const row of fixture.cases) insert.run(row.id, Number(row.accepted));
    const generated = join(sep, "ticket", "generated");
    for (const row of fixture.cases) {
      const requested = sep + row.path.join(sep);
      let accepted = false;
      try { privatePdfRoot(generated, requested); accepted = true; } catch {}
      expect(Number(accepted)).toBe((db.query("select accepted from expected where id = ?").get(row.id) as { accepted: number }).accepted);
    }
    expect(() => privatePdfRoot(generated, "relative")).toThrow();
  } finally { db.close(); }
});
