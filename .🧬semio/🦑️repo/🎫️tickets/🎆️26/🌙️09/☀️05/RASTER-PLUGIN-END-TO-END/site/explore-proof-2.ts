/** 🔭️ Second walk: history by menu and keyboard, a blank document, document export and import, theme, and layout after a narrow window: <bun> <this file> <packed site> <screenshot folder>. */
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
const composite = '[data-surface-id$=":raster-composite"]';
const layers = async () => String(await page.evaluate(`JSON.stringify(JSON.parse(document.querySelector('${composite}')?.getAttribute("data-layers-json") ?? "[]").map(l => [l.name, l.imageKey ? String(l.imageKey).slice(-8) : null]))`));
const banner = async () => String(await page.evaluate(`[...document.querySelectorAll('[data-notice-code],[role=alert]')].map(n => n.textContent.trim()).filter(Boolean).slice(0, 3).join(" | ")`));
const surfaces = async () => `composite ${await page.locator(composite).count()}, navigator ${await page.locator('[data-view-mode="navigator"]').count()}`;
const menu = async (name: string) => { await page.getByRole("menubar").getByRole("menuitem", { name, exact: true }).or(page.getByRole("button", { name, exact: true })).first().click({ timeout: 8000 }); await page.waitForTimeout(800); };
const entries = async () => (await page.getByRole("menuitem").filter({ visible: true }).evaluateAll((nodes) => nodes.map((node) => `${node.textContent?.trim()}${node.getAttribute("aria-disabled") === "true" || (node as HTMLButtonElement).disabled ? " (disabled)" : ""}`))).join(", ");
let number = 0;
async function step(name: string, body: (page: Page) => Promise<unknown>): Promise<void> {
  const file = join(shots!, `b${String(++number).padStart(2, "0")}-${name}.png`);
  let limit: ReturnType<typeof setTimeout> | undefined;
  try {
    const result = await Promise.race([body(page), new Promise((_, reject) => { limit = setTimeout(() => reject(new Error("no result within 40 s")), 40_000); })]);
    console.log(`STEP ${name}: ${String(result).slice(0, 900)}`);
  } catch (error) { console.log(`STEP ${name}: FAILED ${(error instanceof Error ? error.message : String(error)).split("\n")[0]!.slice(0, 400)}`); }
  clearTimeout(limit);
  const note = await banner().catch(() => "");
  if (note) console.log(`  banner: ${note.slice(0, 300)}`);
  await page.screenshot({ path: file, timeout: 15_000 }).then(() => console.log(`  screenshot ${file}`), () => undefined);
  await page.keyboard.press("Escape").catch(() => undefined);
}
const settle = () => page.waitForTimeout(4000);
try {
  await page.goto(origin, { waitUntil: "commit" });
  await (await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { polling: 250, timeout: 120_000 })).dispose();
  await dismissIntroduction(page);
  await page.waitForTimeout(10_000);
  await step("edit-menu-before-edit", async () => { await menu("Edit"); return entries(); });
  await step("import-then-edit-menu", async () => { await page.evaluate('window.__h.importImage(128, 128, "image/png")'); await page.waitForTimeout(8000); await menu("Edit"); return entries(); });
  await step("keyboard-undo", async () => { const before = await layers(); await page.keyboard.press("Escape"); await page.locator(composite).first().click({ position: { x: 40, y: 200 } }); await page.keyboard.press("Meta+z"); await settle(); await page.keyboard.press("Control+z"); await settle(); return `${before} -> ${await layers()}`; });
  await step("keyboard-redo", async () => { const before = await layers(); await page.keyboard.press("Meta+Shift+z"); await settle(); return `${before} -> ${await layers()}`; });
  await step("export-document", async () => String(await page.evaluate('window.__h.exportAs("Document").then(f => f ? f[0] + " " + f[1].size + " bytes" : "no file")')));
  await step("export-jpeg-svg-pdf", async () => { const out: string[] = []; for (const kind of ["JPEG…", "SVG", "PDF", "WebP", "TIFF"]) out.push(`${kind}: ${String(await page.evaluate(`window.__h.exportAs(${JSON.stringify(kind.replace("…", ""))}).then(f => f ? f[1].size + " bytes" : "no file")`).catch((error) => error.message)).slice(0, 80)}`); return out.join("; "); });
  await step("new-blank-document", async () => { const before = await layers(); const answer = await page.evaluate('window.__h.menu("File", "New")'); await page.waitForTimeout(10_000); return `${answer}; ${before} -> ${await layers()}`; });
  await step("theme", async () => { const before = await page.evaluate("getComputedStyle(document.body).backgroundColor"); await menu("View"); await page.getByRole("menuitem", { name: /Set Theme/u }).first().click({ timeout: 6000 }); await page.waitForTimeout(1500); const choices = await entries(); const options = await page.getByRole("option").filter({ visible: true }).allTextContents(); const pick = page.getByRole("option", { name: /dark|light/iu }).or(page.getByRole("menuitem", { name: /dark|light/iu })).filter({ visible: true }); const count = await pick.count(); if (count) await pick.last().click(); await settle(); return `choices ${options.join("/") || choices}; background ${before} -> ${await page.evaluate("getComputedStyle(document.body).backgroundColor")}`; });
  await step("close-navigator-by-its-button", async () => { const before = await surfaces(); await page.locator('button[aria-label*="Close" i], button[title*="Close" i]').filter({ visible: true }).last().click({ timeout: 6000 }); await settle(); return `${before} -> ${await surfaces()}`; });
  await step("narrow-then-wide", async () => { const before = await surfaces(); await page.setViewportSize({ width: 420, height: 800 }); await settle(); const narrow = await surfaces(); await page.setViewportSize({ width: 1400, height: 900 }); await page.waitForTimeout(8000); return `wide ${before}; narrow ${narrow}; wide again ${await surfaces()}`; });
} finally {
  await browser.close();
  server.closeAllConnections();
  server.close();
}
