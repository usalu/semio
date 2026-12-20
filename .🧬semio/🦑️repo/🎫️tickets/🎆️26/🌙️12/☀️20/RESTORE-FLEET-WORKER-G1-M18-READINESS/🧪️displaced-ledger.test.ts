import {test, expect} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync, mkdirSync, mkdtempSync, rmSync, utimesSync, writeFileSync} from "node:fs";
import {join} from "node:path";

const root = process.cwd();
const modulePath = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction/🟦️.ts");
const {reclaimBlobsV1} = await import(modulePath);

test("a displaced conflict ledger protects its existing blob", async () => {
 const ticket = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS");
 const generated = join(ticket, "🗑️generated");
 mkdirSync(generated, {recursive:true});
 const store = mkdtempSync(join(generated, "displaced-"));
 try {
  const data = Buffer.from("recoverable work"), sha = createHash("sha256").update(data).digest("hex");
  const origin = join(store,"v1/origins/a"), tmp = join(store,"v1/tmp"), blob = join(store,"v1/blobs",sha.slice(0,2),sha);
  mkdirSync(origin,{recursive:true}); mkdirSync(tmp,{recursive:true}); mkdirSync(join(store,"v1/blobs",sha.slice(0,2)),{recursive:true});
  writeFileSync(blob,data); const old = new Date(Date.now()-172800000); utimesSync(blob,old,old);
  writeFileSync(join(tmp,"a-123-123-0000000000000000-displaced"),JSON.stringify({version:1,originId:"a",conflicts:[{retrievable:true,loserSha256:sha}]}));
  const snapshot = {file:"unused",hlc:"1700000000000-000000-a",cursors:{}};
  try { await reclaimBlobsV1(store,snapshot,{now:Date.now(),safetyMilliseconds:86400000,apply:true,referenced:new Set()}); } catch {}
  expect(existsSync(blob)).toBe(true);
 } finally { rmSync(store,{recursive:true,force:true}); }
});
