/** 🧰️ Exercises the shared loader and notice in independent browser realms with the actual candidate's split core. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

const [candidate, artifacts] = process.argv.slice(2).map((value) => resolve(value));
assert.ok(candidate && artifacts);
const { chromium } = createRequire(join(process.env.SEMIO_PLAYGROUND_COPY ?? join(process.env.HOME!, ".rb/pg"), "package.json"))("@playwright/test");
const source = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed");
const manifestPath = "/🧾️packed.json";
const manifestFile = Bun.file(join(candidate, manifestPath));
const manifest = await manifestFile.json();
const core = manifest.files.find(({ path }) => path.includes("/📸️remodel/"));
assert.ok(core?.parts?.length > 1);
const partPath = "/" + core.parts[0].path;
const policy = await Bun.file(join(source, "🧬️schema/🔣️.json")).json().then((schema) => schema.$defs.PackedSitePolicyV1.const);
const prefix = "semio-packed:";
await mkdir(artifacts, { recursive: true });

const entries = {
  "page": `import { packedLoadScopeV1, watchPackedLoadsV1 } from ${JSON.stringify(join(source, "🪟️notice/🟦️.ts"))};
watchPackedLoadsV1(document);
const worker = new Worker("/worker.js", { type: "module", name: ${JSON.stringify(prefix)} + packedLoadScopeV1(document) });
worker.onmessage = ({ data }) => { document.body.dataset.compiled = data; };
`,
  "worker": `import { createPackedCoreLoaderV1, PACKED_LOAD_SCOPE_PREFIX } from ${JSON.stringify(join(source, "📥️loader/🟦️.ts"))};
const loader = createPackedCoreLoaderV1(${JSON.stringify({ ...policy, attempts: 1, retryDelayMs: 1 })}, self.name.slice(PACKED_LOAD_SCOPE_PREFIX.length));
try {
  const wasm = await loader.load(new URL(${JSON.stringify(core.path)}, self.location).href, (response) => WebAssembly.compileStreaming(response));
  self.postMessage(wasm ? "ready" : "missing");
} catch (error) {
  self.postMessage(error.code ?? "unknown");
}
`,
};
const modules = new Map<string, Blob>();
for (const [name, text] of Object.entries(entries)) {
  const entry = join(artifacts, name + ".ts");
  await writeFile(entry, text);
  const build = await Bun.build({ entrypoints: [entry], target: "browser" });
  assert.equal(build.success, true, build.logs.join("\n"));
  modules.set("/" + name + ".js", build.outputs[0]!);
}
let blocked = "";
const failures: string[] = [];
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(request) {
    const path = decodeURIComponent(new URL(request.url).pathname);
    if (path === "/") {
      const language = new URL(request.url).searchParams.get("lang") === "de" ? "de" : "en";
      return new Response(`<!doctype html><html lang="${language}"><body><script type="module" src="/page.js"></script></body></html>`, { headers: { "content-type": "text/html" } });
    }
    const script = modules.get(path);
    if (script) return new Response(script, { headers: { "content-type": "text/javascript" } });
    if (path === blocked) {
      failures.push(path);
      return new Response("Temporarily unavailable", { status: 503 });
    }
    const file = Bun.file(join(candidate, path));
    return await file.exists() ? new Response(file) : new Response(null, { status: 404 });
  },
});
const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  for (const [language, badPath, alert, button] of [
    ["en", manifestPath, "The program could not be loaded. Check the connection.", "Try again"],
    ["de", partPath, "Das Programm konnte nicht geladen werden. Bitte die Verbindung prüfen.", "Erneut versuchen"],
  ] as const) {
    const context = await browser.newContext();
    try {
      const page = await context.newPage();
      blocked = badPath;
      failures.length = 0;
      await page.goto(new URL("/?lang=" + language, server.url).href);
      const notice = page.locator('[data-semio="packed-load"]');
      const retry = notice.getByRole("button", { name: button });
      await retry.waitFor({ timeout: 10000 });
      assert.equal(await notice.getByRole("alert").innerText(), alert);
      assert.ok(failures.length > 0 && failures.every((path) => path === badPath));
      blocked = "";
      await retry.click();
      await page.locator('body[data-compiled="ready"]').waitFor({ state: "attached", timeout: 60000 });
      await notice.waitFor({ state: "detached" });
      console.log(JSON.stringify({ language, intercepted: badPath, failed: failures.length, compiled: core.sha256 }));
    } finally {
      await context.close();
    }
  }
} finally {
  await browser.close();
  await server.stop(true);
}
