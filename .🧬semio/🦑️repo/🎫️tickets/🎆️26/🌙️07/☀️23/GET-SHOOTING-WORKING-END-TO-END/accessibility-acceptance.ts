import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import type { AxeResults } from "axe-core";
import { type Page } from "playwright";

const [url] = process.argv.slice(2);
assert(url, "Expected the local Pages URL");
const axe = createRequire(import.meta.url).resolve("axe-core/axe.min.js");
const browser = await launchBrowserV1({
  headless: true,
  executablePath: process.env.CHROME_PATH,
  args: ["--enable-unsafe-swiftshader"],
});
const tags = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];
let violationCount = 0;

async function audit(page: Page, state: string) {
  const result = await page.evaluate(async (rules): Promise<AxeResults> => {
    const axe = (window as Window & { axe?: typeof import("axe-core") }).axe;
    if (!axe) throw new Error("Accessibility engine failed to load");
    return axe.run(document, { runOnly: { type: "tag", values: rules } });
  }, tags);
  assert(result.passes.length > 0, `No rules evaluated in ${state}`);
  violationCount += result.violations.length;
  console.log(JSON.stringify({
    state,
    passes: result.passes.length,
    incomplete: result.incomplete.map(rule => ({
      rule: rule.id, nodes: rule.nodes.length,
      targets: rule.nodes.slice(0, 8).map(node => ({ target: node.target, reason: node.failureSummary })),
    })),
    violations: result.violations.map(rule => ({
      rule: rule.id, impact: rule.impact,
      nodes: rule.nodes.map(node => ({ target: node.target, html: node.html.slice(0, 360), failure: node.failureSummary })),
    })),
  }));
}

async function verifyFileMenuKeyboard(page: Page) {
  const file = page.getByRole("menu", { name: /^(File|Actions)$/ });
  await file.waitFor({ state: "visible" });
  const commands = await file.getByRole("menuitem").evaluateAll(rows => rows
    .filter(row => row.getAttribute("aria-disabled") !== "true" && row.id !== "")
    .map(row => row.id));
  assert(commands.length > 1, "Expected two enabled File commands");
  if (!await file.evaluate(element => element.contains(document.activeElement))) {
    await page.keyboard.press("ArrowRight");
  }
  for (const [key, command] of [["Home", commands[0]!], ["End", commands.at(-1)!]] as const) {
    await page.keyboard.press(key);
    await page.waitForFunction(id => {
      const active = document.activeElement;
      if (!active || active.id !== id) return false;
      const menu = active.closest("[data-context-menu-scroll]");
      if (!menu) return false;
      const row = active.getBoundingClientRect();
      const scrollport = menu.getBoundingClientRect();
      return row.top >= scrollport.top - 1 && row.bottom <= scrollport.bottom + 1;
    }, command, { timeout: 5000 }).catch(async cause => {
      const position = await file.evaluate(element => ({
        active: document.activeElement?.id,
        rows: [...element.querySelectorAll("[role='menuitem']")].map(row => row.id),
        scrollTop: element.scrollTop,
        scrollHeight: element.scrollHeight,
        clientHeight: element.clientHeight,
      }));
      throw new Error(`${key} did not reveal ${command}: ${JSON.stringify(position)}`, { cause });
    });
  }
  console.log(JSON.stringify({ state: "mobile File menu", keyboardCommands: commands.length, homeEndReveal: true }));
}

async function verifyPlaygroundSelect(page: Page) {
  const select = page.locator("[id='playground.navbar.fixture']");
  if (!await select.isVisible()) return;
  await select.press("Space");
  await page.waitForFunction(() => {
    const trigger = document.getElementById("playground.navbar.fixture");
    const controlled = trigger?.getAttribute("aria-controls");
    return trigger?.getAttribute("aria-expanded") === "true" && !!controlled
      && document.getElementById(controlled)?.getAttribute("role") === "listbox";
  }, undefined, { timeout: 5000 });
  await page.keyboard.press("Escape");
  await page.waitForFunction(() => document.getElementById("playground.navbar.fixture")?.getAttribute("aria-expanded") === "false", undefined, { timeout: 5000 });
  console.log(JSON.stringify({ state: "desktop", selectControlsVisiblePopup: true }));
}

try {
  for (const mobile of [false, true]) {
    const state = mobile ? "mobile" : "desktop";
    const page = await browser.newPage({
      viewport: mobile ? { width: 390, height: 844 } : { width: 1440, height: 900 },
      isMobile: mobile, hasTouch: mobile, locale: "en-US",
    });
    try {
      const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
      assert(response?.ok(), `Pages returned HTTP ${response?.status()}`);
      await page.locator('[data-semio-save-state="saved"]').first().waitFor({ state: "attached", timeout: 120000 });
      if (mobile) {
        const drawing = page.getByRole("tab", { name: "Drawing", exact: true });
        await drawing.waitFor({ timeout: 30000 });
        if (await drawing.getAttribute("aria-selected") !== "true") await drawing.tap({ timeout: 30000 });
      }
      await page.waitForFunction(async () => {
        const visible = (element: Element) => element.getClientRects().length > 0 && getComputedStyle(element).visibility === "visible";
        const image = [...document.querySelectorAll<HTMLImageElement>(".semio-icon-render-host img")].find(visible);
        if (!image?.complete || !image.naturalWidth || ![...document.querySelectorAll("[data-drawing-controls]")].some(visible)) return false;
        try { await image.decode(); } catch { return false; }
        return image.isConnected && visible(image);
      }, undefined, { timeout: 120000 });
      await page.addScriptTag({ path: axe });
      await audit(page, state);
      if (!mobile) await verifyPlaygroundSelect(page);
      if (mobile) {
        await page.getByRole("button", { name: "Menu", exact: true }).tap();
        await page.getByRole("menuitem", { name: /^(File|Actions)$/ }).first().tap();
      } else {
        await page.getByRole("menuitem", { name: "File", exact: true }).click();
      }
      await page.getByRole("menuitem", { name: "Export Active Shot", exact: true }).waitFor();
      await audit(page, `${state} File menu`);
      if (mobile) await verifyFileMenuKeyboard(page);
    } finally {
      await page.close();
    }
  }
  assert.equal(violationCount, 0, "Automated WCAG checks found violations");
} finally {
  await browser.close();
}
