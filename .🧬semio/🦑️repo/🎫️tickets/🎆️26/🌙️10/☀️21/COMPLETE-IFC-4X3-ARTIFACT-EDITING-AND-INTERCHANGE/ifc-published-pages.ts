/** 🔏 Compares the publicly served IFC Pages payloads with the accepted build. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

type File = { path: string; bytes: number; sha256: string };
type Get = (url: URL, init: RequestInit) => Promise<Response>;
const publicPaths = ["404.html", "app.js", "edition-worker.js", "index.html", "loader.js", "wall.ifc"];

export async function verifyPublishedIfcPages(base: URL, files: readonly File[], get: Get = fetch) {
  assert.ok(base.protocol === "https:" && !base.username && !base.password &&
    !base.search && !base.hash && base.pathname.endsWith("/"), "Invalid publication URL");
  for (const path of publicPaths) {
    const file = files.find(item => item.path === path);
    assert.ok(file, `${path}: absent from accepted inventory`);
    const response = await get(new URL(path === "index.html" ? "." : path, base), { redirect: "manual", signal: AbortSignal.timeout(15_000) });
    if (response.status !== 200 || !response.body) {
      await response.body?.cancel();
      throw new Error(`${path}: HTTP ${response.status}`);
    }
    const reader = response.body.getReader();
    const digest = createHash("sha256");
    let bytes = 0;
    try {
      for (;;) {
        const { done, value } = await reader.read();
        if (done) break;
        bytes += value.byteLength;
        assert.ok(bytes <= file.bytes, `${path}: response size exceeds the accepted asset`);
        digest.update(value);
      }
    } finally {
      await reader.cancel();
    }
    assert.equal(bytes, file.bytes, `${path}: response size differs from the accepted asset`);
    assert.equal(digest.digest("hex"), file.sha256, `${path}: digest differs from the accepted asset`);
  }
  return publicPaths.slice();
}

if (import.meta.main) {
  const [candidate, expectedManifest, url] = process.argv.slice(2);
  assert.ok(candidate && expectedManifest && url, "Pass accepted candidate directory, manifest SHA-256 and publication URL");
  const inventory = await inspectStandaloneIfcPages(candidate);
  assert.equal(inventory.sha256, expectedManifest, "Local candidate differs from the accepted release");
  const verified = await verifyPublishedIfcPages(new URL(url), inventory.files);
  console.log(JSON.stringify({ url, manifest: expectedManifest, verified }));
}
