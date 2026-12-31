/** 💾️ Checks the Draw browser file adapter against Chromium's trusted click activation. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { join } from "node:path";

const workspace = process.cwd();
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📄️files/🟦️.ts";
const pickerSource = await readFile(join(workspace, file), "utf8");
const browserSource = new Bun.Transpiler({ loader: "ts" }).transformSync(pickerSource);
const html = `<!doctype html><meta charset="utf-8"><title>Draw save activation</title><button>Save</button>
<script type="module">
import { savePreparedBrowserFileV1, saveBrowserFileV1 } from "/adapter.js";
const kind = { description: "Draw file", mime: "application/vnd.semio.archive", extension: ".draw" };
const fixture = "Draw write payload [activation test]";
const trace = [];
const sample = name => trace.push({ name, active: navigator.userActivation.isActive });
const host = { document, async showSaveFilePicker(options) {
  sample("picker");
  trace.push({ name: "suggested", value: options.suggestedName });
  if (!navigator.userActivation.isActive) throw new DOMException("The picker requires a transient activation", "SecurityError");
  return { async createWritable() {
    sample("writable");
    return { async write(blob) {
      trace.push({ name: "bytes", value: await blob.text() });
    }, async close() { sample("close"); }, async abort() { sample("abort"); } };
  }};
}};
const prepare = async () => {
  sample("prepare");
  await new Promise(resolve => {
    const timer = setInterval(() => {
      if (navigator.userActivation.isActive) return;
      clearInterval(timer);
      resolve();
    }, 40);
  });
  sample("ready");
  return new TextEncoder().encode(fixture);
};
document.querySelector("button").addEventListener("click", async event => {
  trace.push({ name: "click", active: navigator.userActivation.isActive, trusted: event.isTrusted });
  try {
    const mode = new URL(location.href).searchParams.get("mode");
    const result = mode === "early"
      ? await savePreparedBrowserFileV1(host, "drawing", prepare, kind, undefined, () => sample("willWrite"))
      : await saveBrowserFileV1(host, "drawing", await prepare(), kind);
    console.log("DRAW_SAVE_ACTIVATION " + JSON.stringify({ result, trace }));
  } catch (error) {
    console.log("DRAW_SAVE_ACTIVATION " + JSON.stringify({ error: String(error), trace }));
  }
}, { once: true });
</script>`;
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const url = new URL(request.url);
    if (url.pathname === "/") return new Response(html, { headers: { "Content-Type": "text/html" } });
    if (url.pathname === "/adapter.js") return new Response(browserSource, { headers: { "Content-Type": "text/javascript" } });
    return new Response(null, { status: 404 });
  },
});
process.env.PLAYWRIGHT_BROWSERS_PATH = join(workspace, ".🧬semio", "🦑️repo", "⚡️cache", "tools", "ms-playwright");
const { chromium } = await import("playwright");
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const downloadsPath = await mkdtemp(join(generated, "save-"));
let browser;
try {
  browser = await chromium.launch({ headless: true, downloadsPath, args: ["--disable-gpu"] });
  for (const mode of ["early", "late"]) {
    const context = await browser.newContext({ acceptDownloads: true });
    try {
      const page = await context.newPage();
      await page.goto(new URL("?mode=" + mode, server.url).href);
      const save = page.getByRole("button", { name: "Save" });
      const download = mode === "late" ? page.waitForEvent("download", { timeout: 20000 }) : null;
      const outcome = page.waitForEvent("console", {
        predicate: message => message.text().startsWith("DRAW_SAVE_ACTIVATION "),
        timeout: 20000,
      });
      await save.click();
      const { result, trace, error } = JSON.parse((await outcome).text().slice("DRAW_SAVE_ACTIVATION ".length));
      assert.equal(error, undefined);
      assert(result);
      const byName = name => trace.find(step => step.name === name);
      assert.deepEqual(byName("click"), { name: "click", active: true, trusted: true });
      assert.equal(byName("suggested").value, "drawing.draw");
      assert.equal(byName("ready").active, false);
      if (mode === "early") {
        assert.deepEqual(trace.map(step => step.name), ["click", "picker", "suggested", "prepare", "ready", "willWrite", "writable", "bytes", "close"]);
        assert.equal(byName("picker").active, true);
        assert.equal(byName("writable").active, false);
        assert.equal(byName("bytes").value, "Draw write payload [activation test]");
      } else {
        assert.deepEqual(trace.map(step => step.name), ["click", "prepare", "ready", "picker", "suggested"]);
        assert.equal(byName("picker").active, false);
        const fallback = await download;
        assert.equal(fallback.suggestedFilename(), "drawing.draw");
        assert.equal(await readFile(await fallback.path(), "utf8"), "Draw write payload [activation test]");
      }
      console.log(mode, JSON.stringify(trace));
    } finally {
      await context.close();
    }
  }
  console.log("Chromium", browser.version());
} finally {
  await browser?.close();
  server.stop(true);
  await rm(downloadsPath, { recursive: true, force: true });
}
