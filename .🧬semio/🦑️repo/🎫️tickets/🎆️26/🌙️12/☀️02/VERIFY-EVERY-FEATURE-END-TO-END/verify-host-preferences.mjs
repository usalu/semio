import assert from "node:assert/strict";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";

const origin = new URL(process.argv[2]);
assert.equal(origin.hostname, "127.0.0.1");
assert.equal(origin.protocol, "http:");
const browser = await chromium.launch(chromiumWebGpu);
const context = await browser.newContext({ locale: "en-US", colorScheme: "light" });
const evidence = new URL("./🗑️generated/host-preferences-" + origin.port + ".json", import.meta.url);
const observed = { origin: origin.href, errors: [], failedModules: [] };
try {
  const page = await context.newPage();
  page.on("pageerror", error => observed.errors.push(error.message));
  page.on("response", response => {
    if (response.status() >= 400) observed.failedModules.push({ status: response.status(), path: decodeURI(new URL(response.url()).pathname) });
  });
  page.on("requestfailed", request => {
    observed.failedModules.push({ failure: request.failure()?.errorText, path: decodeURI(new URL(request.url()).pathname) });
  });
  await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 45_000 });
  const skip = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
  const settings = page.locator('[id="framework.settings"]').filter({ visible: true }).first();
  const ready = settings.or(page.locator("html[data-semio-os-error]")).first();
  await skip.or(ready).first().waitFor({ timeout: 75_000 }).catch(() => undefined);
  if (await skip.isVisible()) await skip.click();
  await ready.waitFor({ timeout: 75_000 });
  observed.surface = await page.evaluate(() => ({
    lang: document.documentElement.lang,
    title: document.title,
    wordmark: document.body.innerText.slice(0, 1700),
    controls: [...document.querySelectorAll("button,[role=tab],[role=combobox]")]
      .filter(node => node.getClientRects().length)
      .slice(0, 75)
      .map(node => [node.id, node.getAttribute("aria-label"), node.textContent?.trim().slice(0, 80)]),
  }));
  assert.deepEqual(observed.errors, [], "the hosted shell must mount without an error");
  assert.ok(observed.surface.controls.length > 3, "the hosted shell must expose interactive controls");
  const shellState = () => page.evaluate(() => ({
    lang: document.documentElement.lang,
    dark: document.documentElement.classList.contains("dark") || Boolean(document.querySelector(".dark[data-ui-device]")),
  }));
  const initial = await shellState();
  assert.deepEqual(initial, { lang: "en", dark: false });
  observed.preferences = { initial };
  await settings.click();
  const openSetting = async (id, name) => {
    await page.locator(`[id="framework.settings.${id}"][role="combobox"]`).filter({ visible: true }).first().click({ timeout: 15_000 });
    await page.getByRole("option", { name }).click({ timeout: 15_000 });
  };
  await openSetting("appearance", /^Dark$/u);
  await page.waitForFunction(() => document.documentElement.classList.contains("dark") || Boolean(document.querySelector(".dark[data-ui-device]")));
  await openSetting("language", /^(German|Deutsch)$/u);
  await page.waitForFunction(() => document.documentElement.lang === "de");
  await page.getByRole("button", { name: "Einstellungen", exact: true }).first().waitFor({ state: "visible", timeout: 15_000 });
  observed.preferences.changed = await shellState();
  assert.deepEqual(observed.preferences.changed, { lang: "de", dark: true });
  await page.reload({ waitUntil: "domcontentloaded" });
  await settings.waitFor({ timeout: 75_000 });
  await page.waitForFunction(() => document.documentElement.lang === "de"
    && (document.documentElement.classList.contains("dark") || Boolean(document.querySelector(".dark[data-ui-device]"))), undefined, { timeout: 15_000 });
  observed.preferences.reloaded = await shellState();
  assert.deepEqual(observed.preferences.reloaded, observed.preferences.changed);
  assert.deepEqual(observed.errors, []);
  console.log(JSON.stringify(observed.preferences));
} finally {
  await Bun.write(evidence, JSON.stringify(observed, null, 2));
  await browser.close();
}
