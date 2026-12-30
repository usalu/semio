import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./🧫️folder-capture-correlation.schema.json";
import fixture from "./🧫️folder-capture-correlation.json";

test("correlation laws match SQLite ownership transitions", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const db = new Database(":memory:");
    db.run("CREATE TABLE captures (id TEXT PRIMARY KEY, generation INTEGER NOT NULL)");
    let next = 0, accepted = 0;
    const actual: string[] = [];
    for (const [action, id] of row.steps) {
      if (action === "prepare") {
        const result = db.query("INSERT OR IGNORE INTO captures VALUES (?, ?)").run(id, ++next);
        actual.push((result.changes ? "ack:" : "refuse:") + id);
      } else {
        const found = db.query("SELECT generation FROM captures WHERE id = ?").get(id) as { generation: number } | null;
        db.query("DELETE FROM captures WHERE id = ?").run(id);
        const allowed = found !== null && (action !== "submit" || found.generation > accepted);
        if (allowed && action === "submit") accepted = found!.generation;
        actual.push((allowed ? action + ":" : "refuse:") + id);
      }
    }
    expect(actual).toEqual(row.outcomes);
    db.close();
  }
});
