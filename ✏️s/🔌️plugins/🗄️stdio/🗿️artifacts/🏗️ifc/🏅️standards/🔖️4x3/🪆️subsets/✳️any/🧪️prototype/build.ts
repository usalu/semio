/** 🧰️ Builds the standalone IFC proof of concept as a static Pages directory. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, open, readFile, rmdir, unlink } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { missingPrototypeIds } from "./markup.ts";

const destination = process.argv[2];
assert.ok(destination, "Pass a fresh output directory for the IFC prototype");
const output = resolve(destination);
const root = import.meta.dirname;
async function bundle(entry: string, name: string, define?: Record<string, string>): Promise<Uint8Array> {
  const build = await Bun.build({ entrypoints: [join(root, entry)], target: "browser", naming: name, minify: true, define });
  assert.ok(build.success, build.logs.join("\n"));
  assert.equal(build.outputs.length, 1);
  return new Uint8Array(await build.outputs[0]!.arrayBuffer());
}

function version(bytes: Uint8Array): string {
  return createHash("sha256").update(bytes).digest("hex").slice(0, 16);
}

const [sourceHtml, sourceApp, notFound, example] = await Promise.all([
  readFile(join(root, "index.html"), "utf8"),
  readFile(join(root, "app.ts"), "utf8"),
  readFile(join(root, "404.html")),
  readFile(join(root, "../📚️examples/🎬️demo/🏗️.ifc")),
]);
const missing = missingPrototypeIds(sourceApp, sourceHtml);
assert.equal(missing.length, 0, "IFC editor markup lacks " + missing.join(", "));
const compiled=await Bun.build({entrypoints:[join(root,"app.ts"),join(root,"edition-worker.ts")],target:"browser",minify:true,splitting:true,naming:{entry:"[name].[ext]",chunk:"ifc-chunk-[hash].[ext]",asset:"[name].[ext]"}});
assert.ok(compiled.success,compiled.logs.join("\n"));
const entries=new Map<string,Uint8Array>();
for(const file of compiled.outputs){
  const name=file.path.replaceAll(String.fromCharCode(92),"/").split("/").pop()!;
  assert.ok(name==="app.js"||name==="edition-worker.js"||/^ifc-chunk-[a-z0-9]+[.]js$/u.test(name));
  assert.ok(!entries.has(name));
  entries.set(name,new Uint8Array(await file.arrayBuffer()));
}
const worker=entries.get("edition-worker.js"),script=entries.get("app.js");
assert.ok(worker&&script);
const chunks=[...entries].filter(([name])=>name.startsWith("ifc-chunk-"));
const fingerprint=createHash("sha256");
for(const [name,bytes] of [["edition-worker.js",worker] as [string,Uint8Array],...chunks].sort(([a],[b])=>a<b?-1:a>b?1:0)){
  fingerprint.update(name);fingerprint.update(new Uint8Array([0]));fingerprint.update(bytes);
}
const workerVersion=fingerprint.digest("hex").slice(0,16);
const loader = await bundle("loader.ts", "loader.js", { IFC_APP_VERSION: JSON.stringify(version(script)) });
assert.equal(sourceHtml.split('<html lang="mul">').length,2);
const html = Buffer.from(sourceHtml.replace('<html lang="mul">','<html lang="mul" data-ifc-worker-version="'+workerVersion+'" data-ifc-sample-version="'+version(example)+'">').replace("./loader.js", "./loader.js?v=" + version(loader)));
const assets = new Map([
  ["app.js", script],
  ["edition-worker.js", worker],
  ...chunks,
  ["loader.js", loader],
  ["wall.ifc", example],
  ["404.html", notFound],
  ["CNAME", Buffer.from("ifc.semio-tech.com\n")],
  [".nojekyll", Buffer.alloc(0)],
  ["index.html", html],
]);
const shellVersions=new Map([
  ["loader.js",version(loader)],
  ["app.js",version(script)],
  ["edition-worker.js",workerVersion],
  ["wall.ifc",version(example)],
]);
const shell=[...assets].filter(([path])=>path==="index.html"||path==="wall.ifc"||path.endsWith(".js"))
  .map(([path,data])=>({path,sha256:createHash("sha256").update(data).digest("hex"),bytes:data.length,version:shellVersions.get(path)}))
  .sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
const offlineVersion=createHash("sha256").update(JSON.stringify(shell)).digest("hex");
const offline=await bundle("offline-shell-worker.ts","offline.js");
const offlineHeader=["const IFC_OFFLINE_ASSETS="+JSON.stringify(shell)+";","const IFC_OFFLINE_VERSION="+JSON.stringify(offlineVersion)+";",""].join(String.fromCharCode(10));
assets.set("offline.js",Buffer.concat([Buffer.from(offlineHeader),offline]));
for(const name of assets.keys())assert.ok(join(output,name).length<=256,"IFC asset path exceeds the supported length");
await mkdir(dirname(output), { recursive: true });
await mkdir(output);
const written: string[] = [];
try {
  for (const [name, data] of assets) {
    const target = join(output, name);
    const file = await open(target, "wx");
    written.push(target);
    try { await file.writeFile(data); } finally { await file.close(); }
  }
} catch (error) {
  const cleanup = await Promise.allSettled(written.map(path => unlink(path)));
  const failures = cleanup.flatMap(result => result.status === "rejected" && result.reason.code !== "ENOENT" ? [result.reason] : []);
  try { await rmdir(output); } catch (failure) { failures.push(failure); }
  if (failures.length) throw new AggregateError([error, ...failures], "IFC prototype build and cleanup failed");
  throw error;
}
console.log(JSON.stringify({ output, files: assets.size }));
