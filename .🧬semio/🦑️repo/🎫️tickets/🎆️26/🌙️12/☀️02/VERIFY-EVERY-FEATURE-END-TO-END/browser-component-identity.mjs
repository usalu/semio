import assert from "node:assert/strict";
import { createHash } from "node:crypto";

const workspace = new URL("../../../../../../../", import.meta.url);
const hexDigest = /^[a-f0-9]{64}$/u;
const coreName = /^[a-z0-9_]+[.]core[0-9]*[.]wasm$/u;

async function digest(stream) {
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of stream) {
    hash.update(chunk);
    bytes += chunk.byteLength;
  }
  assert.ok(bytes > 0, "Empty component core");
  return { sha256: hash.digest("hex"), bytes };
}

export async function verifyBrowserComponent(origin, pluginId, directory) {
  assert.match(pluginId, /^[a-z0-9-]+$/u);
  assert.match(directory, /^[^./\\]+$/u);
  const local = new URL(".cache/b/p/m/browser/prototype/modules/" + directory + "/", workspace);
  const served = new URL("/🔌️plugin-modules/" + directory + "/", origin);
  const receiptName = "🧾️receipt.json";
  const receiptFile = Bun.file(new URL(receiptName, local));
  const receiptText = await receiptFile.text();
  const receipt = JSON.parse(receiptText);
  assert.equal(receipt.schema, "semio.plugin.component-receipt/v1");
  assert.equal(receipt.pluginId, pluginId);
  assert.equal(receipt.profile, "prototype");
  assert.equal(receipt.target, "wasm32-wasip2");
  assert.match(receipt.wasmSha256, hexDigest);
  assert.match(receipt.semanticDescriptorSha256, hexDigest);
  const checkReceipt = async () => {
    const response = await fetch(new URL(receiptName, served), { signal: AbortSignal.timeout(10000) });
    assert.equal(response.status, 200);
    assert.equal(await response.text(), receiptText, "Served receipt differs from the publication");
  };
  await checkReceipt();

  const marker = Bun.file(new URL(".semio-artifact.json", local));
  const markerText = await marker.text();
  const names = JSON.parse(markerText).files.filter(name => coreName.test(name)).sort();
  assert.ok(names.length > 0 && names.length <= 16, "Bounded issued core list required");
  assert.equal(new Set(names).size, names.length);
  const cores = [];
  for (const name of names) {
    const response = await fetch(new URL(name, served), { signal: AbortSignal.timeout(120000) });
    assert.equal(response.status, 200, name);
    assert.match(response.headers.get("content-type") ?? "", /^application\/wasm(?:;|$)/u, name);
    assert.ok(response.body, name);
    const actual = await digest(response.body);
    const expected = await digest(Bun.file(new URL(name, local)).stream());
    assert.deepEqual(actual, expected, "Served core differs from the publication: " + name);
    cores.push({ name, ...actual });
  }

  await checkReceipt();
  assert.equal(await receiptFile.text(), receiptText, "Publication changed during verification");
  assert.equal(await marker.text(), markerText, "Component inventory changed during verification");
  return { pluginId, wasmSha256: receipt.wasmSha256, descriptorSha256: receipt.semanticDescriptorSha256, cores };
}

if (import.meta.main) console.log(JSON.stringify(await verifyBrowserComponent(...process.argv.slice(2))));
