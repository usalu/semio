/** 🎛️ Exercises the CAD action catalogue against a packed browser build. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {close, session} from "./checks-lib.mjs";
import {clickShapeViewport} from "./drawn-points.mjs";
const [checkout, mode] = process.argv.slice(2);
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite } = await import(host);
const { server, origin } = /^https?:\/\//u.test(checkout) ? { server: undefined, origin: checkout } : await serveStaticSite(checkout);
let browser;
try {
  browser = await session(new URL(origin).href);
  await browser.context.addInitScript(() => Object.defineProperty(navigator, "languages", { value: ["en-US"] }));
  await browser.open();
  const pane = browser.page.locator("#cad-play-shape");
  const actions = pane.locator('[data-slot="window-engagement-overlay"]');
  const search = pane.locator('[data-slot="window-search-overlay"]');
  const clickToggle = async root => {
    const button = root.locator('[data-slot="window-pane-chrome-toggle"]').first();
    await button.focus();
    await browser.page.keyboard.press("Enter");
  };
  await clickToggle(actions);
  const controls = async root => root.locator("button, [role=treeitem]").evaluateAll(rows => rows.filter(row => row.getClientRects().length > 0).map(row => row.textContent?.trim() || row.getAttribute("aria-label") || ""));
  const actionRows = await controls(actions);
  await clickToggle(search);
  const field = search.locator("input").first();
  await field.fill("line");
  await browser.page.waitForTimeout(300);
  const searchRows = await search.innerText();
  console.log(JSON.stringify({actionRows: actionRows.slice(0, 60), searchRows}));
  if (mode !== "observe") {
    assert.ok(actionRows.some(label => /draw|create|interaction/i.test(label)), "Actions exposes the interaction catalogue");
    assert.ok(!/^Line$/m.test(searchRows), "Idle Search does not list the local interaction");
    await clickToggle(search);
    const line = actions.locator('[data-slot="window-action-pane"] [title="Line"]').first();
    if (!await line.isVisible()) await clickToggle(actions);
    const objects = await browser.count();
    await line.click();
    const input = pane.locator('[data-slot="window-interaction-line"] input');
    await input.waitFor({state: "visible"});
    assert.equal(await search.count(), 0, "Search is absent while the interaction owns its value line");
    assert.ok(!await line.isVisible(), "The interaction released the viewport from the Actions pane");
    await clickShapeViewport(browser.page, [120, 310], [[0.35, 0.64], [0.28, 0.55]]);
    await browser.page.waitForFunction(() => document.querySelector("#cad-play-shape [data-slot=window-tool-step-text]")?.textContent?.includes("end point"));
    await input.fill("3");
    await input.press("Enter");
    await pane.getByText("Length locked at 3.00 m", {exact: true}).first().waitFor({state: "visible"});
    await clickShapeViewport(browser.page, [190, 335], [[0.62, 0.70], [0.66, 0.51]]);
    await browser.page.waitForFunction(count => {
      const raw = document.querySelector("#cad-play-shape .semio-world-3d-host")?.dataset.instancesJson;
      return raw && JSON.parse(raw).length === count;
    }, objects + 1, { timeout: 20000 });
    await input.waitFor({state: "hidden"});
    assert.equal(await search.count(), 1, "Normal Search returns after the interaction completes");
    console.log(JSON.stringify({interaction: "Line", objects: [objects, objects + 1], inputSurface: "window-interaction-line"}));
  }
} catch (error) {
  if (browser && !browser.page.isClosed()) {
    const visible = await browser.page.locator("body").innerText({timeout: 2000}).catch(() => "Page unavailable");
    console.error(JSON.stringify({visible: visible.slice(0, 1000), logs: browser.logs.slice(-20)}));
  }
  throw error;
} finally {
  await browser?.close();
  await close();
  if (server) {
    server.closeAllConnections();
    await new Promise(resolve => server.close(resolve));
  }
}
