import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const origin = new URL(process.argv[2]);
assert.equal(origin.hostname, "127.0.0.1");
assert.equal(process.env.WFC_PREVIEW_VARIANT, "wfc3d");
const example = process.env.WFC_CANCEL_EXAMPLE ?? "two-room-corridor";
const expected = new Map([["two-room-corridor",3],["tower-stack",5]]).get(example);
assert.ok(expected);
origin.searchParams.set("example", example);
origin.searchParams.set("role", "editor");
const keyboardAbort = process.env.WFC_CANCEL_KEYBOARD === "1";
const label = process.env.WFC_BROWSER_RUN;
assert.match(label, /^[a-z0-9-]+$/u);
const output = new URL("./🗑️generated/" + label + "/", import.meta.url);

const browser = await chromium.launch();
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1280, height: 720 } });
const page = await context.newPage();
const observations = { example, navigation: [], errors: [], before: null, aborted: null, restarted: null };
page.on("pageerror", error => observations.errors.push(String(error)));
page.on("framenavigated", frame => { if (frame === page.mainFrame()) observations.navigation.push(frame.url()); });
const panel = page.getByRole("tabpanel", { name: "Preview", exact: true }).filter({ visible: true }).first();
const actions = panel.getByRole("button", { name: /^Actions/u }).first();
const solve = panel.getByRole("button", { name: "Solve", exact: true }).first();
const toolRun = page.locator('[data-tab-id="framework.panel.toolRun"]').filter({ visible: true }).first();
const status = page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').filter({ visible: true });
const abort = page.getByRole("button", { name: "Abort", exact: true }).filter({ visible: true }).first();
const world = panel.locator(".semio-world-3d-host").filter({ visible: true }).first();
async function preview() {
  const state = await world.getAttribute("data-status-json");
  const values = await world.getAttribute("data-instances-json");
  return { message: JSON.parse(state).message, instances: JSON.parse(values).length };
}
try {
  await mkdir(output, { recursive: true });
  await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90000 });
  const intro = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
  await panel.or(intro).first().waitFor({ state: "visible", timeout: 160000 });
  if (await intro.isVisible()) await intro.click();
  await toolRun.waitFor({ timeout: 15000 });
  if (await toolRun.getAttribute("data-active") !== "true") await toolRun.click({ timeout: 15000 });
  await world.waitFor({ timeout: 25000 });
  observations.before = await preview();
  assert.deepEqual(observations.before, { message: "Not solved yet.", instances: 0 });
  await page.evaluate(() => {
    const transitions = [];
    globalThis.__wfcCancelTransitions = transitions;
    const observe = () => {
      if (transitions.length >= 100) return;
      const text = [...document.querySelectorAll('[data-ui-node-key^="framework.toolRun."]')].filter(node => node.getClientRects().length > 0).filter(node => node.tagName === "BUTTON" || node.getAttribute("data-ui-node-key").endsWith(".status")).map(node => [node.getAttribute("data-ui-node-key"), node.textContent, node.disabled === true]);
      const value = JSON.stringify(text);
      if (transitions.at(-1)?.value !== value) transitions.push({ clock: Date.now(), value });
    };
    new MutationObserver(observe).observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["disabled"] });
    observe();
  });
  await actions.click({ timeout: 12000 });
  await solve.click({ timeout: 12000 });
  if (keyboardAbort) {
    const deadline = performance.now() + 8000;
    while (performance.now() < deadline) {
      const states = await status.allTextContents();
      if (states.some(text => text.startsWith("Aborted") || text.startsWith("Finalized"))) break;
      await page.keyboard.press("Control+.");
      await new Promise(resolve => setTimeout(resolve, 65));
    }
  } else {
    await abort.click({ timeout: 15000 });
  }
  observations.aborted = await status.filter({ hasText: /^Aborted\b/u }).first().innerText({ timeout: 25000 });
  assert.match(observations.aborted, /^Aborted\b/u);
  await page.waitForFunction(() => {
    const world = document.querySelector(".semio-world-3d-host");
    return world !== null && JSON.parse(world.getAttribute("data-status-json")).message === "Not solved yet." && JSON.parse(world.getAttribute("data-instances-json")).length === 0;
  }, undefined, { timeout: 20000 });
  observations.afterAbort = await preview();
  await actions.click({ timeout: 12000 });
  await solve.click({ timeout: 12000 });
  await status.filter({ hasText: /^Finalized\b/u }).first().waitFor({ timeout: 45000 });
  const solvedMessage = "Solved " + expected + " of " + expected + " slots.";
  await panel.locator('.semio-world-3d-host[data-status-json*="' + solvedMessage + '"]').waitFor({ timeout: 30000 });
  observations.restarted = await preview();
  assert.deepEqual(observations.restarted, { message: solvedMessage, instances: expected });
  assert.equal(observations.navigation.length, 1);
  assert.deepEqual(observations.errors, []);
  console.log(JSON.stringify(observations));
} finally {
  observations.transitions = await page.evaluate(() => globalThis.__wfcCancelTransitions ?? []).catch(() => []);
  observations.visible = await page.locator("body").innerText({ timeout: 4000 }).catch(() => "");
  await writeFile(new URL("cancellation-evidence.json", output), JSON.stringify(observations, null, 2));
  await page.screenshot({ path: fileURLToPath(new URL("cancellation.png", output)), timeout: 8000 }).catch(() => {});
  await context.close();
  await browser.close();
}
