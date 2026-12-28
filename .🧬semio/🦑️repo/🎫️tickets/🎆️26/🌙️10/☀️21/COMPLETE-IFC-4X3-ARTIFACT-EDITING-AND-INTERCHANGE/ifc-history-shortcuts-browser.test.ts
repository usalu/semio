import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("viewport history shortcuts coexist with the browser's text editing", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    const name = page.locator("#name"), viewport = page.locator("#view");
    await name.fill("Keyboard-edited wall");
    await page.locator("#apply").click();
    await page.waitForFunction(() => !(document.querySelector("#undo") as HTMLButtonElement).disabled);
    await name.focus();
    await page.keyboard.press("Control+Z");
    expect(await page.locator("#redo").isDisabled()).toBe(true);

    await viewport.focus();
    await page.keyboard.press("Control+Z");
    await page.waitForFunction(() => (document.querySelector("#name") as HTMLTextAreaElement).value === "Demo Wall", null, { timeout: 5000 });
    expect(await page.locator("#redo").isEnabled()).toBe(true);
    await page.keyboard.press("Meta+Shift+Z");
    await page.waitForFunction(() => (document.querySelector("#name") as HTMLTextAreaElement).value === "Keyboard-edited wall");
    await page.keyboard.press("Meta+Z");
    await page.waitForFunction(() => (document.querySelector("#name") as HTMLTextAreaElement).value === "Demo Wall");
    await page.keyboard.press("Control+Y");
    await page.waitForFunction(() => (document.querySelector("#name") as HTMLTextAreaElement).value === "Keyboard-edited wall");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
