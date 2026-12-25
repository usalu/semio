/** 🧮️ Independent twin of `🦀️.rs`: SQLite counts the identities of each corpus case. It checks the corpus arithmetic, not the store. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import corpus from "../🧫️fixtures/🧫️history-id-limit/🔣️.json" with { type: "json" };

test("an edit of one operation is one identity, an edit of n operations is n + 1 on reopen", () => {
  for (const row of corpus.cases) {
    const db = new Database(":memory:");
    db.run("CREATE TABLE live(id TEXT PRIMARY KEY); CREATE TABLE reopened(id TEXT PRIMARY KEY)");
    const live = db.query("INSERT OR IGNORE INTO live VALUES(?1)");
    const reopened = db.query("INSERT OR IGNORE INTO reopened VALUES(?1)");
    let edit = 0;
    db.transaction(() => {
      for (const [operations, times] of row.gestures) {
        for (let time = 0; time < times; time++, edit++) {
          reopened.run(`e${edit}`);
          for (let index = 0; index < operations; index++) {
            const id = operations === 1 ? `e${edit}` : `e${edit}#${index}`;
            live.run(id);
            reopened.run(id);
          }
        }
      }
    })();
    const count = (table: string) => (db.query(`SELECT COUNT(*) AS n FROM ${table}`).get() as { n: number }).n;
    expect({ name: row.name, live: count("live"), reopened: count("reopened") }).toEqual({ name: row.name, live: row.live, reopened: row.reopened });
    db.close();
  }
});
