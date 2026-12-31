import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️mixed-selection.json";

test("mixed selection fixture agrees with SQLite JSON", () => {
  const db = new Database(":memory:");
  try {
    const row = db.query("select json_extract(?, '$.pins[0]') pin, json_extract(?, '$.paths[0]') path, json_extract(?, '$.kind') kind").get(JSON.stringify(fixture.selection), JSON.stringify(fixture.selection), JSON.stringify(fixture.hover));
    expect(row).toEqual({ pin: fixture.expected.pin[0], path: fixture.expected.path[0], kind: fixture.expected.hoverKind });
  } finally { db.close(); }
});
