/** 🪣️ Downloads every file of one release into a content-addressed store: resumable, cancellable, verified by SHA-256, with progress in bytes. A file is accepted either as published or, for a gzip payload, as its inflated content. */
export async function fillReleaseV1(release, { store, base, signal, progress, fetchFile = fetch, lanes = 4, priority = "auto" }) {
  const total = release.files.reduce((sum, file) => sum + file.bytes, 0);
  const received = new Map();
  let done = 0;
  const report = (file, bytes) => {
    const next = Math.min(bytes, file.bytes);
    done += next - (received.get(file.path) ?? 0);
    received.set(file.path, next);
    progress?.({ done, total, path: file.path });
  };
  const hex = async bytes => [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("");
  const types = { html: "text/html; charset=utf-8", js: "text/javascript; charset=utf-8", mjs: "text/javascript; charset=utf-8", css: "text/css; charset=utf-8", json: "application/json", wasm: "application/wasm", svg: "image/svg+xml", png: "image/png", ico: "image/x-icon", woff: "font/woff", woff2: "font/woff2", ttf: "font/ttf", txt: "text/plain; charset=utf-8" };
  const key = file => new URL("__semio/" + file.sha256, base).href;
  const queue = [...release.files];
  const failures = new AbortController();
  const stop = signal ? AbortSignal.any([signal, failures.signal]) : failures.signal;
  const one = async file => {
    stop.throwIfAborted();
    if (await store.match(key(file))) return report(file, file.bytes);
    const url = new URL(file.path.split("/").map(encodeURIComponent).join("/"), base).href;
    const response = await fetchFile(url, { cache: "no-cache", signal: stop, priority });
    if (!response.ok || !response.body) throw new Error("release.fetch-failed " + response.status + " " + file.path);
    const reader = response.body.getReader(), parts = [];
    let length = 0;
    for (let next = await reader.read(); !next.done; next = await reader.read()) {
      parts.push(next.value);
      length += next.value.length;
      report(file, length);
    }
    const bytes = new Uint8Array(length);
    let offset = 0;
    for (const part of parts) { bytes.set(part, offset); offset += part.length; }
    const digest = await hex(bytes);
    if (digest !== file.sha256 && digest !== file.content?.sha256) { received.set(file.path, 0); throw new Error("release.digest-mismatch " + file.path); }
    await store.put(key(file), new Response(bytes, { headers: { "content-type": types[file.path.split(".").pop()] ?? "application/octet-stream" } }));
    report(file, file.bytes);
  };
  const lane = async () => {
    for (let file = queue.shift(); file; file = queue.shift()) await one(file);
  };
  try {
    await Promise.all(Array.from({ length: lanes }, lane));
  } catch (error) {
    failures.abort(error);
    throw error;
  }
  return { total };
}
