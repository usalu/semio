/** 🕒️ Measures cold network and Wasm compilation phases for the same authenticated Forms bytes. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import type { StaticSiteManifest, StaticSitePart } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts";

type Inventory = {
  release: string;
  sha256: string;
  bytes: number;
  candidates: { size: number; parts: { bytes: number; sha256: string }[] }[];
};

const { values, positionals } = parseArgs({ options: { prepare: { type: "boolean" } }, allowPositionals: true });
const checkout = resolve(positionals[0] ?? "../forms.semio-tech.com");
const repo = resolve(import.meta.dir, "../../../../../../..");
const generated = join(import.meta.dir, "🗑️generated");
const manifest = await Bun.file(join(checkout, "semio-site.json")).json() as StaticSiteManifest;
const inventory = await Bun.file(join(generated, "chunk-inventories.json")).json() as Inventory;
const [core, extra] = manifest.files.filter(row => row.load === "startup");
if (!core || extra || manifest.release !== inventory.release || core.sha256 !== inventory.sha256 || core.bytes !== inventory.bytes) {
  throw Error("Benchmark source no longer matches the staged inventory");
}
const sources = core.parts.map(part => ({ bytes: part.bytes, data: Bun.file(join(checkout, part.path)) }));
for (const source of sources) if (source.data.size !== source.bytes) throw Error("Staged part size changed");
const assets = new Map<string, Blob>();
const variants: { label: string; mode: "prefetch" | "overlap"; parts: readonly StaticSitePart[] }[] = [
  { label: "existing", mode: "prefetch", parts: core.parts },
];
for (const [index, part] of core.parts.entries()) assets.set(part.path, sources[index]!.data);
for (const candidate of inventory.candidates) {
  let index = 0, offset = 0;
  const parts = candidate.parts.map(part => {
    const source = sources[index];
    if (!source || part.bytes < 1 || offset + part.bytes > source.bytes || !/^[a-f0-9]{64}$/u.test(part.sha256)) {
      throw Error("Benchmark inventory does not align with the verified source part edges");
    }
    const path = "/semio-parts/" + part.sha256 + ".gzpart";
    assets.set(path, source.data.slice(offset, offset + part.bytes));
    offset += part.bytes;
    if (offset === source.bytes) { index++; offset = 0; }
    return { path, bytes: part.bytes };
  });
  if (index !== sources.length) throw Error("Benchmark candidate does not cover the original file");
  variants.push({ label: String(candidate.size / 1048576) + " MiB", mode: "overlap", parts });
}
const bundled = await Bun.build({ entrypoints: [join(import.meta.dir, "verified-chunk-compile.ts")], target: "browser", format: "esm" });
if (!bundled.success || bundled.outputs.length !== 1) throw Error("Cannot bundle browser benchmark", { cause: bundled.logs });
const client = bundled.outputs[0]!;
console.log(JSON.stringify({ release: inventory.release, phases: ["first-verified", "transfer-verified", "decode-start", "compile-complete"], variants: variants.map(({ label, parts }) => ({ label, requests: parts.length })), bundleBytes: client.size }));
if (values.prepare) process.exit(0);

const suite = join(repo, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(repo, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(suite)("@playwright/test") as typeof import("@playwright/test");
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const pathname = new URL(request.url).pathname;
    if (pathname === "/") return new Response("<!doctype html><meta charset=utf-8>", { headers: { "Content-Type": "text/html" } });
    if (pathname === "/benchmark.js") return new Response(client, { headers: { "Content-Type": "application/javascript" } });
    const blob = assets.get(pathname);
    return blob ? new Response(blob, { headers: { "Cache-Control": "no-store" } }) : new Response(null, { status: 404 });
  },
});
const records = [];
try {
  for (const variant of variants) {
    const browser = await chromium.launch();
    try {
      const page = await browser.newPage();
      await page.goto(server.url.href);
      const cdp = await page.context().newCDPSession(page);
      await cdp.send("Network.enable");
      await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
      await cdp.send("Network.emulateNetworkConditions", {
        offline: false,
        latency: 40,
        downloadThroughput: 20_000_000 / 8,
        uploadThroughput: 5_000_000 / 8,
      });
      const row = await page.evaluate(async ({ label, parts, mode }) => {
        const { compileVerifiedGzipParts } = await import("/benchmark.js" as string);
        const start = performance.now();
        const timing: Record<string, number> = {};
        await compileVerifiedGzipParts(parts, (part: StaticSitePart, signal: AbortSignal) =>
          fetch(part.path, { signal }), AbortSignal.timeout(90_000), mode, (phase: string) => {
            timing[phase] = performance.now() - start;
          });
        return { label, timing, browser: navigator.userAgent };
      }, variant);
      records.push(row);
      console.log(JSON.stringify(row));
    } finally { await browser.close(); }
  }
  await Bun.write(join(generated, "verified-chunk-timings.json"), JSON.stringify({ release: inventory.release, records }, null, 2) + "\n");
} finally { await server.stop(true); }
