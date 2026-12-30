import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { makeStaticCoreProof, readStaticCoreProof, staticCoreDirectory } from "./static-core-proof.mjs";

const hash = data => createHash("sha256").update(data).digest("hex");
const editor = "semio_hub_stdio_pdf_1_7_editor_prototype_component";
const wasm = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]);

async function fixture(t) {
  const box = await mkdtemp(join(import.meta.dirname, "🗑️generated", "scp-"));
  t.after(() => rm(box, { recursive: true, force: true }));
  const site = join(box, "site"), stage = join(box, "stage"), builder = join(box, "cargo.json");
  const artifact = join(box, editor + ".wasm");
  const module = join(site, staticCoreDirectory.slice(1));
  await mkdir(module, { recursive: true });
  await mkdir(stage);
  await writeFile(join(site, "index.html"), "<!doctype html>");
  await writeFile(artifact, wasm);
  const receipts = JSON.stringify({ strings: [artifact], units: [{ message: { reason: "compiler-artifact", target: { name: editor }, filenames: [artifact] }, artifacts: [{ path: 0, sha256: hash(wasm) }] }] });
  const receiptPath = join(box, "receipt.json");
  await writeFile(receiptPath, receipts);
  await writeFile(builder, JSON.stringify({ schema: "semio.cargo.capture/v1", exit: { status: 0 }, receipt: { path: receiptPath, sha256: hash(receipts) } }));
  const stagedReceipt = JSON.stringify({ schema: "semio.plugin.component-receipt/v1", pluginId: "stdio-pdf", profile: "prototype", wasmSha256: hash(wasm), wasmBytes: wasm.length });
  await writeFile(join(stage, "🧾️receipt.json"), stagedReceipt);
  await writeFile(join(stage, "🧾️transpile.json"), JSON.stringify({ rawComponentSha256: hash(wasm), componentReceiptSha256: hash(stagedReceipt) }));
  for (const suffix of [".core.wasm", ".core2.wasm"]) await writeFile(join(stage, editor + suffix), wasm);
  const compressed = join(module, editor + ".core.wasm.gz.bin");
  await writeFile(compressed, gzipSync(wasm));
  await writeFile(join(module, editor + ".core2.wasm"), wasm);
  return { builder, stage, site, compressed, receiptPath };
}

test("binds plain and compressed deliveries to the captured stage", async t => {
  const { builder, stage, site } = await fixture(t);
  const proof = await makeStaticCoreProof(builder, stage, site);
  const expected = readStaticCoreProof(proof);
  assert.deepEqual(expected.hashes, { [editor + ".core.wasm.gz.bin"]: hash(gzipSync(wasm)), [editor + ".core2.wasm"]: hash(wasm) });
  assert.equal(expected.component, hash(wasm));
  assert.equal(expected.directory, staticCoreDirectory);
  assert.throws(() => readStaticCoreProof({ ...proof, directory: "/outside" }), /Invalid static editor proof/);
});

test("rejects altered delivered bytes and a modified compiler receipt", async t => {
  const { builder, stage, site, compressed, receiptPath } = await fixture(t);
  await writeFile(compressed, gzipSync(Buffer.concat([wasm, Buffer.of(0)])));
  await assert.rejects(makeStaticCoreProof(builder, stage, site), /differs from staging/);
  await writeFile(receiptPath, "{}");
  await assert.rejects(makeStaticCoreProof(builder, stage, site), /Cargo receipt changed/);
});

test("the delivered component drops names and debug sections of nested cores only", async () => {
  const { deliveredComponent } = await import("./static-core-proof.mjs");
  const { createHash } = await import("node:crypto");
  const custom = (name, body) => Buffer.from([0, name.length + 1 + body.length, name.length, ...Buffer.from(name), ...body]);
  const header = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]), type = Buffer.from([1, 4, 1, 96, 0, 0]);
  const outer = Buffer.from([0, 97, 115, 109, 13, 0, 1, 0]), wrap = core => Buffer.concat([outer, Buffer.from([1, core.length]), core, custom("name", [1])]);
  const linked = wrap(Buffer.concat([header, type, custom("name", [1, 2]), custom(".debug_info", [3]), custom("component-type", [4])]));
  const expected = wrap(Buffer.concat([header, type, custom("component-type", [4])]));
  const actual = deliveredComponent(linked);
  if (actual.bytes !== expected.length || actual.sha256 !== createHash("sha256").update(expected).digest("hex")) throw new Error("wrong delivered bytes");
});
