/** 🔬️ Read-only live probe of the footer Command panel: per call the panel state (category tabs, which are expanded/selected, visible command rows, row boxes) before and after clicking. Usage: bun probe-command-panel-28.mjs [en|de] [baseUrl] */
import { createRequire } from "node:module";
import { resolve } from "node:path";
const { chromium } = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"))("playwright");
const base = process.argv[3] ?? process.env.SEMIO_DRAW_URL ?? "http://127.0.0.1:50928/";
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale: process.argv[2] ?? "en", viewport: { width: 1600, height: 1000 } })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
await page.goto(`${base}?plugin=draw`, { waitUntil: "domcontentloaded", timeout: 60000 });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 120000 });
await page.waitForTimeout(6000);
const snap = label => page.evaluate(label => {
  const box = e => { const r = e.getBoundingClientRect(); return `${Math.round(r.x)},${Math.round(r.y)} ${Math.round(r.width)}x${Math.round(r.height)}`; };
  const tabs = [...document.querySelectorAll('[id^="command.category."]')].map(e => `${e.id.replace("command.category.", "")}[sel=${e.getAttribute("aria-selected")} exp=${e.getAttribute("aria-expanded")} pressed=${e.getAttribute("aria-pressed")} ${box(e)}]`);
  const rows = [...document.querySelectorAll('[id^="command.app.draw"]')].filter(e => !/\.arg\./.test(e.id)).map(e => `${e.id.replace(/^command\.app\.draw\.s\.draw\.drawing@1\/\*#editor\./, "")}[${box(e)}${e.checkVisibility?.() ? "" : " HIDDEN"}]`);
  return `${label}: tabs=${tabs.join(" ")} | rows(${rows.length})=${rows.join(" ")}`;
}, label);
const btn = page.getByRole("button", { name: /^(Command|Befehl)/ }).first();
console.log(await snap("initial"), "| commandButton visible:", await btn.isVisible().catch(() => false));
await btn.click({ timeout: 15000 }).catch(e => console.log("open fail", String(e).slice(0, 80)));
await page.waitForTimeout(800);
console.log(await snap("after open"));
for (const [i, [cat, id]] of [["document", "addLayer"], ["document", "combineBoolean"], ["document", "editSelection"], ["document", "addLayer"]].entries()) {
  const tab = page.locator(`[id="command.category.${cat}"]`).first();
  console.log(await snap(`call${i + 1} before ${id}`));
  await tab.click({ timeout: 8000 }).catch(e => console.log("tab click fail", String(e).slice(0, 80)));
  await page.waitForTimeout(500);
  console.log(await snap(`call${i + 1} after tab click`));
  const row = page.locator(`[id="command.app.draw.s.draw.drawing@1/*#editor.${id}"]`).first();
  const seen = await row.waitFor({ state: "visible", timeout: 4000 }).then(() => true, () => false);
  console.log(`call${i + 1} ${id} row visible: ${seen}`);
  if (seen) await row.click({ timeout: 5000 }).catch(e => console.log("row click fail", String(e).slice(0, 80)));
  await page.waitForTimeout(500);
  console.log(await snap(`call${i + 1} after row click`));
}
await browser.close();
