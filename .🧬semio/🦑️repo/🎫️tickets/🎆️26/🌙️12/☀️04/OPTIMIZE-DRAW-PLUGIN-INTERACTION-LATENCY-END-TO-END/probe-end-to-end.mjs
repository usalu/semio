/** ⏱️ End-to-end draw interaction latency: Add Ellipse/Rectangle/Polygon, fill colour change, rectangle pointer draw; N runs each, median and p90, console errors. */
import { createRequire } from "node:module";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { writeFileSync } from "node:fs";
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const origin = process.env.PROBE_ORIGIN ?? "http://127.0.0.1:6064", runs = Number(process.env.PROBE_RUNS ?? 5), out = process.env.PROBE_OUT;
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 } })).newPage();
const errors = [];
page.on("pageerror", error => errors.push("pageerror " + String(error).slice(0, 300)));
page.on("console", message => { if (message.type() === "error") errors.push(message.text().slice(0, 300)); });
await page.routeWebSocket(address => address.searchParams.has("token"), () => undefined);
await page.goto(`${origin}/?plugin=draw`);
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady, undefined, { timeout: 180000 });
await page.waitForTimeout(8000);
await page.getByText("Artifact", { exact: true }).first().click();
await page.waitForTimeout(3000);
const clip = { x: 310, y: 85, width: 980, height: 820 };
const hash = async () => createHash("sha256").update(await page.screenshot({ clip })).digest("hex").slice(0, 10);
const rows = () => page.locator('[role="treeitem"][id*="drawing-play-layers.shape."]').count();
const field = key => page.locator(`[data-ui-node-key="drawing-inspector.${key}.input"]`);
const results = {};
const record = (name, kind, value) => ((results[name] ??= {})[kind] ??= []).push(value);
const waitFor = async (start, before, count, name, wantRow = true) => {
  let row = null, canvas = null;
  while (performance.now() - start < 60000 && (row === null && wantRow || canvas === null)) {
    if (wantRow && row === null && await rows() > count) row = Math.round(performance.now() - start);
    if (canvas === null && await hash() !== before) canvas = Math.round(performance.now() - start);
    await page.waitForTimeout(20);
  }
  if (wantRow) record(name, "row", row);
  record(name, "canvas", canvas);
  console.log(name, "row", row, "canvas", canvas);
};
for (const name of ["Add Ellipse", "Add Rectangle", "Add Polygon"]) {
  for (let run = 0; run < runs; run++) {
    const before = await hash(), count = await rows(), start = performance.now();
    await page.getByText(name, { exact: true }).first().click();
    await waitFor(start, before, count, name);
    await page.waitForTimeout(3000);
  }
}
const treeRows = page.locator('[role="treeitem"][id*="drawing-play-layers.shape."]');
const colors = ["#112233", "#cc3322", "#22aa44", "#3344dd", "#ddaa00", "#aa22aa"];
await treeRows.last().click();
await page.waitForTimeout(3000);
for (let run = 0; run < runs; run++) {
  const color = colors[run % colors.length], before = await hash();
  const input = field("fillColor"), start = performance.now();
  await input.fill(color);
  await input.press("Enter");
  await waitFor(start, before, 0, "Fill colour change", false);
  await page.waitForTimeout(3000);
}
const unfold = page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first();
const tool = page.locator('[id="shapeRect"]').first();
if (!(await tool.isVisible().catch(() => false))) {
  await unfold.click({ timeout: 15000 }).catch(() => {});
  for (const g of ["Drawing", "Select", "Combine", "View"]) { if (await tool.isVisible().catch(() => false)) break; await page.locator(`[id^="ui.utilities."][id$=".group.group:${g}"]`).first().click({ timeout: 3000 }).catch(() => {}); await page.waitForTimeout(300); }
}
await tool.click({ timeout: 15000 });
await page.waitForTimeout(1000);
const box = await page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first().boundingBox();
for (let run = 0; run < runs; run++) {
  const before = await hash(), count = await rows();
  const x0 = box.x + box.width * (0.1 + 0.05 * run), y0 = box.y + box.height * 0.1, x1 = x0 + box.width * 0.12, y1 = y0 + box.height * 0.15;
  await page.mouse.move(x0, y0);
  const down = performance.now();
  await page.mouse.down();
  await page.mouse.move(x1, y1, { steps: 10 });
  await page.mouse.up();
  const up = performance.now();
  await waitFor(up, before, count, "Rectangle pointer draw (from pointer up)");
  const last = results["Rectangle pointer draw (from pointer up)"];
  record("Rectangle pointer draw (from pointer down)", "total", Math.round(up - down) + (last.canvas.at(-1) ?? 0));
  await page.waitForTimeout(3000);
}
const stats = values => { const sorted = values.filter(v => v !== null).sort((a, b) => a - b); return sorted.length ? { n: sorted.length, nulls: values.length - sorted.length, median: sorted[sorted.length >> 1], p90: sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * 0.9) - 1)], all: values } : { n: 0, all: values }; };
const summary = Object.fromEntries(Object.entries(results).map(([name, kinds]) => [name, Object.fromEntries(Object.entries(kinds).map(([kind, values]) => [kind, stats(values)]))]));
console.log(JSON.stringify(summary, null, 1));
console.log("errors", errors.length, JSON.stringify([...new Set(errors)].slice(0, 20)));
if (out) writeFileSync(out, JSON.stringify({ summary, errors }, null, 1));
await browser.close();
