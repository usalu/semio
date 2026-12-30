/** 🔍️ Checks the actual installed page route and fingerprints the decoded Wasm within the audited extent. */
export async function verifyAuthoredCoreRouteInPageV1(expected) {
  const { url, split, gzip, bytes, sha256 } = expected;
  if (!Number.isSafeInteger(bytes) || bytes < 8 || !/^[a-f0-9]{64}$/u.test(sha256)) throw Error("Invalid authenticated core extent or digest");
  const resource = new URL(url);
  if (typeof globalThis.__semioRoutes !== "function" || globalThis.__semioRoutes(resource) !== split) throw Error("Site core split routing differs from inventory");
  const response = await fetch(resource, { signal: AbortSignal.timeout(60_000) });
  if (!response.ok || response.body === null) throw Error(`Site core request failed with HTTP ${response.status}`);
  const contentType = response.headers.get("content-type")?.split(";", 1)[0].trim();
  const contentEncoding = response.headers.get("content-encoding");
  if (contentType !== (gzip ? "application/octet-stream" : "application/wasm") || (contentEncoding !== null && contentEncoding !== "identity")) throw Error("Site core MIME or HTTP encoding differs from its route");
  const stream = gzip ? response.body.pipeThrough(new DecompressionStream("gzip")) : response.body;
  const reader = stream.getReader();
  const wasm = new Uint8Array(bytes);
  let extent = 0, finished = false;
  try {
    for (;;) {
      const row = await reader.read();
      if (row.done) { finished = true; break; }
      if (row.value.length > wasm.length - extent) throw Error("Decoded site core exceeds its authenticated extent");
      wasm.set(row.value, extent);
      extent += row.value.length;
    }
  } finally {
    if (!finished) void reader.cancel().catch(() => undefined);
    reader.releaseLock();
  }
  if (extent !== bytes) throw Error("Decoded site core extent differs from its authenticated input");
  if (wasm[0] !== 0 || wasm[1] !== 97 || wasm[2] !== 115 || wasm[3] !== 109) throw Error("Decoded site core is missing its WebAssembly header");
  const actual = Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", wasm)), value => value.toString(16).padStart(2, "0")).join("");
  if (actual !== sha256) throw Error("Decoded site core digest differs from its authenticated input");
  return { bytes: extent, sha256: actual, split, contentType };
}
