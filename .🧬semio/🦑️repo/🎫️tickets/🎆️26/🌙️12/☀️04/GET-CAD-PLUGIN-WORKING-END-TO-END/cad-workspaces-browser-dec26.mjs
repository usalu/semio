/** 🏙️ Verifies the packaged CAD editor's desktop workspace switching and pointer hit targets. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [stage, release] = process.argv.slice(2);
assert.ok(stage && /^[a-f0-9]{12}$/u.test(release), "Pass the packed stage and its 12-character release ID");
const index = await readFile(join(stage, "index.html"), "utf8");
assert.equal(/\/r\/([a-f0-9]{12})\//u.exec(index)?.[1], release, "The stage selects a different release");
const { server, origin } = await serveStaticSite(stage);
const faults = [];
const visits = [];
const workspaces = [
  ["Building", "cad-play-building"],
  ["Energy", "cad-play-energy"],
  ["Structure Classic", "cad-play-structure-classic"],
  ["Shape", "cad-play-shape"],
];

async function clickViewport(page, viewport) {
  const point = await viewport.evaluate(node => {
    const rect = node.getBoundingClientRect();
    for (const [horizontal, vertical] of [[0.52, 0.65], [0.63, 0.68], [0.45, 0.70], [0.55, 0.52]]) {
      const x = Math.round(rect.left + rect.width * horizontal);
      const y = Math.round(rect.top + rect.height * vertical);
      const hit = document.elementFromPoint(x, y);
      if (hit?.closest("[data-engagement-viewport]") !== node || hit.closest("button, [role=button], [data-slot=drag-handle]")) continue;
      window.__cadWorkspacePointer = null;
      node.addEventListener("pointerdown", event => {
        window.__cadWorkspacePointer = {
          type: event.pointerType,
          trusted: event.isTrusted,
          surface: event.composedPath().find(part => part instanceof Element && part.hasAttribute("data-engagement-viewport"))?.getAttribute("data-surface-id"),
        };
      }, { capture: true, once: true });
      return { x, y, tag: hit.tagName };
    }
    return null;
  });
  assert.ok(point, "No sampled point hits the requested viewport");
  await page.mouse.click(point.x, point.y);
  const event = await page.evaluate(() => window.__cadWorkspacePointer);
  return { point, event };
}

let browser;
let phase = "launch CAD editor";
try {
  browser = await chromium.launch({
    channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined),
    headless: true,
    timeout: 15000,
    args: [...(process.platform === "darwin" ? ["--use-angle=metal"] : []), "--enable-gpu", "--ignore-gpu-blocklist"],
  });
  const context = await browser.newContext({ viewport: { width: 1400, height: 900 }, locale: "en-US" });
  await context.addInitScript(() => localStorage.setItem("ui.chrome.locale", "en"));
  const page = await context.newPage();
  page.setDefaultTimeout(10000);
  page.on("pageerror", error => faults.push(error.message));
  page.on("crash", () => faults.push("Chrome page crashed"));
  page.on("console", message => {
    if (/guest-panic|actor-trapped|memory access out of bounds/iu.test(message.text())) faults.push(message.text());
  });
  const response = await page.goto(`${origin}/?plugin=cad&role=editor&example=default`, { waitUntil: "domcontentloaded", timeout: 30000 });
  assert.equal(response?.status(), 200);
  assert.match(await page.title(), /\bCAD\b/u);
  await page.locator(".semio-world-3d-host[data-instances-json]:visible").first().waitFor({ timeout: 90000 });

  for (const [name, id] of workspaces) {
    phase = `activate ${name} via its dock tab`;
    const tabRow = page.locator(`[data-slot="mode-dock-tabs"] [data-slot="mode-dock-tab"][data-window-id="${id}"]`).filter({ visible: true });
    const tab = tabRow.getByRole("tab", { name, exact: true });
    await tab.click();
    await tabRow.and(page.locator('[data-active="true"]')).getByRole("tab", { name, exact: true, selected: true }).waitFor();
    assert.equal(await page.locator('[data-slot="mode-dock-tabs"] [data-slot="mode-dock-tab"][data-active="true"]:visible').count(), 1);
    phase = `hit the ${name} viewport`;
    const surface = `window:${id}`;
    const viewport = page.locator(`#${id} .semio-world-3d-host[data-engagement-viewport][data-surface-id="${surface}"][data-instances-json]:visible`);
    await viewport.waitFor();
    const instances = await viewport.evaluate(node => JSON.parse(node.getAttribute("data-instances-json")));
    assert.ok(Array.isArray(instances), `${name} viewport needs a scene payload`);
    const { point, event } = await clickViewport(page, viewport);
    assert.deepEqual(event, { type: "mouse", trusted: true, surface });
    visits.push({ name, surface, instances: instances.length, pointer: { ...point, ...event } });
  }
  assert.deepEqual(faults, []);
} catch (error) {
  console.error(JSON.stringify({ phase, error: error.message, faults }));
  process.exitCode = 1;
} finally {
  await browser?.close();
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
  console.log(JSON.stringify({ release, indexSha256: createHash("sha256").update(index).digest("hex"), visits, faults }));
}
