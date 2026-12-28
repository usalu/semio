/** 🚶️ Visits a served release as one visitor and reports what a person sees: texts, a screenshot, failed requests, other hosts and times. Red for a missing canvas, a failed request, another host or an error on a plain visit. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [origin, out, ...scenarios] = process.argv.slice(2);
if (!origin || !out || !scenarios.length) throw Error("usage: visit.mjs <origin> <out-folder> <first|de|offline|stalled|second-tab|private|narrow|keyboard|no-webgpu|no-jspi|no-script>…");
const repository = resolve(fileURLToPath(new URL(".", import.meta.url)), "../../../../../../../..");
const { chromium } = createRequire(resolve(repository, "package.json"))("playwright");
mkdirSync(out, { recursive: true });
const canvas = page => page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();

for (const scenario of scenarios) {
  const browser = await chromium.launch();
  const context = await browser.newContext({ locale: scenario === "de" ? "de-DE" : "en-GB", viewport: scenario === "narrow" ? { width: 375, height: 740 } : { width: 1440, height: 900 }, javaScriptEnabled: scenario !== "no-script" });
  if (scenario === "no-webgpu") await context.addInitScript(() => Object.defineProperty(Navigator.prototype, "gpu", { get: () => undefined }));
  if (scenario === "no-jspi") await context.addInitScript(() => { delete WebAssembly.Suspending; });
  if (scenario === "private") await context.addInitScript(() => {
    for (const name of ["indexedDB", "localStorage", "caches"]) Object.defineProperty(window, name, { get: () => { throw new DOMException("storage is not allowed", "SecurityError"); } });
  });
  if (scenario === "stalled") await context.addInitScript(() => {
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (...message) { if (!this.silent) return post.apply(this, message); };
    window.Worker = class extends Worker { constructor(url, options) { super(url, options); this.silent = String(url).includes("shard-worker"); } };
  });
  const failed = [], outside = [], errors = [], start = Date.now();
  context.on("request", request => { const url = new URL(request.url()); if (!["data:", "blob:"].includes(url.protocol) && url.origin !== new URL(origin).origin) outside.push(request.url().slice(0, 120)); });
  context.on("requestfailed", request => failed.push(`${request.failure()?.errorText} ${decodeURIComponent(request.url())}`.slice(0, 200)));
  context.on("response", response => { if (response.status() >= 400) failed.push(`${response.status()} ${decodeURIComponent(response.url())}`.slice(0, 200)); });
  const watch = page => { page.on("pageerror", error => errors.push(String(error).slice(0, 200))); page.on("console", message => { if (message.type() === "error") errors.push(message.text().slice(0, 200)); }); return page; };
  const open = async (name, page) => {
    const begun = Date.now();
    let shown;
    await page.goto(origin, { waitUntil: "commit" });
    if (scenario === "no-script" || scenario === "no-jspi") await page.waitForTimeout(3000);
    else if (scenario === "stalled") {
      await page.getByText(/taking longer than usual/).waitFor({ timeout: 90000 }).catch(() => { console.log("[visit] stalled: no sentence"); process.exitCode = 1; });
      console.log(`[visit] stalled: sentence after ${Date.now() - begun} ms`);
    }
    else {
      await canvas(page).waitFor({ state: "visible", timeout: 90000 }).then(() => { shown = Date.now() - begun; }).catch(() => undefined);
      await page.waitForTimeout(4000);
    }
    await page.screenshot({ path: resolve(out, `${scenario}-${name}.png`) });
    console.log(`[visit] ${scenario} ${name}: canvas ${shown ?? "none"} ms; lang=${await page.locator("html").getAttribute("lang")}; title=${await page.title()}`);
    console.log(`[visit] text: ${(await page.locator("body").innerText().catch(() => "")).replace(/\s+/g, " ").slice(0, 400)}`);
    if (!shown && !["no-script", "no-jspi", "second-tab", "stalled"].includes(scenario)) process.exitCode = 1;
  };
  try {
    const page = watch(await context.newPage());
    await open("cold", page);
    if (scenario === "first") await open("warm", page);
    if (scenario === "offline") {
      await page.locator('html[data-semio-offline="ready"]').waitFor({ timeout: 120000 }).catch(() => { console.log("[visit] offline: never ready"); process.exitCode = 1; });
      await context.setOffline(true);
      failed.length = 0;
      await open("offline", page);
    }
    if (scenario === "second-tab") await open("second", watch(await context.newPage()));
    if (scenario === "keyboard") {
      const reached = [];
      for (let step = 0; step < 30; step++) {
        await page.keyboard.press("Tab");
        reached.push(await page.evaluate(() => {
          const element = document.activeElement;
          if (!element || element === document.body) return "body";
          const style = getComputedStyle(element);
          return `${element.tagName.toLowerCase()}:${(element.getAttribute("aria-label") || element.textContent || element.getAttribute("role") || "").trim().slice(0, 20)}${style.outlineStyle === "none" && style.boxShadow === "none" ? " (no outline)" : ""}`;
        }));
      }
      await page.screenshot({ path: resolve(out, "keyboard-focus.png") });
      console.log(`[visit] tab order: ${reached.join(" | ")}`);
    }
  } catch (error) {
    console.log(`[visit] ${scenario} broke: ${String(error).slice(0, 300)}`);
    process.exitCode = 1;
  } finally {
    console.log(`[visit] ${scenario}: ${Date.now() - start} ms, failed ${failed.length}, other hosts ${outside.length}, errors ${errors.length}`);
    for (const line of [...new Set(failed)].slice(0, 8)) console.log(`[visit] failed ${line}`);
    for (const line of [...new Set(outside)].slice(0, 4)) console.log(`[visit] outside ${line}`);
    for (const line of [...new Set(errors)].slice(0, 4)) console.log(`[visit] error ${line}`);
    if (failed.length || outside.length || (errors.length && ["first", "de", "offline"].includes(scenario))) process.exitCode = 1;
    await browser.close();
  }
}
