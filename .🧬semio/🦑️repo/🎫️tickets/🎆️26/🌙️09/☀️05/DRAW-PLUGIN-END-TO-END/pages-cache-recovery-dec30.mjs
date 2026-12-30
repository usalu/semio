import assert from "node:assert/strict";

/** 🗃️ Verifies that Draw's current browser page repaired an evicted release asset after reconnect. */
export async function assertDrawCacheRecoveryV1(page, key, file, navigationEpoch) {
  await page.waitForFunction(async cacheKey => {
    if (document.documentElement.dataset.semioOffline !== "ready") return false;
    const cache = await caches.open("semio-content-v2");
    const hit = await cache.match(cacheKey);
    void hit?.body?.cancel().catch(() => undefined);
    return !!hit;
  }, key, { timeout: 60000 });
  const result = await page.evaluate(async cacheKey => {
    const cache = await caches.open("semio-content-v2");
    const hit = await cache.match(cacheKey);
    if (!hit) return null;
    const bytes = await hit.arrayBuffer();
    const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
    const sha256 = [...digest].map(byte => byte.toString(16).padStart(2, "0")).join("");
    return { bytes: bytes.byteLength, sha256, navigationEpoch: performance.timeOrigin };
  }, key);
  assert(result, "Draw lost the recovered offline asset before measurement");
  assert.equal(result.navigationEpoch, navigationEpoch, "Draw reloaded instead of recovering in the same page");
  assert([file, file.content].some(allowed => allowed?.bytes === result.bytes && allowed?.sha256 === result.sha256),
    "Recovered offline Draw asset does not match the admitted byte representations");
  return { bytes: result.bytes, sha256: result.sha256 };
}
