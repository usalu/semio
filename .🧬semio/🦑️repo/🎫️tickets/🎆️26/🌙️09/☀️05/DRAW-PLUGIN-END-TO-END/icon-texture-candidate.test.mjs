import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import * as bunTests from "bun:test";
import { build } from "esbuild";

const texture = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🧵️textures";
const drawing = dirname(texture);
const root = process.cwd();
const expectedLocal = [
  [drawing+"/🟦️.ts","481c9ed12342e5cfd74d27fe745b8d9ae06a4a01395377afa6bd1e8c53821d37"],
  [drawing+"/🧊️model/🟦️.ts","beb6f6001077bc2c483134fc104a50f075f9e6cc2323f6251663ecbbe35b15ca"],
  [texture+"/🟦️.ts","8357d948d6d74a481cf6ec5e61d006b0575bd0d887146ee165c24dd872ffb44c"],
];
const expectedPeer = new Map([
  ["surface-coverage.ts","beb1b5f3411dd0e263cf5eb53ebcc9fdc08a5604d158ad7228f0fb0a84655390"],
  ["alpha-range.ts","9dc156657cdca619e2179b389c187031c359904832b22be3833df3c6aed2396a"],
  ["surface-coverage.test.ts","9a2a600bac0f64bc49769e6f933793294bd2d28f231f90fbe7c693c02847b911"],
]);
const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");
for (const [file, hash] of expectedLocal) assert.equal(sha256(await readFile(file)), hash, file+" changed since the replica check");
const names = [...expectedPeer.keys(),"surface-coverage.json","surface-coverage.schema.json"];
const paths = names.map(name => texture+"/"+name);
const read = Bun.spawn(["repo","fleet","mesh","call","g1-m15","read","--input="+JSON.stringify({paths}),"--json"],{stdout:"pipe",stderr:"pipe"});
const [out,err,exit] = await Promise.all([new Response(read.stdout).text(),new Response(read.stderr).text(),read.exited]);
assert.equal(exit,0,err);
const answer = JSON.parse(out);
assert.equal(answer.target,"g1-m15");
assert(answer.ok);
assert.deepEqual(answer.result.rest,[]);
assert.equal(answer.result.rows.length,paths.length);
const virtual = new Map();
for (const row of answer.result.rows) {
  assert(paths.includes(row.path),row.path);
  const bytes = Buffer.from(row.base64,"base64"), hash = sha256(bytes);
  const key = row.path.slice(texture.length+1);
  assert.equal(hash,row.sha256,row.path);
  if (expectedPeer.has(key)) assert.equal(hash,expectedPeer.get(key),row.path+" changed during verification");
  console.log(key,hash);
  virtual.set(resolve(root,row.path),bytes.toString("utf8"));
}
const candidate = {
  name:"read-only-texture-candidate",
  setup(builder) {
    builder.onResolve({filter:/(surface-coverage|alpha-range)/},args=>{
      const absolute=resolve(args.resolveDir||root,args.path);
      const file=virtual.has(absolute)?absolute:absolute+".ts";
      if (virtual.has(file)) return {path:file,namespace:"candidate"};
    });
    builder.onLoad({filter:/.*/,namespace:"candidate"},args=>({
      contents:virtual.get(args.path),resolveDir:dirname(args.path),loader:args.path.endsWith(".json")?"json":"ts",
    }));
  },
};
const {outputFiles} = await build({
  entryPoints:[resolve(root,texture,"surface-coverage.test.ts")],
  bundle:true, platform:"node", format:"cjs", write:false, plugins:[candidate],
  packages:"external",
});
const module={exports:{}};
const requireExternal=createRequire(import.meta.url);
new Function("require","module","exports",outputFiles[0].text)(name=>name==="bun:test"?bunTests:requireExternal(name),module,module.exports);
