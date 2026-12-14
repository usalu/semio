import assert from "node:assert/strict";
import { createHash } from "node:crypto";

/** 🔎️ Hashes an asset while holding at most the current streamed chunk. */
export async function browserAssetSha256V1(body, { path, bytes }) {
  assert.ok(body && Number.isSafeInteger(bytes) && bytes >= 0, `Invalid browser asset extent: ${path}`);
  const hash = createHash("sha256");
  let remaining = bytes;
  for await (const chunk of body) {
    assert.ok(chunk.byteLength <= remaining, `Browser asset exceeds receipt: ${path}`);
    hash.update(chunk);
    remaining -= chunk.byteLength;
  }
  assert.equal(remaining, 0, `Browser asset is truncated: ${path}`);
  return hash.digest("hex");
}

/** 📡️ Verifies the bytes fetched by the browser against the selected local publication. */
export async function verifyServedBrowserAssetsV1(moduleUrl, assets, fetchAsset = fetch) {
  for (const asset of assets) {
    const response = await fetchAsset(new URL(asset.path, moduleUrl), { signal: AbortSignal.timeout(60000) });
    assert.equal(response.status, 200, asset.path);
    assert.equal(await browserAssetSha256V1(response.body, asset), asset.sha256, asset.path);
  }
}
