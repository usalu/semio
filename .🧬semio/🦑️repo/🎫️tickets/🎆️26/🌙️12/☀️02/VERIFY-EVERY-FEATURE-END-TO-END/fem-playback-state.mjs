import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const ports = process.argv.slice(2).map(Number);
assert.ok(ports.length === 0 || (ports.length === 2 && ports.every(port => Number.isInteger(port) && port > 0 && port <= 65535)));
const browser = await chromium.launch();
try {
  for (const [index, appKey] of ["2d", "3d"].entries()) {
    const port = ports[index];
    const url = port === undefined ? APPS[appKey].url : `http://127.0.0.1:${port}/?plugin=fem${appKey}&role=editor`;
    const app = { ...APPS[appKey], url };
    const out = fileURLToPath(new URL(`./🗑️generated/fem-playback-state-${appKey}${port === undefined ? "" : "-" + port}`, import.meta.url));
    const ctx = new Ctx(app, browser, { out, shots: out });
    await ctx.init();
    try {
      await ctx.boot(180000);
      await ctx.panel("Results", true);
      const button = ctx.page.getByRole("button", { name: "Play", exact: true })
        .and(ctx.page.locator('[id$="-play-results.transport.play"]'));
      await button.waitFor({ timeout: 15000 });
      assert.equal(await button.getAttribute("aria-pressed"), "false", `${appKey} idle state`);
      await button.click();
      assert.ok(await ctx.until(async () => await button.getAttribute("aria-pressed") === "true", 15000) >= 0, `${appKey} pressed state`);
      await button.click();
      assert.ok(await ctx.until(async () => await button.getAttribute("aria-pressed") === "false", 15000) >= 0, `${appKey} resumed idle state`);
      assert.equal(ctx.consoleSince(0).fatal, 0, `${appKey} fatal browser errors`);
      console.log(`${appKey}: Play exposed aria-pressed false → true → false`);
    } finally {
      await ctx.context.close();
    }
  }
} finally {
  await browser.close();
}
