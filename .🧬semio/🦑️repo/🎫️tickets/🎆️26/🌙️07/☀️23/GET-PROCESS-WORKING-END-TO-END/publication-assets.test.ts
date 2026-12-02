import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { browserSupportSha256, bundleSha256, verifyServedSha256 } from "./publication-assets";
import { createHash } from "node:crypto";
import fixture from "./publication-assets.fixture.json" with { type: "json" };

test("the receipt covers both shared dependencies and nested component files", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "publication-assets-"));
  try {
    const vendor = join(root, "vendor");
    const worker = join(root, "worker.js");
    const plugin = join(root, "plugin");
    mkdirSync(vendor);
    mkdirSync(join(plugin, "core"), { recursive: true });
    writeFileSync(join(vendor, "cli.js"), fixture.vendor);
    writeFileSync(worker, fixture.worker);
    writeFileSync(join(plugin, "core", "unit.wasm"), fixture.core);
    writeFileSync(join(plugin, "receipt.json"), "receipt");
    expect(await browserSupportSha256(vendor, worker)).toBe(fixture.supportSha256);
    expect(await bundleSha256(plugin, "receipt.json")).toBe(fixture.bundleSha256);

    writeFileSync(worker, "different worker");
    expect(await browserSupportSha256(vendor, worker)).not.toBe(fixture.supportSha256);
    writeFileSync(worker, fixture.worker);
    writeFileSync(join(vendor, "cli.js"), "different shim");
    expect(await browserSupportSha256(vendor, worker)).not.toBe(fixture.supportSha256);

    writeFileSync(join(plugin, "receipt.json"), "different receipt");
    expect(await bundleSha256(plugin, "receipt.json")).toBe(fixture.bundleSha256);
    writeFileSync(join(plugin, "core", "unit.wasm"), "different core");
    expect(await bundleSha256(plugin, "receipt.json")).not.toBe(fixture.bundleSha256);
  } finally {
    rmSync(root, { recursive: true });
  }
});

test("served publication retries only its local deadline", async () => {
  const counts = new Map<string, number>();
  const server = Bun.serve({ port: 0, fetch: async request => {
    const path = new URL(request.url).pathname;
    const count = (counts.get(path) ?? 0) + 1;
    counts.set(path, count);
    if (path === "/timeout" || path === "/retry" && count === 1) await Bun.sleep(200);
    if (path === "/http") return new Response("error", { status: 503 });
    return new Response(path === "/mismatch" ? "different" : fixture.vendor);
  } });
  const expected = createHash("sha256").update(fixture.vendor).digest("hex");
  const url = (path: string) => new URL(path, server.url);
  try {
    await verifyServedSha256(url("/retry"), expected, 50);
    expect(counts.get("/retry")).toBe(2);
    await expect(verifyServedSha256(url("/timeout"), expected, 50)).rejects.toThrow("/timeout");
    expect(counts.get("/timeout")).toBe(3);
    await expect(verifyServedSha256(url("/http"), expected, 50)).rejects.toThrow("503");
    expect(counts.get("/http")).toBe(1);
    await expect(verifyServedSha256(url("/mismatch"), expected, 50)).rejects.toThrow("/mismatch");
    expect(counts.get("/mismatch")).toBe(1);
  } finally {
    server.stop(true);
  }
});
