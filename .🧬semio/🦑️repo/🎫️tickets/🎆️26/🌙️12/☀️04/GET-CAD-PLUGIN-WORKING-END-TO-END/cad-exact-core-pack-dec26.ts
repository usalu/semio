/** 🧰️ Qualifies the native static-site packer against the exact gzip bytes of an existing CAD release. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream, createWriteStream } from "node:fs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const root = resolve(process.argv[2]!);
const work = resolve(process.argv[3]!);
const index = await readFile(join(root, "index.html"), "utf8");
const release = /\/r\/([a-f0-9]{12})\//u.exec(index)?.[1];
assert.ok(release, "Missing CAD release");
const { files: [core] } = JSON.parse(await readFile(join(root, "r", release, "🧾️packed.json"), "utf8"));
const source = join(work, "raw"), out = join(work, "pack");
await mkdir(work);
await mkdir(source, { recursive: false });
const coreName = "cad.core.wasm.gz.bin";
const encoded = join(source, coreName);
async function* original() {
  for (const part of core.parts) yield* createReadStream(join(root, decodeURIComponent(part.path)));
}
await pipeline(original(), createWriteStream(encoded, { flags: "wx" }));
await writeFile(join(source, "index.html"), '<html><head></head><body><main id="root"></main><script type="module" src="/app.js"></script></body></html>');
await writeFile(join(source, "app.js"), `const response = await fetch("/${coreName}");
const stream = response.body.pipeThrough(new DecompressionStream("gzip"));
await WebAssembly.compileStreaming(new Response(stream, {headers: {"content-type": "application/wasm"}}));
document.querySelector("#root").textContent = "Exact CAD core compiled";`);
const manifest = await packStaticSite({ source, out, documentStorage: "application" });
assert.equal(manifest.files.length, 1);
const [file] = manifest.files;
assert.equal(file!.path, "/" + coreName);
assert.equal(file!.encoding, "identity");
let bytes = 0;
const hash = createHash("sha256");
await pipeline((async function* () {
  for (const part of file!.parts) yield* createReadStream(join(out, part.path));
})(), createGunzip(), async chunks => {
  for await (const chunk of chunks) { bytes += chunk.length; hash.update(chunk); }
});
assert.equal(bytes, core.bytes);
assert.equal(hash.digest("hex"), core.sha256);
console.log(JSON.stringify({ release, packedBytes: file!.bytes, decodedBytes: bytes, decodedSha256: core.sha256, parts: file!.parts.length }));

if (process.argv.includes("--browser")) {
  const { chromium } = await import("playwright");
  const { server, origin } = await serveStaticSite(out);
  let browser;
  try {
    browser = await chromium.launch({ channel: process.platform === "darwin" ? "chrome" : undefined, headless: true });
    const page = await browser.newPage();
    const start = performance.now();
    await page.goto(origin);
    await page.getByText("Exact CAD core compiled", { exact: true }).waitFor({ timeout: 60_000 });
    assert.equal(await page.locator("#semio-loader").count(), 0);
    console.log(`Chrome compiled the exact packed CAD core in ${Math.round(performance.now() - start)} ms`);
  } finally {
    await browser?.close();
    server.closeAllConnections();
    server.close();
  }
}
