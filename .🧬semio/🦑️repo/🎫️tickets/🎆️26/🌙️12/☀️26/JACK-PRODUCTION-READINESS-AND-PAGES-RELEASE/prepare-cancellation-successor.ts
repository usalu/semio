import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat, mkdir, readFile, writeFile} from "node:fs/promises";
import {dirname, join} from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "nr");
const prior = join(generated, "c10");
const peer = join(generated, "np");
const context = "🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs";
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
async function pinned(path: string, expected: string) {
  assert((await lstat(path)).isFile(), path);
  const bytes = await readFile(path);
  assert.equal(hash(bytes), expected, path);
  return bytes;
}

const oldStage = JSON.parse((await pinned(join(prior,"stage.json"),"96ffa7535ba959be942111b9340de50f9da99492c74b192da5eb5551a549bda5")).toString());
const oldReceipt = JSON.parse((await pinned(join(generated,"cancellation-c10-receipt.json"),"547622539adfa35843072f4195de752fd49fddbcf2daf34b0fa43a567377ab59")).toString());
const reconciled = JSON.parse((await pinned(join(peer,"stage.json"),"16366a3864e95a03e1610e51480b4627cc0eeb398e1d1177e8a4077c01349937")).toString());
assert.equal(oldStage.id, "c10");
assert.equal(oldReceipt.stage, "c10");
assert.equal(reconciled.id, "np");
assert.deepEqual(oldStage.bases, oldReceipt.live);
assert.deepEqual(oldStage.deletes, []);
const contextBase = "e0771832617294f658c6162297eeea580003f2614e6b4dd3d19004ba2369154f";
const contextAfter = "b6b04b67c312135d226aaaf91600ceb5f661fab35a8e237e897f366847a272aa";
assert.equal(reconciled.bases[context], contextBase);
assert.equal(oldReceipt.files["tree/"+context], "a56f85328871a14f33fb8c54209195b5f24da35ba05106a9f6a3176ee50d86b2");

const live = {...oldReceipt.live,[context]:contextBase} as Record<string,string>;
const files = {...oldReceipt.files,["tree/"+context]:contextAfter} as Record<string,string>;
const material = new Map<string,Buffer>();
for (const [path, expected] of Object.entries(live)) {
  const owner = path === context ? peer : prior;
  const bytes = await pinned(join(owner,"base",expected), expected);
  await pinned(path, expected);
  material.set("base/"+expected, bytes);
}
for (const [path, expected] of Object.entries(files)) {
  assert(path.startsWith("tree/"));
  const owner = path === "tree/"+context ? peer : prior;
  material.set(path, await pinned(join(owner,path), expected));
  const livePath = path.slice("tree/".length);
  if (!Object.hasOwn(live,livePath)) await assert.rejects(lstat(livePath), {code:"ENOENT"});
}
assert.equal(Object.keys(files).length, 7);
const manifest = JSON.stringify({...oldStage,id:"nr",bases:live}, null, 2)+"\n";
material.set("stage.json", Buffer.from(manifest));
const receipt = JSON.stringify({stage:"nr",live,files,liveLock:oldReceipt.liveLock}, null, 2)+"\n";
const receiptPath = join(generated,"cancellation-nr-receipt.json");
assert([...material.keys()].every(path => join(stage,path).length <= 256));
assert(receiptPath.length <= 256);
const [mode, ...rest] = process.argv.slice(2);
assert(rest.length === 0 && (mode === "--write" || mode === "--check"));
if (mode === "--write") {
  await mkdir(stage);
  for (const [path, bytes] of material) {
    const target = join(stage,path);
    await mkdir(dirname(target), {recursive:true});
    await writeFile(target, bytes, {flag:"wx"});
  }
  await writeFile(receiptPath, receipt, {flag:"wx"});
}
for (const [path, bytes] of material) await pinned(join(stage,path), hash(bytes));
await pinned(receiptPath, hash(Buffer.from(receipt)));
console.log(JSON.stringify({stage:"nr",manifest:hash(Buffer.from(manifest)),receipt:hash(Buffer.from(receipt)),context:contextAfter,files:Object.keys(files).length}));
