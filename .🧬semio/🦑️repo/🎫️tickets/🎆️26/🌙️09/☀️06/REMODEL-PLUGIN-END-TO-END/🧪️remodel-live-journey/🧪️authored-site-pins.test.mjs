/** 🔏️ Checks that the exact authored receipt and routing manifest are served together. */
import { sha256 } from "@noble/hashes/sha2.js";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { expect, test } from "bun:test";
import { checkAuthoredSitePinsV1, readAuthoredSiteAuditV1 } from "./📜️authored-site-pins.mjs";

test("the browser evidence pins both exact served documents and refuses tampering", async () => {
  const receipt = '{"version":1,"files":[]}';
  const manifest = '{"version":1,"entries":["/assets/app.js"],"files":[]}';
  const fingerprint = value => Buffer.from(sha256(new TextEncoder().encode(value))).toString("hex");
  const audit = { candidateReceiptSha256: fingerprint(receipt), runtimeManifestSha256: fingerprint(manifest) };
  let override;
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === override) return new Response("changed");
    return new Response(path === "/.semio-site.json" ? receipt : manifest);
  } });
  try {
    const verify = () => checkAuthoredSitePinsV1(server.url.href, audit);
    await expect(verify()).resolves.toEqual(JSON.parse(manifest));
    override = "/semio-site.json";
    await expect(verify()).rejects.toThrow("/semio-site.json");
    override = "/.semio-site.json";
    await expect(verify()).rejects.toThrow("/.semio-site.json");
    await expect(checkAuthoredSitePinsV1("https://example.invalid/", audit)).rejects.toThrow("loopback");
  } finally { await server.stop(true); }
});

test("the audited route is bounded and tied to the independently supplied core digest", async () => {
  const directory = await mkdtemp(join(import.meta.dir, "..", "🗑️generated", "pins-"));
  const path = join(directory, "audit.json");
  const audit = { candidateReceiptSha256: "1".repeat(64), runtimeManifestSha256: "2".repeat(64),
    core: { path: "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm.gz.bin", format: "split-gzip",
      bytes: 8, sha256: "3".repeat(64) } };
  try {
    await writeFile(path, JSON.stringify(audit));
    expect(readAuthoredSiteAuditV1(path, audit.core.sha256)).toEqual(audit);
    expect(() => readAuthoredSiteAuditV1(path, "4".repeat(64))).toThrow("independently verified");
    audit.core.bytes = Number.MAX_SAFE_INTEGER;
    await writeFile(path, JSON.stringify(audit));
    expect(() => readAuthoredSiteAuditV1(path, "3".repeat(64))).toThrow("canonical site route");
  } finally { await rm(directory, { recursive: true, force: true }); }
});
