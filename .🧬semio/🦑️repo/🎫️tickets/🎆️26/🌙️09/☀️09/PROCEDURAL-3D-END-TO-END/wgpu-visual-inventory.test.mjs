import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { PNG } from "pngjs";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import cases from "./wgpu-visual-inventory-fixture.json" with { type: "json" };
import { pngCensus, journeyScreenshots, inspectCapture } from "./wgpu-visual-inventory.mjs";

test("PNG blank census agrees with SQLite and rejects corrupt data", () => {
  const db = new Database(":memory:");
  const sql = db.query("select (?1 = 0 and ?2 = 0) or (?3 = 0 and ?4 = 0 and ?5 = 0) as blank");
  for (const row of cases) {
    const p = row.pixels;
    const independent = Boolean(sql.get(p[3], p[7], p[0]-p[4], p[1]-p[5], p[2]-p[6]).blank);
    expect(independent).toBe(row.blank);
    const png = new PNG({width:2,height:1}); png.data.set(p);
    expect(pngCensus(PNG.sync.write(png)).blank).toBe(independent);
  }
  expect(() => pngCensus(Buffer.from("bad"))).toThrow();
  db.close();
});
test("journey screenshot mapping requires exactly one row per role and fixture", () => {
  const rows = [{label:"boot"},{label:"edit:a",verdict:"pass",screenshot:{path:"02-edit-a.png",bytes:1,sha256:"a".repeat(64)}},{label:"view:a",verdict:"pass",screenshot:{path:"03-view-a.png",bytes:1,sha256:"b".repeat(64)}}];
  expect(journeyScreenshots(rows,["a"])).toEqual([{label:"edit:a",file:"02-edit-a.png",receipt:rows[1].screenshot},{label:"view:a",file:"03-view-a.png",receipt:rows[2].screenshot}]);
  expect(() => journeyScreenshots(rows.slice(0,2),["a"])).toThrow();
  expect(() => journeyScreenshots([...rows,rows[1]],["a"])).toThrow();
});

test("capture requires the actual recorded PNG bytes and bounded timestamp", () => {
  const base = join(import.meta.dir, "🗑️generated"); mkdirSync(base, {recursive:true});
  const dir = mkdtempSync(join(base, "visual-test-"));
  try {
    const png = new PNG({width:2,height:1}); png.data.set([0,0,0,255,255,0,0,255]);
    const bytes = PNG.sync.write(png), path = join(dir, "a.png"), now = Date.now();
    writeFileSync(path, bytes);
    const receipt = {path:"a.png",bytes:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")};
    expect(inspectCapture(dir, "edit:a", "a.png", receipt, now-1000, now+1000).status).toBe("review");
    expect(inspectCapture(dir, "edit:a", "a.png", {...receipt,sha256:"0".repeat(64)}, now-1000, now+1000).status).toBe("invalid");
    expect(inspectCapture(dir, "edit:a", "a.png", receipt, now+60000, now+70000).status).toBe("invalid");
    expect(inspectCapture(dir, "edit:a", "missing.png", receipt, now-1000, now+1000).status).toBe("invalid");
  } finally { rmSync(dir,{recursive:true,force:true}); }
});
