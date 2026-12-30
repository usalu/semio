/** 🧪️ Exercises release model custody with independently assembled snapshot and model digests. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import Ajv from "ajv";
import { verifyCadPublishedModelV1 } from "./verify-cad-published-model.ts";
import components from "./cad-release-components.json" with { type: "json" };
import tests from "./cad-published-model.instances.json" with { type: "json" };

const root = process.cwd();
const plug = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const { channelVersion } = JSON.parse(readFileSync(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json"), "utf8"));
const checkout = join(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot");
const { decodePackValue, encodePackValue, packValueToExactJson } = await import(join(root, "🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const { checkoutSnapshotBaseV1 } = await import(join(checkout, "🟦️.ts"));
const { encodeComponentReceiptV1 } = await import(join(plug, "🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts"));
const { HOST_GUEST_CONTRACT_RECORD_FILE, hostGuestContractRowsIdentityV1, encodeHostGuestContractIdentityV1 } = await import(join(plug, "🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts"));
const { verifySemanticDescriptorPairBytesV1 } = await import(join(plug, "📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
const receiptSchema = JSON.parse(readFileSync(join(plug, "🖨️describe/🏷️component-receipt/🧬️schema/🔣️.json"), "utf8"));
const validate = new Ajv({ strict: false }).compile(receiptSchema);
const sha = value => createHash("sha256").update(value).digest("hex");
const bufferJson = value => Buffer.from(JSON.stringify(value) + "\n");
const emit = (path, value) => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, value); };
const generated = resolve(import.meta.dirname, "../🗑️generated");
mkdirSync(generated, { recursive: true });
const scratch = realpathSync(mkdtempSync(join(generated, "m-")));
const originalCache = process.env.SEMIO_LAND_CACHE;
process.env.SEMIO_LAND_CACHE = join(scratch, "snap");

try {
  for (const id of ["cad", "cad-extension-aec-building-energy"]) {
    const component = components[id], workspace = scratch;
    const crate = component.owner + "/📦️packages/🦀️rust";
    const manifest = crate + "/Cargo.toml";
    const lock = id === "cad" ? "🌎️hub/Cargo.lock" : component.owner.slice(0, component.owner.lastIndexOf("/")) + "/Cargo.lock";
    const relation = relative(dirname(manifest), dirname(lock)).split(sep).join("/");
    const inputs = [
      [manifest, Buffer.from(`[package]\nname = "${component.package}"\nworkspace = "${relation}"\n`)],
      [lock, Buffer.from("version = 4\n")],
    ].sort(([left], [right]) => Buffer.compare(Buffer.from(left), Buffer.from(right)));
    const inputRows = inputs.map(([path, bytes]) => [path, sha(bytes)]);
    const ledger = inputs.map(([path, bytes]) => `f\t${path}\t${sha(bytes)}\t-\n`).join("");
    const cutSha = sha(ledger), lockSha = sha(inputs.find(([p]) => p === lock)[1]);
    const cut = join(checkoutSnapshotBaseV1(workspace), cutSha.slice(0, 12));
    emit(join(cut, ".snapshot.rows"), ledger);
    emit(join(cut, ".snapshot.json"), bufferJson({ version: 1, origin: workspace, digest: cutSha, files: 2, links: 0, bytes: inputs.reduce((n, [, bytes]) => n + bytes.length, 0) }));
    for (const [path, bytes] of inputs) emit(join(cut, path), bytes);

    const descriptor = decodePackValue(readFileSync(join(root, component.owner, "🛂️.descriptor.semio")));
    const fixtureDescriptor = { ...descriptor, manifest: { ...descriptor.manifest, version: "0.9.9" }, executionProtocol: { appChannelVersion: channelVersion } };
    const pack = encodePackValue(fixtureDescriptor);
    const json = Buffer.from(JSON.stringify(packValueToExactJson(fixtureDescriptor)));
    const semantic = verifySemanticDescriptorPairBytesV1(json, pack).semanticSha256;
    const artifact = Buffer.from("0061736d0d000100", "hex");
    const contract = Buffer.from(encodeHostGuestContractIdentityV1(hostGuestContractRowsIdentityV1([["fixture", sha("host contract")]])));
    const storeParent = join(workspace, ".cache/b/p/m/browser/release/component-models", sha(crate).slice(0, 24));
    for (const row of tests) {
      const parent = row.custody === "export" ? join(workspace, id + "-export-" + row.change) : storeParent;
      const wrongHash = "ab".repeat(32);
      const selectedRows = row.change === "recorded-lock" ? inputRows.map(([name, hash]) => [name, name === lock ? wrongHash : hash]) : inputRows;
      const sourceTreeDigest = sha(JSON.stringify(selectedRows));
      const sourceBytes = bufferJson({ schema: "semio.plugin.component-sources/v1", sourceTreeDigest, rows: selectedRows });
      const componentBytes = row.change === "header" ? Buffer.from("0061736d01000000", "hex") : artifact;
      const receipt = { schema: "semio.plugin.component-receipt/v1", pluginId: row.change === "plugin" ? "unrelated" : id,
        packageId: row.change === "package" ? "semio:unrelated" : component.packageId,
        profile: row.change === "profile" ? "prototype" : "release", target: row.change === "target" ? "wasm32-unknown-unknown" : "wasm32-wasip2",
        wasmSha256: row.change === "digest" ? wrongHash : sha(componentBytes), wasmBytes: componentBytes.length,
        semanticDescriptorSha256: semantic, toolchain: "rustc 1.99.0 (" + "2".repeat(40) + ")", sourceTreeDigest, provenanceSha256: "3".repeat(64) };
      if (row.change === "target") assert.equal(validate(receipt), false);
      else assert.equal(validate(receipt), true, JSON.stringify(validate.errors));
      const receiptBytes = row.change === "target" ? bufferJson(receipt) : Buffer.from(encodeComponentReceiptV1(receipt));
      const generation = row.change === "generation" ? "6".repeat(24) : sha(JSON.stringify([sha(receiptBytes), sha(sourceBytes), sha(contract), null, null])).slice(0, 24);
      const dir = join(parent, generation);
      emit(join(dir, "📦️component.wasm"), componentBytes);
      emit(join(dir, "🧾️receipt.json"), receiptBytes);
      emit(join(dir, "🧾️sources.json"), sourceBytes);
      emit(join(dir, HOST_GUEST_CONTRACT_RECORD_FILE), contract);
      emit(join(dir, "🔣️.json"), json);
      emit(join(dir, "🛂️.descriptor.semio"), pack);
      emit(join(parent, "head.json"), bufferJson({ version: 1, generation, previous: row.change === "historic-head" ? ["8".repeat(24)] : [] }));
      const expected = row.change === "inactive" ? "8".repeat(24) : generation;
      const actualLock = row.change === "physical-lock" ? Buffer.from("version = 3\n") : inputs.find(([path]) => path === lock)[1];
      emit(join(cut, lock), actualLock);
      const run = () => verifyCadPublishedModelV1(workspace, id, cut, row.change === "snapshot" ? wrongHash : cutSha, lockSha, expected, false, row.custody === "export" ? parent : undefined);
      if (row.error) await assert.rejects(run, new RegExp(row.error), row.change + " " + id);
      else {
        const result = await run();
        assert.equal(result.generation, generation);
        assert.equal(result.sha256, sha(artifact));
        assert.equal(result.artifact, join(dir, "📦️component.wasm"));
      }
    }
  }
  console.log(`Verified ${tests.length * 2} cases for retained Core and extension release models`);
} finally {
  if (originalCache === undefined) delete process.env.SEMIO_LAND_CACHE;
  else process.env.SEMIO_LAND_CACHE = originalCache;
  rmSync(scratch, { recursive: true, force: true });
}
