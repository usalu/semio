import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { missingLockedBootstrapV1 } from "../🟨️.mjs";
import rows from "./locked-bootstrap.json" with { type: "json" };

test("locked bootstrap refusals match the independent SQLite decision",()=>{
 const root=mkdtempSync(join(tmpdir(),"locked-bootstrap-"));using db=new Database(":memory:");
 try { for(const row of rows){if("lockMissing" in row&&row.lockMissing)rmSync(join(root,"bun.lock"),{force:true});else writeFileSync(join(root,"bun.lock"),row.locked ? `    "@iarna/toml": [ "@iarna/toml@2.2.5"\n` : "");const result=db.query("select ?1 and ?2 and ?3 as accepted").get(Number(row.missing),Number(row.locked),Number(row.package==="@iarna/toml")) as {accepted:number};expect(missingLockedBootstrapV1(root,row.diagnostic),row.name).toBe(Boolean(result.accepted));} } finally { rmSync(root,{recursive:true,force:true}); }
});
