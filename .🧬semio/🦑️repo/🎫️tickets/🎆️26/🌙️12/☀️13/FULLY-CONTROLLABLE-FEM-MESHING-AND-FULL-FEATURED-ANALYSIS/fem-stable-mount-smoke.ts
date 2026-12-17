import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const receiptPath = ["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/");
const browser = await chromium.launch();
const out = join(import.meta.dir, "🗑️generated", "stable-mount-smoke");
mkdirSync(out, { recursive: true });
const summary = [];
try {
  for (const [dimension, port] of [["2d", 6097], ["3d", 6098]]) {
    const url = "http://127.0.0.1:" + port + "/";
    const receipt = await fetch(url + receiptPath).then(response => response.json());
    const ctx = new Ctx({ ...APPS[dimension], url }, browser, { out, shots: out });
    try {
      await ctx.init();
      const fatal = new Promise((_, reject) => ctx.page.once("pageerror", reject));
      const booted = await Promise.race([ctx.boot(60_000), fatal]);
      const state = await ctx.bootState();
      if (!state.ready) throw Error(state.detail);
      summary.push({ dimension, ok: true, booted, wasmSha256: receipt.wasmSha256, state });
      console.log("PASS mounted " + dimension + " " + booted + "ms");
    } catch (error) {
      summary.push({ dimension, ok: false, error: String(error), wasmSha256: receipt.wasmSha256, console: ctx.consoleSince(0) });
      console.error("FAIL mounted " + dimension + " " + String(error));
    } finally {
      await ctx.page?.context().close().catch(() => undefined);
    }
  }
} finally {
  writeFileSync(join(out, "report.json"), JSON.stringify(summary, null, 2));
  await browser.close();
}
if (summary.some(result => !result.ok)) process.exitCode = 1;
