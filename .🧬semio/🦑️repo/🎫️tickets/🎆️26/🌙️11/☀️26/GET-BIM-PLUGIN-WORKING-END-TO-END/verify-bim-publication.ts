import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { verifyStaticCoreV1 } from "./bim-static-core.mjs";

const root = process.cwd();
const sourceRoot = resolve(process.env.BIM_SOURCE_ROOT ?? root);
const module = resolve(root, process.env.BIM_PUBLICATION_MODULE ?? ".cache/b/p/m/browser/prototype/modules/🏬️bim");
const api = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
const { liveSourceSha256V1, parseComponentSourcesV1, readComponentSourceVerdictV1 } = await import(pathToFileURL(api).href);
const receipt = await Bun.file(resolve(module, "🧾️receipt.json")).json();
const sources = parseComponentSourcesV1(await Bun.file(resolve(module, "🧾️sources.json")).text());
assert.equal(receipt.pluginId, "bim");
assert.equal(receipt.sourceTreeDigest, sources.sourceTreeDigest);

const home = process.env.BIM_SMOKE_URL;
if (home) {
  const moduleUrl = new URL("/🔌️plugin-modules/🏬️bim/", home);
  const url = new URL("🧾️receipt.json", moduleUrl);
  const served = await fetch(url, { signal: AbortSignal.timeout(10000) });
  assert.equal(served.status, 200);
  assert.deepEqual(await served.json(), receipt);
  if (process.env.BIM_VERIFY_CORES === "1") {
    const transpile = await Bun.file(resolve(module, "🧾️transpile.json")).json();
    assert.equal(transpile.rawComponentSha256, receipt.wasmSha256);
    const cores: { path: string; sha256: string; bytes: number }[] = transpile.transpile.files.filter((file: { path: string }) => file.path.endsWith(".wasm"));
    assert.ok(cores.length > 0, "The transpile receipt has no WASM files");
    for (const core of cores) {
      if (process.env.BIM_STATIC_CORES === "1") { await verifyStaticCoreV1(moduleUrl, core); continue; }
      const response = await fetch(new URL(core.path, moduleUrl), { signal: AbortSignal.timeout(60000) });
      assert.equal(response.status, 200);
      assert.ok(response.body);
      const hash = createHash("sha256");
      let bytes = 0;
      for await (const chunk of response.body) {
        hash.update(chunk);
        bytes += chunk.byteLength;
      }
      assert.equal(bytes, core.bytes, core.path);
      assert.equal(hash.digest("hex"), core.sha256, core.path);
    }
  }
}

const verdict = readComponentSourceVerdictV1(module, sourceRoot);
console.log(JSON.stringify({ receipt, sourceRoot, sourceRows: sources.rows.length, served: home, verdict }, null, 2));
if (process.env.BIM_REQUIRE_CURRENT === "1") assert.equal(verdict.kind, "current");
const rows = new Map<string, string>(sources.rows);
const provenancePath = process.env.BIM_NATIVE_PROVENANCE;
const compilerInputs = new Map<string, Set<string>>();
if (provenancePath) {
  const native = await Bun.file(provenancePath).json();
  assert.equal(native.schema, "semio.cargo.provenance-receipt/v1");
  assert.equal(native.cwd, sourceRoot);
  assert.equal(native.status, 0);
  for (const unit of native.units) {
    if (!unit.message.filenames?.some((file: string) => file.includes("/wasm32-wasip2/"))) continue;
    for (const index of unit.inputs) {
      const [path, kind, sha256] = native.inputs[index];
      if ((native.strings[kind] ?? kind) !== "file") continue;
      const absolute = resolve(native.strings[path] ?? path);
      const [, suffix] = absolute.split(/\/s\/bim-[^/]+\//u);
      const name = suffix ?? relative(sourceRoot, absolute);
      if (!compilerInputs.has(name)) compilerInputs.set(name, new Set());
      compilerInputs.get(name)!.add(sha256);
    }
  }
}
for (const path of process.argv.slice(2)) {
  const candidates = compilerInputs.get(path);
  const recorded = rows.get(path) ?? (candidates?.size === 1 ? candidates.values().next().value : undefined);
  assert.ok(recorded, `The publication has no unique source record for ${path}`);
  assert.equal(recorded, liveSourceSha256V1(sourceRoot, path), `The publication used different bytes for ${path}`);
}
