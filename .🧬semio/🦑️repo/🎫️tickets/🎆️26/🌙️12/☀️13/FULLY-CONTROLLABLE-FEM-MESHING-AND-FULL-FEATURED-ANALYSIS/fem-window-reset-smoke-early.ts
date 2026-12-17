import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if (!address || !["2d", "3d"].includes(dimension)) throw Error("Pass the dimension and isolated candidate URL");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || Number(url.port) < 6130) throw Error("Use an isolated candidate containing the window reset command");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const app = APPS[dimension];
const out = join(import.meta.dir, "🗑️generated", "window-reset-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...app, url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];

try {
  await ctx.init();
  await ctx.boot(90_000);
  await ctx.toSummary();
  const live = await ctx.refId("Load Cases", 1);
  await ctx.panel("Results", true);
  const dropdown = ctx.page.getByRole("combobox", { name: "Source", exact: true });
  const source = async () => (await dropdown.textContent({ timeout: 5000 }))?.trim();
  const baseline = await source();
  const result = await ctx.runAction("setResultDisplay", { sourceId: live }, { win: "results", verify: { post: async () => (await source()) !== baseline }, timeout: 60000 });
  if (!result.pass) throw Error(result.observed);
  const beforeModelReset = await source();
  const count = JSON.stringify(await ctx.counts());
  await ctx.panel("Results", true);
  const pose = await ctx.stable(app.modelClip);
  const clip = app.modelClip;
  const x = Math.round(clip.x + clip.width * 0.75);
  const y = clip.y + 120;
  await ctx.drag(x, y, x + 60, y + 50, { n: 8, dt: 100, button: "middle" });
  const moved = await ctx.stable(app.modelClip);
  if (moved === pose) throw Error("The Model camera did not move");
  const modelReset = await ctx.runAction("resetWindowSettings", {}, { win: "model" });
  if (!modelReset.pass) throw Error(modelReset.observed);
  await ctx.page.keyboard.press("Escape");
  if (await ctx.until(async () => (await ctx.hash(app.modelClip)) === pose, 15_000, 120) < 0) throw Error("Model reset did not restore the initial pose");
  if ((await source()) !== beforeModelReset) throw Error("Model reset changed Results");
  steps.push("Model camera restored, Results source retained");
  const reset = ctx.page.locator('[id*="fem' + dimension + '-play-results.reset"]').getByRole("button", { name: "Reset Window Settings" }).or(ctx.page.getByRole("button", { name: "Reset Window Settings", exact: true }));
  await reset.first().click();
  if (await ctx.until(async () => (await source()) === baseline, 15_000, 120) < 0) throw Error("Results source did not return to its initial setting");
  if ((await ctx.stable(app.modelClip)) !== pose) throw Error("Results reset changed the Model camera");
  if (JSON.stringify(await ctx.counts()) !== count) throw Error("Window reset changed the document roster");
  steps.push("Results source restored, Model pose and document roster retained");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, steps }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" → "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, error: String(error), steps, console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("window-reset-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
