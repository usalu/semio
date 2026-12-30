import assert from "node:assert/strict";
import { mkdir, mkdtemp, readdir, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { exportHeldModelV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📤️export/🟦️.ts";
import fixture from "./fixtures/component-model-export.json" with {type:"json"};
const generated = new URL("../🗑️generated/", import.meta.url);

test("copies all exact files only while the reader is held and cleans up refused exports", async () => {
  await mkdir(generated,{recursive:true});
  const base = await mkdtemp(fileURLToPath(new URL("ex-",generated)));
  try {
    const out = join(base,"out"), root = join(base,fixture.generation);
    await mkdir(out); await mkdir(root);
    for (const [file, text] of Object.entries(fixture.files)) await writeFile(join(root,file),text);
    let held = false, checks = 0, reject = false;
    const read = async body => {
      held = true;
      try {
        return await body({root, files:Object.keys(fixture.files), control:{signal:new AbortController().signal},
          recheck:async () => {assert.equal(held,true); checks++; if (reject && checks===4) throw Error("changed model");}});
      } finally { held = false; }
    };
    const result = await exportHeldModelV1(out,read);
    assert.equal(checks,2);
    assert.match(result.directory.split(/[\\/]/).at(-1),/^model-/u);
    assert.deepEqual(JSON.parse(await readFile(join(result.directory,"head.json"),"utf8")),fixture.head);
    for (const [file,text] of Object.entries(fixture.files)) assert.equal(await readFile(join(result.directory,fixture.generation,file),"utf8"),text);
    reject = true;
    await assert.rejects(exportHeldModelV1(out,read),/changed model/u);
    assert.equal((await readdir(out)).length,1);
    if (process.platform !== "win32") {
      const alias = join(base,"alias");
      await symlink(out,alias,"dir");
      await assert.rejects(exportHeldModelV1(alias,read),/physical/u);
    }
  } finally { await rm(base,{recursive:true,force:true}); }
});
