import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, realpath } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { withVerifiedCheckoutSnapshotV1, checkoutSnapshotProvesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { parseComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { parseComponentSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { assertComponentCheckoutProvenanceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️provenance/🟦️.ts";
import pins from "./editor-ingress-release-pins.json" with {type:"json"};
import provenance from "./editor-snapshot-provenance-v2.json" with {type:"json"};

export const releaseComponentPins = Object.freeze([...pins, ...provenance.cancellationOwners]);

export function requireComponentBinding(receipt: ReturnType<typeof parseComponentReceiptV1>, sources: ReturnType<typeof parseComponentSourcesV1>, rawSha256: string, rawBytes: number) {
  assert.equal(receipt.schema, "semio.plugin.component-receipt/v1");
  assert.equal(receipt.pluginId, "trinity");
  assert.equal(receipt.packageId, "semio:trinity");
  assert.equal(receipt.profile, "release");
  assert.equal(receipt.target, "wasm32-wasip2");
  assert.equal(receipt.sourceTreeDigest, sources.sourceTreeDigest);
  assert.equal(receipt.wasmSha256, rawSha256);
  assert.equal(receipt.wasmBytes, rawBytes);
}

export function requirePinnedComponentSources(sources: ReturnType<typeof parseComponentSourcesV1>, expected: readonly Readonly<{path:string;sha256:string}>[]) {
  const rows = new Map(sources.rows);
  for (const pin of expected) assert.equal(rows.get(pin.path), pin.sha256, "Component provenance missing or differs for pinned owner: " + pin.path);
}

async function hashFile(path: string) {
  const hash = createHash("sha256"); let bytes = 0;
  for await (const chunk of createReadStream(path)) { hash.update(chunk); bytes += chunk.length; }
  return { sha256: hash.digest("hex"), bytes };
}

async function main() {
  const [snapshotRoot, snapshotDigest, receiptPath, sourcesPath, rawPath, ...extra] = process.argv.slice(2);
  assert.equal(extra.length, 0);
  assert.ok([snapshotRoot, receiptPath, sourcesPath, rawPath].every(value => value && isAbsolute(value)));
  assert.match(snapshotDigest ?? "", /^[a-f0-9]{64}$/u);
  const receipt = parseComponentReceiptV1(await readFile(receiptPath!, "utf8"));
  const sources = parseComponentSourcesV1(await readFile(sourcesPath!, "utf8"));
  requirePinnedComponentSources(sources, releaseComponentPins);
  const raw = await hashFile(rawPath!);
  requireComponentBinding(receipt, sources, raw.sha256, raw.bytes);
  const workspace = resolve(import.meta.dirname, "../../../../../../..");
  await withVerifiedCheckoutSnapshotV1({workspace, digest:snapshotDigest!, signal:new AbortController().signal}, async snapshot => {
    assert.equal(await realpath(snapshotRoot!), await realpath(snapshot.root));
    await assertComponentCheckoutProvenanceV1(snapshot.root, {sources:sources.rows, sourceTreeDigest:sources.sourceTreeDigest});
    const checks = await Promise.all(releaseComponentPins.map(async row => ({...row, observed:(await hashFile(join(snapshot.root,row.path))).sha256})));
    assert.ok(checks.every(row => row.sha256 === row.observed), "Pinned release owner differs");
    const ledger = await checkoutSnapshotProvesV1(snapshot.root, checks.map(row => [row.path,row.observed]));
    assert.equal(ledger.proved, checks.length);
    assert.deepEqual(ledger.missing, []); assert.deepEqual(ledger.differing, []);
    console.log(JSON.stringify({snapshotRoot:snapshot.root,snapshotDigest:snapshot.digest,componentSourceDigest:sources.sourceTreeDigest,rawSha256:raw.sha256,sourceRows:sources.rows.length,pins:checks}));
  });
}
if (import.meta.main) await main();
