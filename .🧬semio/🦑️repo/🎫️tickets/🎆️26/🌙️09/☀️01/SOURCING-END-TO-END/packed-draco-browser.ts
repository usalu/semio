import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { chromium } from "playwright";
import { build } from "vite";
import { DISTRIBUTION_LAYOUT, distributionSiteAssetNameV1, distributionSiteChunkNameV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🟦️.ts";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { opaqueDistributionScriptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📇️output/🟦️.ts";

const root = process.cwd();
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "packed-draco-")), input = join(folder, "input");
const built = join(folder, "vite"), output = join(folder, "site");
await mkdir(input);
const authored = await readFile(join(import.meta.dir, "draco-vite.html"), "utf8");
await writeFile(join(input, "index.html"), authored.replace("<!doctype html>", "<!doctype html><html><body>") + "</body></html>");
const location = resolve("🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🗿️framework-exports/gltf-preview.ts");
const pathId = (file: string) => relative(root, resolve(root, file)).replaceAll("\\", "/").replace(/^.*\/node_modules\//u, "node_modules/");
try {
  await build({
    configFile: false, publicDir: false, root: input, logLevel: "error",
    plugins: [{
      name: "actual-adapter",
      resolveId: id => id === "virtual:adapter" ? location : null,
    }],
    build: {
      outDir: built,
      rollupOptions: { output: {
        entryFileNames: "assets/entry-[hash].js",
        chunkFileNames: chunk => distributionSiteChunkNameV1(DISTRIBUTION_LAYOUT, {
          facadeModuleId: chunk.facadeModuleId === null ? null : pathId(chunk.facadeModuleId),
          moduleIds: chunk.moduleIds.map(pathId),
        }),
        assetFileNames: asset => distributionSiteAssetNameV1(DISTRIBUTION_LAYOUT, {
          originalFileNames: asset.originalFileNames.map(pathId),
          names: asset.names,
        }),
      } },
    },
  });
  const result = await packStaticSite({ source: built, out: output, versioned: { stableRoots: [] } });
  const server = Bun.serve({
    hostname: "127.0.0.1", port: 0,
    async fetch(request) {
      const url = new URL(request.url);
      const leaf = decodeURIComponent(url.pathname.slice(1)) || "index.html";
      const file = Bun.file(join(output, leaf));
      return await file.exists() ? new Response(file) : new Response(null, { status: 404 });
    },
  });
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    const pageResponse = await page.goto(server.url.href);
    await page.waitForFunction(() => "proof" in window, null, { timeout: 30000 });
    const proof = await page.evaluate(() => (window as unknown as { proof: Promise<{
      resources: { name: string; url: string; status: number }[]; positions: number[]; second: number[]; created: number; terminated: number; rejected: boolean;
    }> }).proof);
    assert.equal(pageResponse?.status(), 200);
    assert.deepEqual(proof.positions, [0,0,0,1,0,0,0,1,0]);
    assert.deepEqual(proof.second, proof.positions);
    assert.deepEqual([proof.created, proof.terminated, proof.rejected], [3,3,true]);
    assert.deepEqual(errors, []);
    for (const resource of proof.resources) {
      const servedPath = decodeURIComponent(new URL(resource.url, server.url).pathname);
      assert.equal(resource.status, 200);
      assert.ok(servedPath.startsWith("/r/" + result.release + "/"));
      const logicalPath = servedPath.slice(16);
      if (opaqueDistributionScriptV1(logicalPath)) {
        const [packed, original] = await Promise.all([readFile(join(output, servedPath.slice(1))), readFile(join(built, logicalPath))]);
        assert.ok(packed.equals(original), "Packed vendor script changed " + logicalPath);
      }
    }
    console.log(JSON.stringify({ release: result.release, ...proof }));
  } finally { await browser.close(); await server.stop(true); }
} finally { await rm(folder, { recursive: true, force: true }); }
