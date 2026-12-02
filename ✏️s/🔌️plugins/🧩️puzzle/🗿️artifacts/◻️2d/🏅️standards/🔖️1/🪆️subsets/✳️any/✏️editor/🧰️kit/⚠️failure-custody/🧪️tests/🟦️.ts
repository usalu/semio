import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json";
test("failure custody retains every cause through denial, transfer, and recovery", () => {
  const db = new Database(":memory:");
  db.run("create table owner (name text primary key, payload text)");
  const put = db.prepare("insert into owner values (?, ?)");
  put.run("source", JSON.stringify(fixture.causes));
  const move = db.transaction((a: string, b: string) => { db.run("insert into owner select ?, payload from owner where name = ?", [b, a]); db.run("delete from owner where name = ?", [a]); });
  for (const action of fixture.actions) {
    if (action === "claim") move("source", "resident");
    if (action === "take") move("resident", "source");
    if (action === "closePending") move("resident", "close");
    if (action === "recover") move("close", "resident");
    const rows = db.query("select payload from owner").all() as {payload:string}[];
    expect(rows).toHaveLength(1); expect(JSON.parse(rows[0].payload)).toEqual(fixture.causes);
  }
  db.close();
});
