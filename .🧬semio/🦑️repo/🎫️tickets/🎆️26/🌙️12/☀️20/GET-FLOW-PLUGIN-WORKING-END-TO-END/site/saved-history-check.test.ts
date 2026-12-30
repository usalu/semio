import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { historyNodeMatchesV1 } from "./saved-history-check";

test("saved history node expectations match independent SQLite rows", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE node(id TEXT PRIMARY KEY)");
    const query = db.query("SELECT id FROM node ORDER BY id");
    for (const [present, mutate] of [[true, "INSERT INTO node VALUES ('node-1')"], [false, "DELETE FROM node"], [true, "INSERT INTO node VALUES ('node-1')"], [false, "DELETE FROM node"]] as const) {
      db.run(mutate);
      const widgets = query.all();
      expect(historyNodeMatchesV1({ widgets }, "node-1", present)).toBe(true);
      expect(historyNodeMatchesV1({ widgets }, "node-1", !present)).toBe(false);
    }
    expect(historyNodeMatchesV1({ widgets: [{ id: "node-1" }, { id: "node-1" }] }, "node-1", true)).toBe(false);
    expect(historyNodeMatchesV1({ widgets: [{}] }, "node-1", true)).toBe(false);
  } finally { db.close(); }
});
