import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

test("presented packet retirement returns every backing page", async () => {
 const lines = (await Bun.file(new URL("./🔣️presentation.csv", import.meta.url)).text()).trim().split("\n");
 expect(lines.shift()).toBe("pages,packets,released_pages");
 const db = new Database(":memory:");
 try {
  db.exec("create table cases(pages integer not null, packets integer not null, released_pages integer not null)");
  for (const line of lines) {
   const fields = line.split(",").map(Number);
   expect(fields).toHaveLength(3);
   db.query("insert into cases values(?,?,?)").run(...fields);
  }
  const invalid = db.query("select count(*) as count from cases where pages < 0 or pages > 1 or packets < 0 or packets > pages or released_pages != pages").get() as { count: number };
  expect(invalid.count).toBe(0);
  expect((db.query("select count(distinct packets) as count from cases").get() as { count: number }).count).toBe(2);
 } finally { db.close(); }
});
