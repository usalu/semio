import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { copyFile, cp, mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const [checkoutInput, expectedSite] = process.argv.slice(2);
assert(checkoutInput && expectedSite);
const checkout = resolve(checkoutInput);
const manifest = await Bun.file(join(checkout, "semio-site.json")).json();
assert.equal(manifest.site, expectedSite);
const siteMetadata = await Bun.file("✏️s/🧑‍💻dev/🌐️sites/🔣️.json").json();
const { route, source, assets, wasmFiles } = siteMetadata["trinity-jack"].preview;
const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "mm", "tree", source);
const bundle = join(generated, "gj", source);
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
await mkdir(dirname(bundle), {recursive:true});
await cp(source, bundle, {recursive:true, force:false, errorOnExist:true});

for (const row of await readdir(stage, {recursive:true, withFileTypes:true})) {
  if (!row.isFile()) continue;
  const file = join(row.parentPath, row.name);
  const target = join(bundle, relative(stage, file));
  assert(target.length <= 256, target);
  await copyFile(file, target);
}

const pins: Record<string,{file:string;sha256:string}> = {};
for (const name of [...assets, ...wasmFiles]) {
  const prior = manifest.files.find(({ path }) => path === route + "/" + name);
  assert(prior, name);
  const old = await readFile(join(checkout, prior.path));
  assert.equal(old.length, prior.bytes, name);
  assert.equal(hash(old), prior.sha256, name);
  const target = join(bundle, name);
  if (wasmFiles.includes(name)) await copyFile(join(checkout, prior.path), target, constants.COPYFILE_FICLONE);
  const bytes = await readFile(target);
  if (!["app.js", "index.html", "reference.html", "reference.js", "query-examples.js"].includes(name)) {
    assert.equal(hash(bytes), prior.sha256, name);
  }
  pins[name] = {file:relative(generated, target), sha256:hash(bytes)};
}
await writeFile(join(generated, "guide-pages-pins.json"), JSON.stringify(pins, null, 2) + "\n", {flag:"wx"});
console.log("Prepared staged guide validation against Pages site " + expectedSite + ".");
