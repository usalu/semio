/** 🧪️ Runs the authored bridge against a freshly transpiled, unoptimized Layout guest on loopback. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { copyFile, mkdir, mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer as createLoopbackServer } from "node:http";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { once } from "node:events";
import { chromium } from "playwright";
import { createServer } from "vite";

const [modelArg, transpileArg, supportArg, cutArg, chromiumPath] = process.argv.slice(2);
assert.ok(modelArg && transpileArg && supportArg && cutArg, "Expected retained model, transpile stage, existing support and immutable source cut");
const [model, transpile, support, cut] = [modelArg, transpileArg, supportArg, cutArg].map(path => resolve(path));
const workspace = process.cwd();
const framework = join(cut, "🧰️framework");
const bundle = join(framework, "🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle");
const material = join(bundle, "🏗️materialization");
const { hostShimSource } = await import(join(material, "🪢️host-shim-source/🟦️.ts"));
const { pluginComponentBridgeSource, monolithicComponentTable } = await import(join(material, "🌉️component-bridge-source/🟦️.ts"));
const { PLUGIN_HOST_SHIM_FILE } = await import(join(material, "🧾️contract/🟦️.ts"));
const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundle, "🕸️imports/🟦️.ts"));
const { rewritePreview2ShimImports } = await import(join(material, "🟦️.ts"));
const { artifactFiles } = await import(join(bundle, "📦️distribution/📋️inventory/🟦️.ts"));
const { finalizePluginDescriptor } = await import(join(bundle, "🛂️descriptor/🟦️.ts"));
const { KernelOriginalOperationIssuer, KernelOriginalResourcePool } = await import(join(framework, "🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts"));
const { repoToolCacheEnv } = await import(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoToolCacheEnv(workspace).PLAYWRIGHT_BROWSERS_PATH;
const json = async (directory: string, name: string) => JSON.parse(await readFile(join(directory, name), "utf8"));
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
async function digest(file: string) {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(file)) hash.update(chunk);
  return hash.digest("hex");
}

const receiptFile = "🧾️receipt.json";
const receipt = await json(model, receiptFile);
const stage = await json(transpile, "🧾️entry.json");
const base = "semio_hub_layout_component";
assert.equal(receipt.pluginId, "layout");
assert.equal(stage.digest, basename(transpile));
assert.equal(stage.key.stage, "transpile");
assert.equal(stage.key.tools.base, base);
assert.equal(stage.key.inputs.component, receipt.wasmSha256);
assert.equal(await digest(join(model, "📦️component.wasm")), receipt.wasmSha256);
const descriptor = await readFile(join(model, "🛂️.descriptor.semio"));
assert.equal(sha(descriptor), receipt.semanticDescriptorSha256);
const finalized = finalizePluginDescriptor(descriptor, "layout");

const temp = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(temp, { recursive: true });
const staging = await mkdtemp(join(temp, "pu-"));
let server: Awaited<ReturnType<typeof createServer>> | undefined;
let loopback: ReturnType<typeof createLoopbackServer> | undefined;
let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
try {
  const assets = join(staging, "public", "m");
  const guest = join(assets, "📏️layout");
  const vendor = join(assets, PREVIEW2_VENDOR_RELATIVE);
  await mkdir(guest, { recursive: true });
  await mkdir(dirname(vendor), { recursive: true });
  const retained = stage.files.filter(({ path }: { path: string }) => path === base + ".js" || /^semio_hub_layout_component\.core[0-9]*\.wasm$/u.test(path));
  assert.ok(retained.length >= 2 && retained.some(({ path }: { path: string }) => path === base + ".js"));
  for (const row of retained) {
    const source = join(transpile, row.path);
    const target = join(guest, row.path);
    assert.ok(target.length <= 256, target);
    await copyFile(source, target);
    assert.equal((await stat(target)).size, row.bytes, row.path);
    assert.equal(await digest(target), row.sha256, row.path);
  }
  for (const [name, source] of artifactFiles(join(support, PREVIEW2_VENDOR_RELATIVE))) {
    const target = join(vendor, name);
    assert.ok(target.length <= 256, target);
    await mkdir(dirname(target), { recursive: true });
    await copyFile(source, target);
  }
  rewritePreview2ShimImports(join(guest, base + ".js"), vendor);
  await writeFile(join(guest, PLUGIN_HOST_SHIM_FILE), hostShimSource());
  await writeFile(join(guest, "bridge.js"), pluginComponentBridgeSource(base, monolithicComponentTable(JSON.parse(finalized.json), base)));
  await copyFile(join(model, receiptFile), join(guest, receiptFile));
  await writeFile(join(staging, "index.html"), "<!doctype html><title>Layout guest preflight</title>");
  server = await createServer({
    root: staging,
    configFile: false,
    cacheDir: join(staging, ".vite"),
    server: { middlewareMode: true, watch: null, hmr: false },
    optimizeDeps: { noDiscovery: true, include: [] },
  });
  loopback = createLoopbackServer((req, res) => {
    res.setHeader("Cross-Origin-Opener-Policy", "same-origin");
    res.setHeader("Cross-Origin-Embedder-Policy", "require-corp");
    server!.middlewares(req, res);
  });
  const listening = once(loopback, "listening");
  loopback.listen(0, "127.0.0.1");
  await listening;
  const address = loopback.address();
  assert.ok(address && typeof address !== "string");
  const origin = "http://127.0.0.1:" + address.port;
  console.log("Serving ticket-only guest on " + origin);
  browser = await chromium.launch({ ...(chromiumPath ? { executablePath: resolve(chromiumPath) } : { channel: "chromium" }), headless: true });
  const page = await browser.newPage();
  const served = new Set<string>();
  page.on("response", response => {
    if (response.ok()) served.add(decodeURIComponent(new URL(response.url()).pathname));
  });
  page.on("pageerror", error => console.error(error));
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  const bytes = 64 * 1024 * 1024;
  const stock = { grant: { maximumItems: 1 << 20, maximumCopyBytes: bytes, maximumCapacityBytes: bytes, maximumReleaseBytes: bytes, maximumDepth: 64 }, fuel: 1 << 24, maximumElapsedUs: 120_000_000n };
  const pool = new KernelOriginalResourcePool(stock);
  const admission = new KernelOriginalOperationIssuer((request: typeof stock) => pool.admit(request)).admit(stock);
  const browserEval = page.evaluate(async ({ admission, path }) => {
    if (!crossOriginIsolated || typeof WebAssembly.Suspending !== "function") throw Error("Isolated Chromium JSPI required");
    const { createActorApi } = await import(path);
    const held: unknown[] = [];
    const returned: unknown[] = [];
    const api = await createActorApi("layout-unoptimized-preflight", 1n, admission, () => BigInt(Math.floor(performance.now() * 1_000)), {
      receipt: (value: unknown) => returned.push(value),
      hold: (value: unknown) => held.push(value),
      succeed: () => Promise.reject(new Error("Preflight has one original admission")),
    }, (url: string) => WebAssembly.compileStreaming(fetch(url)));
    const result = await api.describe();
    if (!(result instanceof Uint8Array)) throw Error("Expected guest descriptor bytes");
    return { descriptor: result.toBase64(), returned: returned.length, held: held.length };
  }, { admission, path: "/m/📏️layout/bridge.js" });
  const deadline = AbortSignal.timeout(120_000);
  const response = await Promise.race([browserEval, new Promise<never>((_, reject) => deadline.addEventListener("abort", () => reject(deadline.reason), { once: true }))]);
  assert.equal(response.returned, 1);
  assert.equal(response.held, 0);
  assert.equal(sha(Buffer.from(response.descriptor, "base64")), receipt.semanticDescriptorSha256);
  const final = finalizePluginDescriptor(Buffer.from(response.descriptor, "base64"), "layout");
  assert.deepEqual(final.pack, finalized.pack);
  for (const row of retained) assert.ok(served.has("/m/📏️layout/" + row.path), row.path);
  console.log(JSON.stringify({ kind: "unoptimized-layout-chromium-preflight", chromium: browser.version(), componentSha256: receipt.wasmSha256, descriptorSha256: receipt.semanticDescriptorSha256, coreFiles: retained.filter(({ path }: { path: string }) => path.endsWith(".wasm")).map(({ path, sha256 }: { path: string; sha256: string }) => ({ path, sha256 })) }));
} finally {
  await browser?.close();
  if (loopback?.listening) await new Promise<void>((complete, fail) => loopback!.close(error => error ? fail(error) : complete()));
  await server?.close();
  await rm(staging, { recursive: true, force: true });
}
