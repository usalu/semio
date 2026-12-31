import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
const [dir, rebuilt] = Bun.argv.slice(2);
assert.ok(dir, "Provide the staged Pages directory.");
const file=Bun.file(resolve(dir,"acoustic-sw.js"));
const worker=await file.text();
const newline=worker.indexOf("\n");
const release=JSON.parse(worker.slice("const release = ".length,newline-1));
assert.equal(new Set(release.assets.map(({ path }) => path)).size, release.assets.length, "Duplicate offline asset");
const bundle=await Promise.all(release.assets.map(async({path,integrity})=>{
  assert.match(path, /^\.\/[A-Za-z0-9][A-Za-z0-9.-]*$/, "Offline assets must be local files.");
  const data=await Bun.file(resolve(dir,path)).arrayBuffer();
  assert.equal("sha256-"+createHash("sha256").update(Buffer.from(data)).digest("base64"),integrity,path);
  return [path,data.byteLength];
}));
assert.equal(release.version,createHash("sha256").update(worker.slice(newline+1)).update(JSON.stringify(release.assets)).digest("hex"));
for (const name of ["app.js", "analysis-export.worker.js", "coverage.worker.js", "specular.worker.js", "spectrum.worker.js", "index.html"]) {
  assert.ok(bundle.some(([path]) => path === "./" + name), "Missing offline entry " + name);
}
assert.ok(await Bun.file(resolve(dir,".nojekyll")).exists());
if (rebuilt) {
  assert.equal(await Bun.file(resolve(rebuilt, "acoustic-sw.js")).text(), worker, "The current source builds a different release.");
  const files = [".nojekyll", ...bundle.map(([name]) => name)];
  await Promise.all(files.map(async (name) => {
    const [stage, current] = await Promise.all([dir, rebuilt].map((root) => Bun.file(resolve(root, name)).bytes()));
    assert.deepEqual(stage, current, name);
  }));
}
const jsBytes = bundle.filter(([name]) => name === "./app.js" || name.endsWith(".worker.js")).reduce((total, [, bytes]) => total + bytes, 0);
console.log(JSON.stringify({version:release.version,assets:bundle.length,jsBytes,reproducible:Boolean(rebuilt)}));