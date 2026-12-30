/** 🧭️ Checks whether a fresh Raster document and its visible history agree. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { waitForDocumentOpening } from "./raster-opening-gate.ts";

const { server, origin } = await serveStaticSite(resolve(process.argv[2]!));
try {
  const browser = await chromium.launch({ headless: true, args: [...browserArgs, "--js-flags=--max-old-space-size=384 --max-semi-space-size=8"] });
  try {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1400, height: 900 } });
    await context.route("**/*", route => new URL(route.request().url()).origin === origin ? route.continue() : route.abort());
    const page = await context.newPage();
    await page.goto(origin, { waitUntil: "commit" });
    await page.locator("html[data-semio-os-ready]").waitFor({ timeout: 60_000 });
    await dismissIntroduction(page);
    const composite = '[data-surface-id$=":raster-composite"]';
    await page.locator(composite).first().locator("canvas").first().waitFor({ state: "visible", timeout: 60_000 });
    await waitForDocumentOpening(page, 60_000);
    const readLayers = () => page.locator(composite).first().evaluate(element => JSON.parse(element.getAttribute("data-layers-json") ?? "[]").map((layer: { name?: string; imageKey?: string }) => ({ name: layer.name, image: Boolean(layer.imageKey) })));
    const menuButtons = page.locator("[role=menubar] button").filter({ visible: true });
    const menuButton = (title: string) => menuButtons.filter({ hasText: title }).first();
    const menu = page.getByRole("menu").filter({ visible: true }).last();
    const menuNames = () => menu.locator('[role^="menuitem"]').allTextContents();
    console.log("Startup composite", JSON.stringify(await readLayers()));
    const history = await page.locator("[data-history-json]").filter({ visible: true }).evaluateAll(nodes =>
      nodes.slice(0, 5).map(node => JSON.parse(node.getAttribute("data-history-json") ?? "null")),
    );
    console.log("Startup history state", JSON.stringify(history));
    console.log("Example selection", JSON.stringify(await page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true }).allTextContents()));
    console.log("Menubar buttons", JSON.stringify(await menuButtons.allTextContents()));
    assert.ok(await menuButton("Window").count() && await menuButton("Actions").count(), "Expected application menus");
    await menuButton("Window").click({ timeout: 5000 });
    await menu.waitFor();
    console.log("Window items", JSON.stringify(await menuNames()));
    const historyMenu = menu.locator('[role^="menuitem"]').filter({ hasText: /(?:^|\s)History(?:$|\s)/u }).first();
    if (await historyMenu.count()) {
      await historyMenu.click();
      const titled = page.locator('[data-slot="window"],[role="dialog"]').filter({ hasText: /History/u }).filter({ visible: true }).last();
      console.log("History display", JSON.stringify(await titled.count() ? (await titled.innerText()).slice(0, 1200) : null));
      console.log("Visible example-history labels", await page.getByText("Set Active Example", { exact: true }).filter({ visible: true }).count());
    } else await page.keyboard.press("Escape");
    await menuButton("Actions").click({ timeout: 5000 });
    await menu.waitFor();
    console.log("Actions items", JSON.stringify(await menuNames()));
    const command = menu.getByRole("menuitem", { name: /Set Active Example/u }).first();
    if (await command.count()) console.log("Set Active Example status", await command.isEnabled() ? "enabled" : "disabled");
    console.log("Visible notices", JSON.stringify((await page.locator("[data-notice-code]").filter({ visible: true }).allTextContents()).slice(0, 8)));
    assert.deepEqual(await page.locator("[data-semio-os-error]").allTextContents(), []);
  } finally { await browser.close(); }
} finally {
  server.closeAllConnections();
  server.close();
}
