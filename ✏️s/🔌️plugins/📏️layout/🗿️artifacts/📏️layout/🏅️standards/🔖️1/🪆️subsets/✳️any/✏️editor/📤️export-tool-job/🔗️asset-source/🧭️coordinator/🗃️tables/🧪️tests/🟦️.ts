import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json" with { type: "json" };

test("independent SQLite oracle initializes the neutral empty table fixture", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table slots (id integer primary key, link_index integer, entry_index integer)");
    for (let index = 0; index < fixture.slots; index++) db.run("insert into slots values (?, null, null)", [index]);
    const row = db.query("select count(*) total, count(link_index) links, count(entry_index) entries from slots").get() as { total: number; links: number; entries: number };
    expect(row).toEqual({ total: fixture.expectedLinkSlots, links: 0, entries: 0 });
    expect(row.total).toBe(fixture.expectedEntrySlots);
    expect(fixture.slots).toBeLessThanOrEqual(fixture.maximumSlots);
  } finally { db.close(); }
});
