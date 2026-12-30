/** 🔎 Reproduces command shortcut timing after selecting an Artifact page. */
import { createRequire } from "node:module";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const require = createRequire(new URL("../../☀️16/LAYOUT-PLUGIN-END-TO-END/browser-react-journey.mjs", import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = require("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1900, height: 1200 }, locale: "en-US" });
  page.on("console", message => { if (/refused|PROBE/.test(message.text())) console.log(message.text()); });
  await page.goto(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:62766/?example=demo", { waitUntil: "domcontentloaded" });
  await page.waitForSelector("[data-semio-os-ready=layout]", { timeout: 180000 });
  await page.locator("[data-tab-id=\"framework.panel.artifact\"]:visible").click();
  const row = page.locator("[id=\"panel:framework.panel.artifact/layout-document.page.page-1\"]:visible");
  await row.waitFor();
  await page.evaluate(() => { window.addEventListener("keydown", e => console.log("PROBE capture", e.key, e.defaultPrevented), true); window.addEventListener("keydown", e => console.log("PROBE bubble", e.key, e.defaultPrevented)); });
  await row.click();
  const old = await page.evaluateHandle(() => document.activeElement);
  console.log("focused", await old.evaluate(e => ({ tag: e.tagName, slot: e.getAttribute("data-slot"), inShell: !!e.closest(".semio-scope") })));
  await page.waitForTimeout(Number(process.env.SEMIO_PROBE_SETTLE_MS ?? 0));
  await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
  await page.waitForTimeout(1000);
  console.log("result", { visibleInputs: await page.locator("[role=dialog] [data-slot=command-input]:visible").count(), oldConnected: await old.evaluate(e => e.isConnected) });
} finally { await browser.close(); }
