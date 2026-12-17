/** 🧾️ Binds a published Draw source receipt to the exact managed checkout used by its build. */
import assert from "node:assert/strict";
import { join, resolve } from "node:path";

const [directory, sourceRoot, sourceDigest, wasmDigest] = Bun.argv.slice(2);
assert(directory && sourceRoot && /^[a-f0-9]{64}$/u.test(sourceDigest ?? "") && /^[a-f0-9]{64}$/u.test(wasmDigest ?? ""));
const plugin = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const { requireCheckoutSnapshotRootV1 } = await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { assertComponentCheckoutProvenanceV1 } = await import(join(plugin, "📦️model/📸️provenance/🟦️.ts"));
const { parseComponentSourcesV1 } = await import(join(plugin, "🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts"));
const snapshot = await requireCheckoutSnapshotRootV1(sourceRoot, process.cwd());
assert.equal(snapshot.digest, sourceDigest, "Unexpected held Draw source");
const receiptFile = Bun.file(join(directory, "🧾️receipt.json"));
const receiptText = await receiptFile.text();
const receipt = JSON.parse(receiptText);
assert.equal(receipt.pluginId, "draw");
assert.equal(receipt.profile, "prototype");
assert.equal(receipt.wasmSha256, wasmDigest);
const sources = parseComponentSourcesV1(await Bun.file(join(directory, "🧾️sources.json")).text());
assert.equal(sources.sourceTreeDigest, receipt.sourceTreeDigest);
await assertComponentCheckoutProvenanceV1(sourceRoot, { sourceTreeDigest: sources.sourceTreeDigest, sources: sources.rows }, AbortSignal.timeout(90_000));
assert.equal(await Bun.file(receiptFile.name!).text(), receiptText, "Draw receipt changed during checkout verification");
console.log(JSON.stringify({ wasmDigest, sourceDigest, sourceTreeDigest: sources.sourceTreeDigest, rows: sources.rows.length }));
