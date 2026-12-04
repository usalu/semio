import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [dimension, portOverride] = process.argv.slice(2);
assert.ok(dimension === "2d" || dimension === "3d");
const app = APPS[dimension];
const port = portOverride === undefined ? (dimension === "2d" ? 6248 : 6249) : Number(portOverride);
assert.ok(Number.isInteger(port) && port > 0 && port <= 65535);
const url = `http://127.0.0.1:${port}/?plugin=fem${dimension}&role=editor`;
const out = fileURLToPath(new URL(`./🗑️generated/fem-responsive-${dimension}${portOverride === undefined ? "" : "-" + port}/`, import.meta.url));
const desktop = { width: 1600, height: 1000 };
const phone = { width: 390, height: 844 };
const tablet = { width: 820, height: 1180 };
const browser = await chromium.launch();

try {
  const ctx = new Ctx({ ...app, url }, browser, { out, shots: out });
  ctx.context = await browser.newContext({ viewport: desktop, hasTouch: true, locale: "en-US" });
  const page = ctx.page = await ctx.context.newPage();
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const bootMs = await ctx.boot();
  const desktopCaption = await ctx.caption();
  assert.match(desktopCaption, app.bootCaption);

  const snapshot = () => page.evaluate(() => {
    const bounds = node => {
      if (!node) return null;
      const { x, y, width, height } = node.getBoundingClientRect();
      return { x, y, width, height, inert: node.inert === true };
    };
    return {
      viewport: [innerWidth, innerHeight],
      pageWidth: document.documentElement.scrollWidth,
      layout: bounds(document.querySelector('[data-slot="layout"]')),
      desktopColumn: bounds(document.querySelector('[data-slot="layout-canvas-column"]')),
      canvas: bounds(document.querySelector('[data-slot="layout-canvas-bleed"]')),
      mobilePanel: bounds(document.querySelector('[data-panel="mobilePanel"]')),
    };
  });

  const desktopColumn = page.locator('[data-slot="layout-canvas-column"]').first();
  const mobilePanel = page.locator('[data-panel="mobilePanel"]');
  await desktopColumn.waitFor({ state: "visible", timeout: 20000 });
  await page.setViewportSize(phone);
  await desktopColumn.waitFor({ state: "detached", timeout: 20000 });
  const phoneInitial = await snapshot();
  console.log(JSON.stringify({ dimension, bootMs, phase: "phone", phoneInitial }));

  const panelToggle = page.locator('[id="ui.mobilePanel.toggle"]');
  await page.evaluate(() => {
    const trace = [];
    window.__femPanelTrace = trace;
    const sample = () => {
      const toggle = document.getElementById("ui.mobilePanel.toggle");
      const panel = document.querySelector('[data-panel="mobilePanel"]');
      return [toggle?.getAttribute("aria-pressed"), panel?.getAttribute("data-active-tab-id")];
    };
    let last = JSON.stringify(sample());
    const observer = new MutationObserver(() => {
      const next = JSON.stringify(sample());
      if (next !== last) trace.push({ at: Math.round(performance.now()), state: JSON.parse(next) });
      last = next;
    });
    observer.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["aria-pressed", "data-active-tab-id"] });
    for (const name of ["pointerdown", "pointerup", "click"]) {
      document.addEventListener(name, event => {
        const element = event.target;
        const control = element?.closest('button,[role="option"],[role="tab"]');
        trace.push({ at: Math.round(performance.now()), name, id: control?.id, label: control?.getAttribute("aria-label") ?? control?.textContent?.trim().slice(0, 40), point: [event.clientX, event.clientY], state: sample() });
      }, true);
    }
  });
  await panelToggle.tap({ timeout: 20000 });
  await mobilePanel.waitFor({ state: "visible", timeout: 15000 });
  assert.equal(await panelToggle.getAttribute("aria-pressed"), "true");
  const settings = mobilePanel.getByRole("button", { name: "Settings", exact: true }).first();
  await settings.tap({ timeout: 15000 });
  const language = mobilePanel.getByRole("combobox", { name: "Language", exact: true }).first();
  await language.waitFor({ state: "visible", timeout: 15000 });
  const phoneOpen = await snapshot();
  console.log(JSON.stringify({ dimension, phase: "phone-settings", phoneOpen }));
  assert.ok(phoneOpen.mobilePanel.width <= phone.width + 1);
  assert.ok(phoneOpen.mobilePanel.width >= phone.width - 1);
  assert.ok(phoneOpen.canvas.inert, "the covered Model is excluded from interaction");

  await language.tap({ timeout: 15000 });
  await page.getByRole("option", { name: /Deutsch/ }).tap({ timeout: 15000 });
  const germanSettings = page.getByRole("button", { name: "Einstellungen", exact: true }).first();
  const germanLanguage = page.getByRole("combobox", { name: "Sprache", exact: true }).first();
  await germanLanguage.waitFor({ state: "visible", timeout: 20000 });
  await germanLanguage.tap({ timeout: 15000 });
  await page.getByRole("option", { name: /English/ }).tap({ timeout: 15000 });
  await language.waitFor({ state: "visible", timeout: 20000 });
  assert.equal(await germanSettings.count(), 0);

  const hit = await panelToggle.evaluate(node => {
    const bounds = node.getBoundingClientRect();
    const x = bounds.x + bounds.width / 2;
    const y = bounds.y + bounds.height / 2;
    const stack = document.elementsFromPoint(x, y).slice(0, 10).map(element =>
      [element.id, element.getAttribute("data-slot"), getComputedStyle(element).zIndex, element.getBoundingClientRect().toJSON()]);
    return { bounds: bounds.toJSON(), body: document.body.getBoundingClientRect().toJSON(), viewport: [visualViewport.width, visualViewport.height, visualViewport.offsetLeft, visualViewport.offsetTop, visualViewport.scale], stack };
  });
  console.log(JSON.stringify({ dimension, phase: "panel-toggle-hit", hit }));
  try {
    await panelToggle.tap({ timeout: 15000 });
    await mobilePanel.waitFor({ state: "detached", timeout: 15000 });
  } finally {
    console.log(JSON.stringify({ dimension, phase: "panel-toggle-trace", trace: await page.evaluate(() => window.__femPanelTrace) }));
  }
  assert.equal(await panelToggle.getAttribute("aria-pressed"), "false");
  const phoneClosed = await snapshot();
  assert.equal(phoneClosed.canvas.inert, false);
  assert.equal(phoneClosed.pageWidth, phone.width);

  await page.setViewportSize(tablet);
  await desktopColumn.waitFor({ state: "visible", timeout: 20000 });
  await page.locator(`[aria-label="${app.viewLabel}"]`).first().waitFor({ state: "visible", timeout: 20000 });
  const tabletSnapshot = await snapshot();
  assert.equal(tabletSnapshot.pageWidth, tablet.width);
  assert.ok(tabletSnapshot.canvas.width >= tablet.width - 1);
  assert.equal(tabletSnapshot.mobilePanel, null);

  await page.setViewportSize(desktop);
  await desktopColumn.waitFor({ state: "visible", timeout: 20000 });
  const recoveredMs = await ctx.solved(45000);
  assert.ok(recoveredMs >= 0);
  assert.equal(await ctx.caption(), desktopCaption);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ dimension, phase: "complete", desktopCaption, phoneClosed, tabletSnapshot, desktopRestored: await snapshot(), errors }));
} finally {
  await browser.close();
}
