import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";

const route = process.argv[2] ?? "tool";
assert.ok(route === "tool" || route === "palette");
const browser = await chromium.launch(chromiumWebGpu);
const context = await browser.newContext({ locale: "en-US" });
const page = await context.newPage();
const output = new URL(`./🗑️generated/wfc-browser-inspect-${route}.json`, import.meta.url);
const samples = [];
const errors = [];
page.on("pageerror", error => errors.push(error.message));
page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
const tab = page.locator('[data-tab-id="framework.panel.toolRun"]').filter({ visible: true }).first();
const selected = async () => (await tab.getAttribute("aria-selected")) === "true" || (await tab.getAttribute("aria-pressed")) === "true";
const observe = label => page.evaluate(label => ({
  label,
  toolTabs: Array.from(document.querySelectorAll('[data-tab-id="framework.panel.toolRun"]'), element => ({
    id: element.id, selected: element.getAttribute("aria-selected"), pressed: element.getAttribute("aria-pressed"), expanded: element.getAttribute("aria-expanded"),
  })),
  toolNodes: Array.from(document.querySelectorAll('[data-ui-node-key^="framework.toolRun."], [id*="framework.panel.toolRun"][data-slot="panel"]'), element => ({
    key: element.getAttribute("data-ui-node-key") ?? element.id, text: element.textContent?.trim().slice(0, 100), shown: element.getClientRects().length > 0,
  })),
  tasks: Array.from(document.querySelectorAll("[data-semio-task-manager-task]"), element => ({
    id: element.getAttribute("data-semio-task-manager-task"), state: element.getAttribute("data-semio-task-manager-state"), text: element.textContent?.trim().slice(0, 120),
  })),
  world: Array.from(document.querySelectorAll('.semio-world-3d-host'), element => ({
    id: element.getAttribute("data-surface-id"), status: element.getAttribute("data-status-json"), instances: JSON.parse(element.getAttribute("data-instances-json") ?? "[]").map(instance => instance.label),
  })),
}), label);
try {
  await page.goto("http://127.0.0.1:6123/?example=two-room-corridor&role=editor", { waitUntil: "domcontentloaded" });
  const preview = page.getByRole("tabpanel", { name: "Preview", exact: true }).filter({ visible: true }).first();
  const intro = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
  await preview.or(intro).first().waitFor({ timeout: 180000 });
  if (await intro.isVisible()) await intro.click();
  samples.push(await observe("mounted"));
  if (route === "tool") {
    const fill = page.locator('[id="tool.fill"]').filter({ visible: true }).first();
    if (!(await fill.isVisible())) await page.locator('[id="framework.category.tool"]').filter({ visible: true }).first().click();
    if ((await fill.getAttribute("aria-selected")) !== "true" && (await fill.getAttribute("aria-pressed")) !== "true") await fill.click();
    if (!(await selected())) await tab.click();
    samples.push(await observe("armed"));
    const start = page.locator('[data-ui-node-key="framework.toolRun.ready.toolRunStart"]').filter({ visible: true }).first();
    if (await start.isVisible()) await start.click();
    else await page.keyboard.press(process.platform === "darwin" ? "Meta+Enter" : "Control+Enter");
  } else {
    await preview.getByRole("button", { name: /^Actions/u }).first().click();
    await preview.getByRole("button", { name: "Solve", exact: true }).first().click();
    if (!(await selected())) await tab.click();
  }
  samples.push(await observe("started"));
  const tasks = page.locator('[id="os.task-manager"]').filter({ visible: true }).first();
  if (await tasks.isVisible()) await tasks.click();
  for (let cycle = 0; cycle < 4; cycle++) {
    await page.waitForTimeout(3000);
    samples.push(await observe(`after-${3 * (cycle + 1)}s`));
  }
} finally {
  await writeFile(output, JSON.stringify({ route, samples, errors }, null, 2));
  await browser.close();
}
