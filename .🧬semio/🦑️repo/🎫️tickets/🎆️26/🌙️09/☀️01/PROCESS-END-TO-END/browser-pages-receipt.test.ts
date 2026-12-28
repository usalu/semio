import { encodeComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { stageKeyDigestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, writeFile, rm, unlink, readFile } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { verifyPagesComponent, verifyPackedPagesCore, verifyPagesPublication } from "./browser-pages-receipt.ts";
import fixture from "./browser-pages-receipt-fixture.json" with { type: "json" };

const parent = join(import.meta.dir, "🗑️generated");
await mkdir(parent, { recursive: true });
const folder = await mkdtemp(join(parent, "receipt-"));
const path = "test.core.wasm";
try {
  for (const data of Object.values(fixture)) {
    const wasm = Buffer.from(data.hex, "hex");
    assert.equal(createHash("sha256").update(wasm).digest("hex"), data.sha256);
    assert.ok(WebAssembly.validate(wasm));
    const gzip = gzipSync(wasm);
    const chunks = [gzip.subarray(0, 10), gzip.subarray(10)];
    const parts = chunks.map((part, index) => ({ file: String(index).repeat(32)+".bin", bytes: part.length }));
    await Promise.all(chunks.map((part, index) => writeFile(join(folder, parts[index]!.file), part)));
    const write = () => writeFile(join(folder, path+".pack.json"), JSON.stringify({ version: 1, encoding: "gzip", parts }));
    await write();
    await verifyPackedPagesCore(folder, { path, ...data });
    await assert.rejects(verifyPackedPagesCore(folder, { path, ...data, sha256: "f".repeat(64) }), /digest/);
    await assert.rejects(verifyPackedPagesCore(folder, { path, ...data, bytes: data.bytes - 1 }), /bytes/);
    parts[0]!.file = "../other.bin";
    await write();
    await assert.rejects(verifyPackedPagesCore(folder, { path, ...data }), /pack part/);
  }

  const cancelled = new AbortController();
  cancelled.abort();
  await assert.rejects(verifyPagesPublication("missing", "missing", { signal: cancelled.signal }), /abort/i);
  await assert.rejects(verifyPackedPagesCore(folder, { path, ...fixture.optimized }, undefined, { signal: cancelled.signal }), /abort/i);

  const owner = join(folder, "owner");
  await mkdir(owner);
  const raw = "a".repeat(64), stripped = "b".repeat(64);
  const receiptName = "🧾️receipt.json";
  const writeReceipt = async (profile: "prototype" | "release", applied: boolean) => {
    const receipt = encodeComponentReceiptV1({
      schema: "semio.plugin.component-receipt/v1", pluginId: "test", packageId: "semio:test", profile,
      target: "wasm32-wasip2", wasmSha256: raw, wasmBytes: 8, semanticDescriptorSha256: "b".repeat(64),
      toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)",
      sourceTreeDigest: "c".repeat(64), provenanceSha256: "d".repeat(64),
    });
    const row = (path: string, { bytes, sha256 }: typeof fixture.optimized) => ({ path, bytes, sha256 });
    const transpile = { stage: "transpile", schemaVersion: 3, inputs: { component: stripped }, tools: { base: "test" } };
    const optimize = { stage: "optimize", schemaVersion: 2, inputs: { core: fixture.unoptimized.sha256 }, tools: {} };
    const manifest = {
      version: 1, profile, optimization: applied ? "applied" : "omitted", rawComponentSha256: raw,
      strippedComponentSha256: stripped, componentReceiptSha256: createHash("sha256").update(receipt).digest("hex"),
      transpile: { key: transpile, digest: stageKeyDigestV1(transpile), files: [row(path, fixture.unoptimized)] },
      optimized: applied ? [{
        core: path, observation: { key: optimize, digest: stageKeyDigestV1(optimize), files: [row("core.wasm", fixture.optimized)] },
      }] : [],
    };
    await Promise.all([
      writeFile(join(owner, receiptName), receipt),
      writeFile(join(folder, receiptName), receipt),
      writeFile(join(owner, "🧾️transpile.json"), JSON.stringify(manifest)),
    ]);
  };
  const publish = async ({ hex }: typeof fixture.optimized) => {
    const file = "a".repeat(32)+".bin", compressed = gzipSync(Buffer.from(hex, "hex"));
    await writeFile(join(folder, file), compressed);
    await writeFile(join(folder, path+".pack.json"), JSON.stringify({
      version: 1, encoding: "gzip", parts: [{ file, bytes: compressed.length }],
    }));
  };
  await writeReceipt("release", true);
  await publish(fixture.optimized);
  assert.equal(await verifyPagesComponent(owner, folder, "test"), 1);
  await publish(fixture.unoptimized);
  await assert.rejects(verifyPagesComponent(owner, folder, "test"), /Core bytes/);
  await writeReceipt("release", false);
  assert.equal(await verifyPagesComponent(owner, folder, "test"), 1);
  await unlink(join(folder, path+".pack.json"));
  const direct = join(folder, path.replace(/\.wasm$/u, "-"+fixture.unoptimized.sha256.slice(0, 16)+".wasm.gz.bin"));
  await writeFile(direct, gzipSync(Buffer.from(fixture.unoptimized.hex, "hex")));
  assert.equal(await verifyPagesComponent(owner, folder, "test"), 1);
  await writeFile(direct, gzipSync(Buffer.from(fixture.optimized.hex, "hex")));
  await assert.rejects(verifyPagesComponent(owner, folder, "test"), /Core bytes or digest/);

  const release = "f".repeat(12), released = join(folder, "r", release);
  const component = join(released, "module"), partDir = join(released, "semio-parts");
  await Promise.all([mkdir(component, { recursive: true }), mkdir(partDir, { recursive: true })]);
  await writeFile(join(component, receiptName), await readFile(join(owner, receiptName)));
  const encoded = gzipSync(Buffer.from(fixture.unoptimized.hex, "hex"));
  const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
  const parts = [];
  for (const bytes of [encoded.subarray(0, 10), encoded.subarray(10)]) {
    const name = sha(bytes)+".gzpart";
    await writeFile(join(partDir, name), bytes);
    parts.push({ path: "/r/"+release+"/semio-parts/"+name, bytes: bytes.length });
  }
  const route = "/r/"+release+"/module/";
  const entry = {
    path: route+path.replace(/\.wasm$/u, "-"+fixture.unoptimized.sha256.slice(0, 16)+".wasm.gz.bin"),
    encoding: "identity" as const, parts, bytes: encoded.length, sha256: sha(encoded),
  };
  const site = { root: folder, release, files: [entry] };
  assert.equal(await verifyPagesComponent(owner, component, "test", site), 1);
  const interrupt = new AbortController(), progress: number[] = [];
  await assert.rejects(verifyPagesComponent(owner, component, "test", site, {
    signal: interrupt.signal,
    progress: row => { progress.push(row.bytes); interrupt.abort(); },
  }), /abort/i);
  assert.ok(progress.length > 0);
  assert.ok(progress.every(bytes => bytes > 0 && bytes <= fixture.unoptimized.bytes));
  const rawEntry = { ...entry, path: route+path, encoding: undefined, bytes: fixture.unoptimized.bytes, sha256: fixture.unoptimized.sha256 };
  assert.equal(await verifyPagesComponent(owner, component, "test", { ...site, files: [rawEntry] }), 1);
  await assert.rejects(verifyPagesComponent(owner, component, "test", { ...site, files: [entry, rawEntry] }), /Ambiguous/);
  const forged = { ...entry, sha256: "f".repeat(64) };
  await assert.rejects(verifyPagesComponent(owner, component, "test", { ...site, files: [forged] }), /Encoded static core differs/);
  await writeFile(join(folder, receiptName), "{}");
  await assert.rejects(verifyPagesComponent(owner, folder, "test"), /Published receipt/);
  await writeReceipt("prototype", false);
  await assert.rejects(verifyPagesComponent(owner, folder, "test"), /Release identity/);
  console.log("Release applied and omitted, prototype rejection, receipt difference, core digest and length, and pack path checked");
} finally {
  await rm(folder, { recursive: true, force: true });
}
