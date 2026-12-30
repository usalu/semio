import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { assemblePagesAcceptanceBundleV1, readPagesAcceptanceBundleV1 } from "./bim-pages-acceptance-bundle.mjs";

const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const schema = "semio.bim.pages-acceptance-bundle/v1";

test("Pages evidence bundle pins all four distinct records and detects replacement", async () => {
  const parent = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
  await mkdir(parent,{recursive:true});
  const directory = await mkdtemp(join(parent,"evidence-"));
  const file = join(directory,"acceptance.json");
  try {
    const records = {};
    for (const kind of ["browser","visual","speed","upgrade"]) {
      const bytes = Buffer.from(JSON.stringify({kind}));
      const path = `${kind}.json`;
      await writeFile(join(directory,path),bytes);
      records[kind] = {path,sha256:hash(bytes)};
    }
    const write = async (value) => {
      const bytes = Buffer.from(JSON.stringify(value));
      await writeFile(file,bytes);
      return hash(bytes);
    };
    const index = {schema,records};
    const pin = await write(index);
    const bundle = await readPagesAcceptanceBundleV1(file,pin);
    assert.deepEqual(Object.keys(bundle.records),["browser","visual","speed","upgrade"]);
    assert.equal(JSON.parse(bundle.records.speed.bytes).kind,"speed");
    await assert.rejects(readPagesAcceptanceBundleV1(file,"0".repeat(64)),/bundle digest/u);
    const abort = AbortSignal.abort(new Error("cancelled"));
    await assert.rejects(readPagesAcceptanceBundleV1(file,pin,abort),/cancelled/u);
    const escaped = await write({schema,records:{...records,browser:{...records.browser,path:"../browser.json"}}});
    await assert.rejects(readPagesAcceptanceBundleV1(file,escaped),/evidence path/u);
    const duplicate = await write({schema,records:{...records,browser:records.visual}});
    await assert.rejects(readPagesAcceptanceBundleV1(file,duplicate),/distinct evidence records/u);
    const unknown = await write({schema,records:{...records,ok:true}});
    await assert.rejects(readPagesAcceptanceBundleV1(file,unknown),/evidence bundle schema/u);
    const valid = await write(index);
    await writeFile(join(directory,"speed.json"),JSON.stringify({kind:"incomplete"}));
    await assert.rejects(readPagesAcceptanceBundleV1(file,valid),/evidence digest/u);
    await writeFile(join(directory,"speed.json"),JSON.stringify({kind:"speed"}));
    if (process.platform !== "win32") {
      await mkdir(join(directory,"links"));
      await symlink(join(directory,"browser.json"),join(directory,"links","browser.json"));
      const link = await write({schema,records:{...records,browser:{...records.browser,path:"links/browser.json"}}});
      await assert.rejects(readPagesAcceptanceBundleV1(file,link),/physical file/u);
    }
  } finally { await rm(directory,{recursive:true,force:true}); }
});

test("assembles an exclusive index from exact evidence beneath the same root", async () => {
  const parent = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
  await mkdir(parent,{recursive:true});
  const directory = await mkdtemp(join(parent,"assemble-"));
  const file = join(directory,"acceptance.json");
  try {
    const paths = {};
    for (const kind of ["browser","visual","speed","upgrade"]) {
      paths[kind] = join(directory,kind+".json");
      await writeFile(paths[kind],JSON.stringify({kind}));
    }
    await assert.rejects(assemblePagesAcceptanceBundleV1(file,{...paths,visual:paths.browser}),/distinct evidence records/u);
    await assert.rejects(assemblePagesAcceptanceBundleV1(file,{...paths,visual:join(parent,"outside.json")}),/evidence path/u);
    const result = await assemblePagesAcceptanceBundleV1(file,paths);
    const verified = await readPagesAcceptanceBundleV1(file,result.indexSha256);
    assert.deepEqual(Object.keys(verified.records),Object.keys(paths));
    for (const [kind,path] of Object.entries(paths)) assert.equal(verified.records[kind].path,path);
    await assert.rejects(assemblePagesAcceptanceBundleV1(file,paths),/EEXIST/u);
  } finally { await rm(directory,{recursive:true,force:true}); }
});
