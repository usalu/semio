import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { nativeImageRootV1 } from "@semio-tech/process/artifacts/native-build/storage/platform/contract";
import { mkdirSync, mkdtempSync, writeFileSync, symlinkSync, rmSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { requireReceivedNxPoolV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/📥️inputs/🔐️received-pool.ts";

test("received pool exact binding and real filesystem facts", () => {
 const rows = JSON.parse(readFileSync(new URL("./received-pool-cases.json", import.meta.url), "utf8")) as {kind:string,binding:string,accepted:boolean}[];
 const base = resolve(import.meta.dir, "🗑️generated"); mkdirSync(base, {recursive:true});
 const temp = mkdtempSync(join(base, "pool-"));
 const db = new Database(":memory:");
 try {
  mkdirSync(join(temp,"directory")); writeFileSync(join(temp,"file"), "not a pool");
  symlinkSync(join(temp,"directory"),join(temp,"symlink"),process.platform === "win32" ? "junction" : "dir"); symlinkSync(join(temp,"absent"),join(temp,"dangling"),process.platform === "win32" ? "junction" : "dir");
  const oracle = db.query("SELECT CASE WHEN ? = 'directory' AND ? = 'same' THEN 1 ELSE 0 END AS accepted");
  for (const row of rows) {
   const expectedRoot = nativeImageRootV1(join(temp,row.kind)), binding = row.binding === "same" ? expectedRoot : row.binding === "other" ? join(temp,"foreign") : undefined;
   expect(Boolean((oracle.get(row.kind,row.binding) as {accepted:number}).accepted)).toBe(row.accepted);
   let accepted = true; try { requireReceivedNxPoolV1(join(temp,row.kind),expectedRoot,binding); } catch { accepted = false; }
   expect(accepted).toBe(row.accepted);
  }
 } finally { db.close(); rmSync(temp,{recursive:true,force:true}); }
});
