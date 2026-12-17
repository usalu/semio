import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(import.meta.dir, "🗑️generated", `mesh-window-${dimension}-${url.port}`);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const prefix = `fem${dimension}-play-mesh`;
const { window: fixture } = JSON.parse(readFileSync(join(root, "✏️s", "🔌️plugins", "🏗️fem", "🧪️tests", "🎚️config", "mesh-override-window.json"), "utf8"));
const selector = (suffix: string) => `[id$="/${prefix}.${suffix}"], [id="${prefix}.${suffix}"]`;
const index = () => ctx.page.locator(selector("sizes.index"));
const rows = () => ctx.page.locator(`[id*="${prefix}.size."][role="treeitem"]`);
const steps: string[] = [];
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receipt);
  const data = await response.json() as { wasmSha256?: string };
  if (!response.ok || !data.wasmSha256 || !/^[0-9a-f]{64}$/.test(data.wasmSha256)) throw Error("Missing component receipt");
  return data.wasmSha256;
}
const wasmSha256 = await digest();
async function mesh() {
  await ctx.panel("Settings", true);
  const tab = ctx.page.getByRole("tab", { name: "Mesh", exact: true });
  if (await tab.getAttribute("aria-selected") !== "true") await tab.click();
}
async function scroll(direction: number) {
  const point = await index().evaluate((header) => {
    for (let node = header.parentElement; node; node = node.parentElement) {
      if (!/auto|scroll/.test(getComputedStyle(node).overflowY) || node.scrollHeight <= node.clientHeight) continue;
      const box = node.getBoundingClientRect();
      return { x: box.left + box.width / 2, y: (Math.max(0, box.top) + Math.min(window.innerHeight, box.bottom)) / 2 };
    }
    return null;
  });
  if (!point) throw Error("Mesh viewport has no scroll container");
  await ctx.page.mouse.move(point.x, point.y);
  await ctx.page.mouse.wheel(0, direction * 500);
  await ctx.page.waitForTimeout(500);
}
async function seek(id: string) {
  for (let pass = 0; pass < 60; pass++) {
    if (await ctx.page.locator(`[id="${id}"]`).isVisible().catch(() => false)) return;
    await scroll(1);
  }
  throw Error(`Unable to reach ${id} by scrolling`);
}
async function expand(id: string) {
  const row = ctx.page.locator(`[id="${id}"]`);
  if (await row.getAttribute("aria-expanded") === "false") await row.click();
  const control = ctx.page.locator(`[id="${id}.x.control"]`);
  await control.waitFor({ state: "visible", timeout: 15000 });
  return control;
}
try {
  await ctx.init();
  await ctx.boot(90000);
  await mesh();
  const add = ctx.page.getByRole("textbox", { name: "Add Point Size", exact: true });
  for (let i = 0; i < fixture.count; i++) {
    const point = dimension === "2d" ? [10 + i / 100, 2.8] : [10 + i / 100, 1, 0.2];
    await add.fill(JSON.stringify(point));
    await add.press("Tab");
    await ctx.page.waitForTimeout(500);
  }
  await index().waitFor({ state: "visible", timeout: 20000 });
  await index().scrollIntoViewIfNeeded();
  const initial = await rows().evaluateAll(nodes => nodes.map(node => node.id));
  if (!initial.length || initial.length >= fixture.count) throw Error(`Expected a bounded first window, got ${initial.length} rows`);
  let late = "";
  for (let pass = 0; pass < 60; pass++) {
    await scroll(1);
    const visible = await rows().evaluateAll(nodes => nodes.map(node => node.id));
    late = visible.find(id => !initial.includes(id)) ?? "";
    if (late) break;
  }
  if (!late) throw Error("Scrolling never reached a row beyond the initial window");
  const input = await expand(late);
  await input.fill("10.875");
  await input.press("Enter");
  if (await ctx.until(async () => Number(await input.inputValue()) === 10.875, 15000, 120) < 0) throw Error("Late row edit did not commit");
  await ctx.panel("Settings", false);
  await mesh();
  await seek(late);
  const restored = await expand(late);
  if (Number(await restored.inputValue()) !== 10.875) throw Error("Late row edit did not survive reopening Settings");
  await ctx.page.locator(`[id="${late}.remove"]`).click();
  if (await ctx.until(async () => !(await ctx.page.locator(`[id="${late}"]`).count()), 15000, 120) < 0) throw Error("Late row was not removed");
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: "Undo", exact: true }).first().click();
  await mesh();
  await seek(late);
  if (Number(await (await expand(late)).inputValue()) !== 10.875) throw Error("Undo did not restore the exact edited row");
  const faults = ctx.consoleSince(0);
  if (faults.fatal || faults.first.some((message: string) => /retained surface render fault/i.test(message)) || await ctx.stallBand()) throw Error(`Retained surface fault: ${JSON.stringify(faults)}`);
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  steps.push(`windowed ${dimension} overrides, edited and restored ${late}`);
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
  console.log(`PASS ${dimension}: ${steps.join(" · ")}`);
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("mesh-window-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
