import assert from "node:assert/strict";

/** 🗝️ Lists the release addresses that can hold this asset's verified bytes. */
export function drawCacheKeysV1(file, base) {
  return [...new Set([file, file.content].filter(Boolean).map(({ sha256, bytes }) => new URL(`__semio/${sha256}/${bytes}`, base).href))];
}

/** 🗃️ Verifies that Draw's current browser page repaired an evicted release asset after reconnect. */
export async function assertDrawCacheRecoveryV1(page, keys, file, navigationEpoch) {
  await page.waitForFunction(async keys => {
    if (document.documentElement.dataset.semioOffline !== "ready") return false;
    const cache = await caches.open("semio-content-v2");
    for (const key of keys) {
      const hit = await cache.match(key);
      if (hit) {
        void hit.body?.cancel().catch(() => undefined);
        return true;
      }
    }
    return false;
  }, keys, { timeout: 60000 });
  const result = await page.evaluate(async keys => {
    const cache = await caches.open("semio-content-v2");
    for (const key of keys) {
      const hit = await cache.match(key);
      if (!hit) continue;
      const bytes = await hit.arrayBuffer();
      const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
      const sha256 = [...digest].map(byte => byte.toString(16).padStart(2, "0")).join("");
      return { bytes: bytes.byteLength, sha256, key, navigationEpoch: performance.timeOrigin };
    }
    return null;
  }, keys);
  assert(result, "Draw lost the recovered offline asset before measurement");
  assert.equal(result.navigationEpoch, navigationEpoch, "Draw reloaded instead of recovering in the same page");
  assert([file, file.content].some(allowed => allowed?.bytes === result.bytes && allowed?.sha256 === result.sha256),
    "Recovered offline Draw asset does not match the admitted byte representations");
  assert(new URL(result.key).pathname.endsWith(`/__semio/${result.sha256}/${result.bytes}`),
    "Recovered offline Draw asset does not match its cache address");
  return { bytes: result.bytes, sha256: result.sha256 };
}
