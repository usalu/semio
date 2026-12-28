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
const worker = await bundle("edition-worker.ts", "edition-worker.js");
const script = await bundle("app.ts", "app.js", { IFC_WORKER_VERSION: JSON.stringify(version(worker)) });
const loader = await bundle("loader.ts", "loader.js", { IFC_APP_VERSION: JSON.stringify(version(script)) });
const html = Buffer.from(sourceHtml.replace("./loader.js", "./loader.js?v=" + version(loader)));
const assets = new Map([
  ["app.js", script],
  ["edition-worker.js", worker],
  ["loader.js", loader],
  ["wall.ifc", example],
  ["404.html", notFound],
  ["CNAME", Buffer.from("ifc.semio-tech.com\n")],
  [".nojekyll", Buffer.alloc(0)],
  ["index.html", html],
]);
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
