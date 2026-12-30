import assert from "node:assert/strict";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({channel:"chromium",headless:true});
try {
  const page = await browser.newPage({ viewport: { width: 1900, height: 1200 }, locale: "en-US" });
  if (process.env.SEMIO_CONTEXT_MENU_ISOLATED === "1") {
    await page.route(/renderer-rWBSvoT4\.js$/, async route => {
      const response = await route.fetch();
      const source = await response.text();
      const old = 't.listen(document,"contextmenu",e,!0)';
      assert.equal(source.split(old).length, 2);
      await route.fulfill({ response, body: source.replace(old, 't.listen(document,"contextmenu",e)') });
    });
  }
  await page.goto(process.argv[2] ?? "http://127.0.0.1:60317/?plugin=layout&example=demo");
  const artifact = page.locator('[data-tab-id="framework.panel.artifact"]:visible');
  await artifact.waitFor();
  const panel = page.locator('[data-panel-visible="true"][data-active-tab-id="framework.panel.artifact"]:visible');
  if (!await panel.count()) await artifact.click();
  const row = panel.locator('[data-ui-node-key="layout-document.page.page-2"]:visible');
  await row.waitFor();
  const dock = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-preview"]:visible');
  await dock.getByRole("tab").click();
  await dock.and(page.locator('[data-active="true"]')).waitFor();
  await row.click({ button: "right" });
  await page.getByRole("menuitem", {name: "Active Page", exact: true}).click({ timeout: 8000 });
  for (const [window, expected] of [["layout-preview", "page-2"], ["layout-blueprint", "page-1"]]) {
    const option = page.locator(`[id="${window}/page"][role="combobox"]:visible`);
    const scope = page.locator(`[data-slot="mode-dock-tab"][data-window-id="${window}"]:visible`);
    if (await scope.getAttribute("data-active") !== "true") await scope.getByRole("tab").click();
    if (!await option.count()) {
      const segment = window.replace(/-([a-z])/g, (_, character) => character.toUpperCase());
      await page.locator(`[id="framework.window.${segment}.measures.unfold"]:visible`).click();
    }
    await option.and(page.locator(`[data-published-value="${expected}"]`)).waitFor({ timeout: 8000 });
    console.log(window, await option.getAttribute("data-published-value"));
  }
} finally {
  await browser.close();
}
