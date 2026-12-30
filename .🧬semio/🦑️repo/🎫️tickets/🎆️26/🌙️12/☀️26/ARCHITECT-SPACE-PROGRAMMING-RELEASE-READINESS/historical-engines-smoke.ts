import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";
let browser;
try {
  const started = Date.now();
  browser = await launchAcceptanceBrowserV1();
  console.log("launch", process.env.SEMIO_PLAYWRIGHT_ENGINE, Date.now() - started, "ms");
  const context = await browser.newContext({ locale: process.env.HISTORICAL_LOCALE ?? "en-GB", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message.slice(0, 300)));
    const response = await page.goto("http://127.0.0.1:6042/?example=demo", { waitUntil: "domcontentloaded", timeout: 20_000 });
    console.log("response", response?.status());
    try { await page.locator("[data-shell-id][data-shell-ready]").first().waitFor({ timeout: 30_000 }); console.log("shell ready"); }
    catch { console.log("shell not ready within 30 seconds"); }
    const result = await page.evaluate(() => ({
      title: document.title,
      navigatorLanguage: navigator.language,
      documentLanguage: document.documentElement.lang,
      languageElements: [...document.querySelectorAll("[lang]")].slice(0, 20).map(e => ({ tag: e.tagName, lang: e.getAttribute("lang") })),
      graphNodes: [...document.querySelectorAll("[data-graph-outline-node]")].map(e => ({ id: e.getAttribute("data-graph-outline-node"), text: e.textContent?.trim() })),
      shells: [...document.querySelectorAll("[data-shell-id]")].map(e => ({ id: e.getAttribute("data-shell-id"), ready: e.hasAttribute("data-shell-ready"), error: e.getAttribute("data-shell-error") })),
      windows: [...document.querySelectorAll("[data-surface-window-kind-id]")].map(e => e.getAttribute("data-surface-window-kind-id")),
      grids: document.querySelectorAll('[role="grid"]').length,
      graph: document.querySelectorAll('[data-surface-window-kind-id="architect-graph"]').length,
      graphOutline: document.querySelectorAll("[data-graph-outline-node]").length,
      bodyExcerpt: document.body.innerText.slice(0, 3500),
    }));
    console.log("historical demo", JSON.stringify(result));
    console.log("page errors", JSON.stringify(errors.slice(0, 5)));
  } finally { await context.close(); }
} catch (error) {
  console.error("bounded smoke failed", error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
} finally { await browser?.close(); }
