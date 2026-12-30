import { siteReleaseV1 } from "./bim-site-route.mjs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { verifyStaticCoreV1 } from "./bim-static-core.mjs";
import { provenanceInputsV1, verifyBimReleaseInvocationV1, verifyBimReleaseReceiptV1 } from "./bim-acceptance-runner.mjs";

const root = process.cwd();
const sourceRoot = resolve(process.env.BIM_SOURCE_ROOT ?? root);
const module = resolve(root, process.env.BIM_PUBLICATION_MODULE ?? ".cache/b/p/m/browser/prototype/modules/🏬️bim");
const api = resolve(sourceRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
const { liveSourceSha256V1, parseComponentSourcesV1, readComponentSourceVerdictV1 } = await import(pathToFileURL(api).href);
const receipt = await Bun.file(resolve(module, "🧾️receipt.json")).json();
const sources = parseComponentSourcesV1(await Bun.file(resolve(module, "🧾️sources.json")).text());
assert.equal(receipt.pluginId, "bim");
if (process.env.BIM_RELEASE_COMPONENT_SHA256 !== undefined) verifyBimReleaseReceiptV1(receipt, process.env.BIM_RELEASE_COMPONENT_SHA256);
assert.equal(receipt.sourceTreeDigest, sources.sourceTreeDigest);

const home = process.env.BIM_SMOKE_URL;
if (home) {
  const release = process.env.BIM_LOCAL_SITE === "1" ? await siteReleaseV1(home) : null;
  const compact = process.env.BIM_COMPACT_SITE === "1";
  if (compact) {
    assert.ok(release?.text, "Compact site requires its immutable release");
    assert.equal(release.route, process.env.BIM_MODULE_ROUTE, "Compact release route changed");
  }
  const moduleUrl = new URL(release?.route ?? "/🔌️plugin-modules/🏬️bim/", home);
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
      if (process.env.BIM_STATIC_CORES === "1") { await verifyStaticCoreV1(moduleUrl, core, fetch, { compact }); continue; }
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
const provenancePath = process.env.BIM_NATIVE_PROVENANCE, provenancePin = process.env.BIM_NATIVE_PROVENANCE_SHA256;
const paths = process.argv.slice(2);
const provenanceBytes = provenancePath ? await Bun.file(provenancePath).bytes() : undefined;
if (provenancePin !== undefined) assert.ok(provenanceBytes && createHash("sha256").update(provenanceBytes).digest("hex") === provenancePin,
  "Native compiler provenance changed during acceptance");
const native = provenanceBytes ? JSON.parse(new TextDecoder().decode(provenanceBytes)) : null;
const compilerRoot = process.env.BIM_COMPILER_SOURCE_ROOT ?? sourceRoot;
if (process.env.BIM_RELEASE_COMPONENT_SHA256 !== undefined) verifyBimReleaseInvocationV1(native);
const compilerInputs: Map<string, Set<string>> = native
  ? provenanceInputsV1(native, compilerRoot, paths.filter(path => !rows.has(path)))
  : new Map();
for (const path of paths) {
  const recorded = rows.get(path) ?? compilerInputs.get(path)?.values().next().value;
  assert.ok(recorded, `The publication has no unique source record for ${path}`);
  assert.equal(recorded, liveSourceSha256V1(sourceRoot, path), `The publication used different bytes for ${path}`);
}
