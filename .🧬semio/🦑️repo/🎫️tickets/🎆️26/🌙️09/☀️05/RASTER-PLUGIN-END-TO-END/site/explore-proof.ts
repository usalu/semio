/** 🔭️ Walks a packed proof candidate by hand-like steps, keeping going after a failure: <bun> <this file> <packed site> <screenshot folder>. */
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, type Page } from "playwright";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [site, shots] = process.argv.slice(2).map((path) => resolve(path));
mkdirSync(shots!, { recursive: true });
const { server, origin } = await serveStaticSite(site!);
const browser = await chromium.launch({ headless: true, args: browserArgs });
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1400, height: 900 } });
await context.addInitScript({ path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url)) });
const page = await context.newPage();
const seen = new Set<string>();
page.on("console", (message) => {
  if (message.type() !== "error" && message.type() !== "warning") return;
  const text = message.text().split("\n")[0]!.slice(0, 500);
  if (!seen.has(text)) { seen.add(text); console.log(`CONSOLE ${message.type()}: ${text}`); }
});
page.on("pageerror", (error) => console.log(`PAGEERROR: ${error.message.slice(0, 500)}`));
const composite = '[data-surface-id$=":raster-composite"]';
const layers = async () => page.evaluate(`JSON.stringify(JSON.parse(document.querySelector('${composite}')?.getAttribute("data-layers-json") ?? "[]").map(l => [l.name, l.imageKey ? String(l.imageKey).slice(-8) : null]))`).then(String);
const banner = async () => page.evaluate(`[...document.querySelectorAll('[data-notice-code],[role=alert]')].map(n => n.textContent.trim()).filter(Boolean).slice(0, 4).join(" | ")`).then(String);
const items = async () => (await page.getByRole("menuitem").filter({ visible: true }).allTextContents()).map((text) => text.trim()).join(", ");
let number = 0;
async function step(name: string, body: (page: Page) => Promise<unknown>): Promise<void> {
  const file = join(shots!, `${String(++number).padStart(2, "0")}-${name}.png`);
  let limit: ReturnType<typeof setTimeout> | undefined;
  try {
    const result = await Promise.race([body(page), new Promise((_, reject) => { limit = setTimeout(() => reject(new Error("no result within 40 s")), 40_000); })]);
    console.log(`STEP ${name}: ${result === undefined ? "done" : String(result).slice(0, 700)}`);
  } catch (error) { console.log(`STEP ${name}: FAILED ${(error instanceof Error ? error.message : String(error)).split("\n")[0]!.slice(0, 500)}`); }
  clearTimeout(limit);
  const note = await banner().catch(() => "");
  if (note) console.log(`  banner: ${note.slice(0, 300)}`);
  await page.screenshot({ path: file, timeout: 15_000 }).then(() => console.log(`  screenshot ${file}`), () => console.log("  no screenshot"));
}
const settle = () => page.waitForTimeout(4000);
const ready = async () => { await (await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { polling: 250, timeout: 120_000 })).dispose(); await dismissIntroduction(page); await page.waitForTimeout(8000); };

try {
  await page.goto(origin, { waitUntil: "commit" });
  await step("start", async () => { await ready(); return `layers ${await layers()}`; });
  await step("import-png", async () => { const before = await layers(); const answer = await page.evaluate('window.__h.importImage(128, 128, "image/png")'); await page.waitForTimeout(8000); return `${String(answer).slice(0, 120)}; layers ${before} -> ${await layers()}`; });
  await step("export-png", async () => String(await page.evaluate('window.__h.exportAs("PNG").then(f => f ? "exported " + f[0] + " " + f[1].size + " bytes" : "no file")')));
  await step("undo", async () => { const before = await layers(); const answer = await page.evaluate('window.__h.menu("Edit", "Undo")'); await settle(); return `${answer}; layers ${before} -> ${await layers()}`; });
  await step("redo", async () => { const before = await layers(); const answer = await page.evaluate('window.__h.menu("Edit", "Redo")'); await settle(); return `${answer}; layers ${before} -> ${await layers()}`; });
  for (const key of ["b", "e", "m", "v"]) await step(`tool-key-${key}`, async () => { await page.locator(composite).first().click({ position: { x: 300, y: 300 } }); await page.keyboard.press(key); await page.waitForTimeout(1500); return `active utility ${await page.locator(composite).first().getAttribute("data-scene-utility")}`; });
  await step("brush-stroke", async () => {
    await page.keyboard.press("b");
    await page.waitForTimeout(1500);
    const box = (await page.locator(composite).first().boundingBox())!, before = await page.locator(composite).first().screenshot();
    await page.mouse.move(box.x + box.width * 0.35, box.y + box.height * 0.4);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * 0.6, box.y + box.height * 0.55, { steps: 12 });
    await page.mouse.up();
    await settle();
    return `pixels ${before.equals(await page.locator(composite).first().screenshot()) ? "unchanged" : "changed"}; layers ${await layers()}`;
  });
  await step("undo-stroke", async () => { const before = await page.locator(composite).first().screenshot(); const answer = await page.evaluate('window.__h.menu("Edit", "Undo")'); await settle(); return `${answer}; pixels ${before.equals(await page.locator(composite).first().screenshot()) ? "unchanged" : "changed"}`; });
  await step("export-after", async () => String(await page.evaluate('window.__h.exportAs("PNG").then(f => f ? "exported " + f[1].size + " bytes" : "no file")')));
  await step("window-menu", async () => { await page.getByRole("menubar").getByRole("menuitem", { name: "Window", exact: true }).or(page.getByRole("button", { name: "Window", exact: true })).first().click(); await page.waitForTimeout(1000); return await items(); });
  await page.keyboard.press("Escape");
  await step("close-navigator", async () => { await page.getByRole("button", { name: /close/iu }).filter({ visible: true }).nth(1).click({ timeout: 8000 }); await settle(); return `navigator surfaces ${await page.locator('[data-view-mode="navigator"]').count()}`; });
  await step("narrow-window", async () => { await page.setViewportSize({ width: 420, height: 800 }); await settle(); const count = await page.locator(composite).count(); return `composite surfaces ${count}`; });
  await step("wide-window", async () => { await page.setViewportSize({ width: 1400, height: 900 }); await settle(); return `composite surfaces ${await page.locator(composite).count()}`; });
  await step("view-menu", async () => { await page.getByRole("menubar").getByRole("menuitem", { name: "View", exact: true }).or(page.getByRole("button", { name: "View", exact: true })).first().click(); await page.waitForTimeout(1000); return await items(); });
  await step("theme", async () => { const before = await page.evaluate('document.documentElement.className + " " + getComputedStyle(document.body).backgroundColor'); await page.getByRole("menuitem", { name: /theme|light|dark|appearance/iu }).first().click({ timeout: 6000 }); await settle(); return `${before} -> ${await page.evaluate('document.documentElement.className + " " + getComputedStyle(document.body).backgroundColor')}; items now ${await items()}`; });
  await page.keyboard.press("Escape");
  await step("language-german", async () => { await page.getByText("DE", { exact: true }).filter({ visible: true }).first().click({ timeout: 8000 }); await settle(); return `lang ${await page.locator("html").getAttribute("lang")}; menubar ${(await page.getByRole("menubar").first().innerText()).replace(/\n/g, " ").slice(0, 200)}`; });
  await step("reload", async () => { const before = await layers(); await page.reload({ waitUntil: "commit" }); await ready(); return `layers ${before} -> ${await layers()}; lang ${await page.locator("html").getAttribute("lang")}`; });
  await step("faults", async () => JSON.stringify(await page.evaluate("window.__h.faults()")).slice(0, 700));
} finally {
  await browser.close();
  server.closeAllConnections();
  server.close();
}
