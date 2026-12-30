import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
const dir=Bun.argv[2];
const file=Bun.file(resolve(dir,"acoustic-sw.js"));
const worker=await file.text();
const newline=worker.indexOf("\n");
const release=JSON.parse(worker.slice("const release = ".length,newline-1));
const bundle=await Promise.all(release.assets.map(async({path,integrity})=>{
  const data=await Bun.file(resolve(dir,path)).arrayBuffer();
  assert.equal("sha256-"+createHash("sha256").update(Buffer.from(data)).digest("base64"),integrity,path);
  return [path,data.byteLength];
}));
assert.equal(release.version,createHash("sha256").update(worker.slice(newline+1)).update(JSON.stringify(release.assets)).digest("hex"));
assert.ok(bundle.some(([path])=>path==="./spectrum.worker.js"));
assert.ok(await Bun.file(resolve(dir,".nojekyll")).exists());
console.log(JSON.stringify({version:release.version,assets:bundle.length,jsBytes:bundle.filter(([name])=>["./app.js","./coverage.worker.js","./specular.worker.js","./spectrum.worker.js"].includes(name)).reduce((total,[path,bytes])=>total+bytes,0)}));