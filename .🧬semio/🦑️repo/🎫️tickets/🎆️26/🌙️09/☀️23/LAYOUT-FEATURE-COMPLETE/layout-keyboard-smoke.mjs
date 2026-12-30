/** ⌨️ Verifies Layout frame selection through physical keyboard events in the browser host. */
import assert from "node:assert/strict";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { fileURLToPath } from "node:url";

const site = process.argv[2] ?? "http://127.0.0.1:6179/?plugin=layout&example=demo";
const react = process.argv.includes("--renderer=react");
const workspace = fileURLToPath(new URL("../../../../../../..", import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(workspace).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({
  channel: "chromium",
  headless: true,
  ...(react ? {} : { args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] }),
});

try {
  const page = await browser.newPage({ viewport: { width: 1900, height: 1200 }, locale: "en-US" });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const response = await page.goto(site, { waitUntil: "domcontentloaded" });
  assert.equal(response?.status(), 200);
  const a11y = page.locator("[data-semio-wgpu-accessibility]");
  const tab = react
    ? page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-blueprint"][data-active="true"]').getByRole("tab")
    : a11y.locator('[role="tab"][data-node-key^="dock.tab."][data-node-key*="blueprint" i][aria-selected="true"]');
  await tab.waitFor({ state: "attached", timeout: 180000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"), "layout");
  const artifact = react
    ? page.locator('[data-slot="panel"][data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible')
    : a11y.locator('[data-window="framework.panel.artifact"]');
  const prefix = react ? "panel:framework.panel.artifact/" : "";
  const keyAttribute = react ? "id" : "data-node-key";
  const row = key => artifact.locator(`[role="treeitem"][${keyAttribute}=${JSON.stringify(prefix + key)}]:not([aria-hidden="true"])`);
  const activate = async locator => {
    if (react) {
      await locator.click();
      return;
    }
    await locator.focus();
    assert.ok(await locator.evaluate(element => element.ownerDocument.activeElement === element));
    await locator.press("Enter");
  };
  if (await row("layout-document.page.page-1").count() === 0) {
    await activate(react
      ? page.locator('[data-tab-id="framework.panel.artifact"]:visible')
      : a11y.locator('[data-node-key="framework.panel.artifact"]'));
  }
  if (!react) await activate(row("layout-document.page.page-1"));
  await activate(row("frame-1"));
  const selection = async id => {
    await row(id).and(artifact.locator('[aria-selected="true"]')).waitFor({ state: "attached" });
    const selected = artifact.locator(`[role="treeitem"][${keyAttribute}^=${JSON.stringify(prefix + "frame-")}][aria-selected="true"]`);
    const values = await selected.evaluateAll((nodes, attribute) => nodes.map(node => node.getAttribute(attribute)), keyAttribute);
    assert.deepEqual(values, [prefix + id]);
  };
  await selection("frame-1");
  if (react) await tab.first().focus();
  else await activate(tab.first());
  const modifier = process.platform === "darwin" ? "Meta" : "Control";
  for (const [direction, id] of [
    ["ArrowDown", "frame-text-1"],
    ["ArrowDown", "frame-image-1"],
    ["ArrowDown", "frame-1"],
    ["ArrowUp", "frame-image-1"],
    ["ArrowUp", "frame-text-1"],
    ["ArrowUp", "frame-1"],
  ]) {
    await page.keyboard.press(`${modifier}+${direction}`);
    await selection(id);
  }
  assert.deepEqual(errors, []);
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  console.log("Layout keyboard navigation verified in both directions, including wraparound.");
} finally {
  await browser.close();
}
