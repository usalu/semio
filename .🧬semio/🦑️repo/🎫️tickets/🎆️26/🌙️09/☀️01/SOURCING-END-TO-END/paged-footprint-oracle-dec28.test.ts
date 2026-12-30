import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./paged-footprint-cases.json" with { type: "json" };

test("paged preflight cases give independent sums and never commit a refused or cancelled edit", () => {
  for (const item of cases.cases) {
    const db = new Database(":memory:");
    try {
      db.run("CREATE TABLE census(seq INTEGER, bytes INTEGER, rows INTEGER)");
      let outcome = "commit";
      for (const [seq, op] of item.ops.entries()) {
        if (item.cancelAt === seq) { outcome = "cancelled"; break; }
        if (op.bytes !== null && op.bytes > cases.operationMax) { outcome = "operation-too-large"; break; }
        db.run("INSERT INTO census VALUES (?,?,?)", [seq, op.bytes, op.rows]);
        const running: any = db.query("SELECT coalesce(sum(CASE WHEN bytes IS NULL THEN 0 ELSE bytes+? END),0) AS edit FROM census").get(cases.header);
        if (running.edit > cases.editMax) { outcome = "edit-too-large"; break; }
      }
      const totals: any = db.query("SELECT coalesce(sum(rows),0) AS rows, coalesce(sum(CASE WHEN bytes IS NULL THEN 0 ELSE bytes+? END),0) AS edit, coalesce(sum(CASE WHEN bytes IS NULL THEN 0 ELSE 2*(bytes+?) END),0) AS growth FROM census").get(cases.header, cases.header);
      if (outcome === "commit" && totals.edit > cases.editMax) outcome = "edit-too-large";
      if (outcome === "commit" && totals.rows > cases.rowMax) outcome = "rows-too-large";
      if (outcome === "commit" && totals.growth + (item.occupied ?? 0) > cases.archiveCapacity) outcome = "archive-full";
      if (item.growth !== undefined) expect(totals.growth).toBe(item.growth);
      expect(outcome).toBe(item.result);
      db.run("CREATE TABLE published(value INTEGER)");
      if (outcome === "commit") db.run("INSERT INTO published VALUES (1)");
      expect(db.query("SELECT count(*) AS n FROM published").get()).toEqual({ n: item.result === "commit" ? 1 : 0 });
    } finally { db.close(); }
  }
});
