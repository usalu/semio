import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

test("live engine surface revisions choose publication or retirement", async () => {
 const rows = (await Bun.file(new URL("./🔣️freshness.csv", import.meta.url)).text()).trim().split("\n");
 expect(rows.shift()).toBe("document,scene,metrics,outcome");
 const db = new Database(":memory:");
 try {
  db.exec("create table cases(document integer, scene integer, metrics integer, outcome text)");
  for (const row of rows) { const [document, scene, metrics, outcome] = row.split(","); db.query("insert into cases values(?,?,?,?)").run(Number(document),Number(scene),Number(metrics),outcome); }
  const invalid = db.query("select count(*) as count from cases where outcome != case when document=5 and scene=11 and metrics=13 then ? else ? end").get("publish","supersede") as {count:number};
  expect(invalid.count).toBe(0);
  expect(rows.length).toBe(5);
 } finally { db.close(); }
});
