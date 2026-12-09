import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { installBridgeDiagnostic } from "./react-bridge-diagnostic.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 }, locale: "en-US", acceptDownloads: true });
  const bridge = {};
  if (process.env.SEMIO_LAYOUT_BRIDGE_DIAGNOSTIC === "1") await installBridgeDiagnostic(page, bridge);
  page.on("console", message => {
    if (["error", "warning"].includes(message.type()) && !message.text().startsWith("[stallprobe] ")) console.log(message.type(), message.text());
  });
  page.on("pageerror", error => console.log("page error", error.message));
  await page.goto("http://127.0.0.1:6079/?plugin=layout&example=demo");
  await page.locator("[data-slot=mode-dock-tab][data-window-id]:visible").first().waitFor();
  await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
  await page.locator('[role="dialog"] [data-slot="command-input"]:visible').fill("Export Png");
  const started = Date.now();
  let download;
  page.once("download", event => { download = event; });
  await page.locator('[role="dialog"] [data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.exportPng"]:visible').click();
  while (Date.now() - started < 270000 && !download) {
    const state = await page.evaluate(() => ({
      commandDialog: Array.from(document.querySelectorAll('[role="dialog"] button')).filter(el => el.getClientRects().length).slice(0, 8).map(el => el.textContent),
      stall: Array.from(document.querySelectorAll('[data-command-id="exportPng"][data-semio-command-stall-id]')).map(el => [el.innerText, el.querySelector("progress")?.getAttribute("aria-label")]),
      alerts: Array.from(document.querySelectorAll('[role="alert"]')).map(el => el.textContent).slice(-8),
      fault: document.documentElement.getAttribute("data-semio-os-error"),
    }));
    console.log(JSON.stringify({ ms: Date.now() - started, ...state, bridge }));
    await page.waitForTimeout(5000);
  }
  if (!download) process.exitCode = 1;
  else console.log(JSON.stringify({ ms: Date.now() - started, download: download.suggestedFilename(), failure: await download.failure() }));
} finally {
  await browser.close();
}
