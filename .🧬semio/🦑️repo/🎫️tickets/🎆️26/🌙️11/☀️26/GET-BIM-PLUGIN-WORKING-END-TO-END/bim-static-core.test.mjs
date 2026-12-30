import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { gzipSync } from "node:zlib";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { verifyStaticCoreV1, staticCoreNetworkPathsV1, selectStaticCoreV1 } from "./bim-static-core.mjs";

const digest = value => createHash("sha256").update(value).digest("hex");
test("static compressed and split cores retain the exact transpiled bytes", async () => {
  const raw = Buffer.from("neutral wasm fixture"), gzip = gzipSync(raw), chunks = [gzip.subarray(0, 7), gzip.subarray(7)];
  const core = { path: "test.core.wasm", bytes: raw.length, sha256: digest(raw) };
  const moduleUrl = new URL("http://localhost/🔌️plugin-modules/🏬️fixture/");
  const encoded = new URL(core.path + ".gz.bin", moduleUrl).pathname;
  const entries = chunks.map(chunk => ({ path: "/semio-parts/" + digest(chunk) + ".gzpart", bytes: chunk.length }));
  const manifest = { version: 1, files: [{ path: encoded, type: "application/octet-stream", encoding: "identity", bytes: gzip.length, sha256: digest(gzip), parts: entries }], entries: [] };
  using db = new Database(":memory:");
  assert.equal(db.query("select sum(value ->> 'bytes') total from json_each(?)").get(JSON.stringify(entries)).total, gzip.length);
  const responses = new Map([["/semio-site.json", JSON.stringify(manifest)], ...entries.map((part, i) => [part.path, chunks[i]])]);
  const fetcher = async url => new Response(responses.get(new URL(url).pathname) ?? "missing", { status: responses.has(new URL(url).pathname) ? 200 : 404 });
  assert.deepEqual(staticCoreNetworkPathsV1(await selectStaticCoreV1(moduleUrl, core.path, manifest, fetcher)), entries.map(part => part.path));
  await verifyStaticCoreV1(moduleUrl, core, fetcher);
  responses.set(entries[0].path, Buffer.alloc(chunks[0].length));
  await assert.rejects(verifyStaticCoreV1(moduleUrl, core, fetcher), /part digest/u);
  responses.set(entries[0].path, chunks[0]);
  manifest.files = [];
  responses.set("/semio-site.json", JSON.stringify(manifest));
  responses.set(encoded, gzip);
  assert.deepEqual(staticCoreNetworkPathsV1(await selectStaticCoreV1(moduleUrl, core.path, manifest, fetcher)), [decodeURIComponent(encoded)]);
  await verifyStaticCoreV1(moduleUrl, core, fetcher);
  await assert.rejects(verifyStaticCoreV1(moduleUrl, { ...core, sha256: "0".repeat(64) }, fetcher), /core digest/u);
  responses.delete(encoded);
  const rawPath = new URL(core.path, moduleUrl).pathname;
  responses.set(rawPath, raw);
  await verifyStaticCoreV1(moduleUrl, core, fetcher);
  responses.delete(rawPath);
  manifest.files = [{ path: rawPath, type: "application/wasm", bytes: raw.length, sha256: digest(raw), parts: entries }];
  responses.set("/semio-site.json", JSON.stringify(manifest));
  await verifyStaticCoreV1(moduleUrl, core, fetcher);
});


test("a sealed compact Pages host verifies exact served core representations without a split manifest", async () => {
  const { mkdir, mkdtemp, realpath, rm, symlink, writeFile } = await import("node:fs/promises");
  const { fileURLToPath } = await import("node:url");
  const { serveCompactCandidateV1 } = await import("./site/compact-host.mjs");
  const { writeCandidate } = await import("./site/compact-candidate.mjs");
  const { sitePromotionReceiptTextV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");

  const receiptRoot = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/";
  const { componentSourcesV1, encodeComponentSourcesV1 } = await import(receiptRoot + "🌳️sources/🟦️.ts");
  const { encodeComponentReceiptV1 } = await import(receiptRoot + "🧬️schema/🟦️.ts");
  const raw = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]);
  const gzip = gzipSync(raw), tree = "🔌️plugin-modules.1234567890abcdef/🏬️bim/";
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const dir = await realpath(await mkdtemp(join(generated, "compact-cores-")));
  const candidate = dir + "-s";
  const source = join(dir, "source"), publication = join(dir, "publication");
  const payload = "authored fixture";
  const inputs = componentSourcesV1([["anchor.rs", digest(payload)]]);
  const receipt = Buffer.from(encodeComponentReceiptV1({
    schema: "semio.plugin.component-receipt/v1", pluginId: "bim", packageId: "semio:bim",
    profile: "release", target: "wasm32-wasip2", wasmSha256: digest(raw), wasmBytes: raw.length,
    semanticDescriptorSha256: digest("descriptor"), toolchain: "rustc 1.88.0 (" + "a".repeat(40) + ")",
    sourceTreeDigest: inputs.sourceTreeDigest, provenanceSha256: digest("compiler"),
  }));
  const transpile = JSON.stringify({ rawComponentSha256: digest(raw), transpile: {
    files: ["raw.core.wasm", "encoded.core.wasm"].map(path => ({ path, bytes: raw.length, sha256: digest(raw) })),
  } });
  const rows = [
    ["index.html", Buffer.from("BIM fixture")],
    ["release.json", Buffer.from(JSON.stringify({ trees: ["/" + tree.split("/")[0] + "/"] }))],
    [tree + "🧾️receipt.json", receipt],
    [tree + "raw.core.wasm", raw],
    [tree + "encoded.core.wasm.gz.bin", gzip],
    [tree + "ambiguous.core.wasm", raw],
    [tree + "ambiguous.core.wasm.gz.bin", gzip],
  ].map(([path, source]) => ({ path, source })).sort((a, b) => a.path < b.path ? -1 : 1);
  const seal = Buffer.from(sitePromotionReceiptTextV1(rows.map(({ path, source }) => ({ path, bytes: source.length, sha256: digest(source) }))));
  let host;
  try {
    await writeCandidate(candidate, rows, { seal });
    host = await serveCompactCandidateV1(candidate, digest(seal));
    assert.equal((await fetch(new URL("/semio-site.json", host.origin))).status, 404);
    const moduleUrl = new URL("/" + tree, host.origin);
    const verify = (name, sha256 = digest(raw), compact = true) => verifyStaticCoreV1(moduleUrl, {
      path: name + ".core.wasm", bytes: raw.length, sha256,
    }, fetch, { compact });
    await verify("raw");
    await verify("encoded");
    await assert.rejects(verify("raw", digest(raw), false), /Static core manifest/u);
    await assert.rejects(verify("raw", "0".repeat(64)), /Static core digest/u);
    await assert.rejects(verify("absent"), /Exactly one static core representation/u);
    await assert.rejects(verify("ambiguous"), /Exactly one static core representation/u);

    const archive = join(source, ".cache", "w", "b436db0eff");
    await Promise.all([archive, join(source, "changed"), publication].map(path => mkdir(path, { recursive: true })));
    await symlink(join(source, "changed"), join(archive, "changed"), "junction");
    const provenancePath = join(dir, "compiler.json");
    await Promise.all([
      writeFile(join(source, "anchor.rs"), payload),
      writeFile(join(source, "changed", "input.rs"), payload),
      writeFile(join(archive, ".semio-mirror.json"), JSON.stringify({ schema: "semio.cargo.closed-workspace-mirror/v1", root: source })),
      writeFile(join(publication, "🧾️receipt.json"), receipt),
      writeFile(join(publication, "🧾️sources.json"), encodeComponentSourcesV1(inputs)),
      writeFile(join(publication, "🧾️transpile.json"), transpile),
      writeFile(provenancePath, JSON.stringify({
        schema: "semio.cargo.provenance-receipt/v1", cwd: source, status: 0, cancelled: false, strings: [],
        command: "cargo", manifest: join(source, "Cargo.toml"),
        args: ["build", "--locked", "--manifest-path", join(source, "Cargo.toml"), "--profile", "release"],
        units: [{ message: { filenames: ["/fixture/wasm32-wasip2/component.wasm"] }, inputs: [0] }],
        inputs: [[join(archive, "changed", "input.rs"), "file", digest(payload)]],
      })),
    ]);
    const result = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--",
      fileURLToPath(new URL("./verify-bim-publication.ts", import.meta.url)), "changed/input.rs"], {
      env: { ...process.env, BIM_SOURCE_ROOT: source, BIM_PUBLICATION_MODULE: publication,
        BIM_NATIVE_PROVENANCE: provenancePath, BIM_SMOKE_URL: host.origin, BIM_LOCAL_SITE: "1",
        BIM_COMPACT_SITE: "1", BIM_MODULE_ROUTE: "/" + tree, BIM_REQUIRE_CURRENT: "1",
        BIM_VERIFY_CORES: "1", BIM_STATIC_CORES: "1", BIM_RELEASE_COMPONENT_SHA256: digest(raw) },
      stdout: "pipe", stderr: "pipe",
    });
    const [exit, stdout, stderr] = await Promise.all([
      result.exited, new Response(result.stdout).text(), new Response(result.stderr).text(),
    ]);
    assert.equal(exit, 0, stderr + stdout);
    assert.match(stdout, /"kind": "current"/u);
  } finally {
    await host?.close();
    await Promise.all([dir, candidate].map(path => rm(path, { recursive: true, force: true })));
  }
});
