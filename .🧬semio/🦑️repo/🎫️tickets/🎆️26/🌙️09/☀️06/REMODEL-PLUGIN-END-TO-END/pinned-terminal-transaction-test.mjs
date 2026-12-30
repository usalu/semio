import assert from "node:assert/strict";
import { installVerifiedFiles } from "./pinned-terminal-transaction.mjs";
const initial = ["old0", "old1", "old2"];
for (const failure of ["rename", "verify", "none"]) {
  const files = [...initial], backups = [...initial];
  const apply = installVerifiedFiles({
    count:3,
    install:async i => { if (failure === "rename" && i === 1) throw Error("rename"); files[i] = "new" + i; },
    verify:async () => { if (failure === "verify") throw Error("hash mismatch"); },
    restore:async i => { files[i] = backups[i]; },
  });
  if (failure === "none") { await apply; assert.deepEqual(files, ["new0","new1","new2"]); }
  else { await assert.rejects(apply, new RegExp(failure === "verify" ? "hash mismatch" : "rename")); assert.deepEqual(files, initial); }
}
const restored = [];
await assert.rejects(installVerifiedFiles({count:3,install:async()=>{},verify:async()=>{throw Error("verify")},restore:async i=>{restored.push(i);if(i===1)throw Error("restore")}}), error => error.rollbackIncomplete === true && error.errors.length === 2);
assert.deepEqual(restored,[2,1,0]);

const { mkdtemp, mkdir, writeFile, readFile, rename, rm } = await import("node:fs/promises");
const { join, dirname } = await import("node:path");
const { fileURLToPath } = await import("node:url");
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, {recursive:true});
const scratch = await mkdtemp(join(generated, "terminal-rollback-test-"));
try {
  for (let i=0;i<3;i++) {
    await writeFile(join(scratch,"target-"+i), initial[i]);
    await writeFile(join(scratch,"old-"+i), initial[i]);
    await writeFile(join(scratch,"new-"+i), "new"+i);
  }
  await assert.rejects(installVerifiedFiles({count:3,install:i=>rename(join(scratch,"new-"+i),join(scratch,"target-"+i)),verify:async()=>{throw Error("post-rename hash mismatch")},restore:i=>rename(join(scratch,"old-"+i),join(scratch,"target-"+i))}),/post-rename hash mismatch/);
  assert.deepEqual(await Promise.all(initial.map((_,i)=>readFile(join(scratch,"target-"+i),"utf8"))),initial);
} finally { await rm(scratch,{recursive:true,force:true}); }
