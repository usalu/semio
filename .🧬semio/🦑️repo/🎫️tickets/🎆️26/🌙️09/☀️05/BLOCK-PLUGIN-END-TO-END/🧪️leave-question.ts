/** 🧪️ The leave question in every state: the page is asked "may you unload?" every 10 ms and on every header change, and
 * it must ask exactly while the header shows anything other than saved. Covers a fresh and a saved document, the moment
 * after an edit, an undo, an example switch, New, an import and a browser that refuses the document store.
 *
 * Run: `node 🧪️leave-question.ts <base URL> block2d|block3d|block5d`
 */
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { chromium, type Page } from "playwright";

const [url, route] = process.argv.slice(2) as [string, string];
const other = route === "block2d" ? "Hexagonal Cut Concrete Forest Right" : "Nakagin Capsule";
const scratch = await mkdtemp(join(tmpdir(), "leave-"));
const browser = await chromium.launch({ channel: "chrome" });

type Sample = { t: number; state: string | null; asks: boolean };

async function ready(page: Page): Promise<void> {
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 90_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  await page.locator("[data-surface-id] canvas").first().waitFor({ timeout: 45_000 });
  await page.waitForTimeout(2500);
}

const header = (page: Page): Promise<string | null> => page.evaluate(() => document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state") ?? null);
const asks = (page: Page): Promise<boolean> => page.evaluate(() => { const event = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(event); return event.defaultPrevented; });

async function watch(page: Page): Promise<void> {
  await page.evaluate(() => {
    const w = window as unknown as { samples: Sample[]; timer: number };
    type Sample = { t: number; state: string | null; asks: boolean };
    clearInterval(w.timer);
    w.samples = [];
    const sample = () => {
      const event = new Event("beforeunload", { cancelable: true });
      window.dispatchEvent(event);
      w.samples.push({ t: Math.round(performance.now()), state: document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state") ?? null, asks: event.defaultPrevented });
    };
    w.timer = window.setInterval(sample, 10);
    new MutationObserver(() => setTimeout(sample, 0)).observe(document.body, { subtree: true, attributes: true, attributeFilter: ["data-semio-save-state"] });
  });
}

/** 📏️ Longest stretch during which the question and the header disagreed, and the states passed through. */
async function judge(page: Page, what: string, expectAsk: boolean | undefined): Promise<void> {
  const samples = await page.evaluate(() => (window as unknown as { samples: Sample[] }).samples);
  let silent = 0, needless = 0;
  for (let i = 0; i + 1 < samples.length; i++) {
    const s = samples[i]!;
    if (s.state === null) continue;
    const span = samples[i + 1]!.t - s.t;
    if (s.state !== "saved" && !s.asks) silent += span;
    if (s.state === "saved" && s.asks) needless += span;
  }
  const states = samples.map(s => `${s.state}${s.asks ? "?" : ""}`).filter((v, i, all) => v !== all[i - 1]);
  const now = { state: await header(page), asks: await asks(page) };
  const passed = silent <= 100 && needless <= 100 && (expectAsk === undefined || now.asks === expectAsk) && now.state !== null;
  console.log(`${passed ? "PASS" : "FAIL"} ${route} ${what}: now ${now.state}, asks ${now.asks}; unsaved without question ${silent} ms, saved with question ${needless} ms; passed through ${states.slice(0, 12).join(" > ")}`);
}

async function menu(page: Page, top: string, item: RegExp): Promise<void> {
  await page.getByRole("menuitem", { name: top, exact: true }).click();
  await page.getByRole("menuitem", { name: item }).first().click({ timeout: 8000 });
  await page.waitForTimeout(400);
}

async function edit(page: Page, value: string): Promise<void> {
  const name = page.getByRole("textbox", { name: "Name", exact: true }).last();
  for (let press = 0; press < 2 && !(await name.count()); press++) {
    await page.getByRole("button", { name: "Inspection", exact: true }).first().click();
    await page.waitForTimeout(600);
  }
  await name.click();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type(value);
  await page.keyboard.press("Tab");
}

async function open(refuse: boolean) {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  if (refuse) await context.addInitScript(() => {
    const real = indexedDB.open.bind(indexedDB);
    indexedDB.open = ((name: string, version?: number) => {
      if (name === "semio-local-documents") throw new DOMException("refused", "SecurityError");
      return real(name, version);
    }) as typeof indexedDB.open;
  });
  const page = await context.newPage();
  await page.goto(new URL(`/${route}/`, url).href);
  await ready(page);
  await watch(page);
  return { context, page };
}

async function leave(page: Page, expectDialog: boolean, what: string): Promise<void> {
  let dialog = "none";
  page.on("dialog", event => { dialog = event.type(); void event.dismiss().catch(() => {}); });
  await page.close({ runBeforeUnload: true });
  await new Promise(resolve => setTimeout(resolve, 2000));
  const seen = dialog === "beforeunload";
  console.log(`${seen === expectDialog ? "PASS" : "FAIL"} ${route} ${what}: closing the tab ${seen ? "asked" : "did not ask"}`);
}

async function part(what: string, run: () => Promise<void>): Promise<void> {
  try { await run(); } catch (error) { console.log(`ERROR ${route} ${what}: ${(error as Error).message.split("\n").slice(0, 2).join(" ").slice(0, 300)}`); }
}

try {
  await part("stored browser", async () => {
    const { context, page } = await open(false);
    await page.waitForTimeout(3000);
    await judge(page, "fresh untouched", false);
    await watch(page); await edit(page, "Leave one"); await page.waitForTimeout(3000);
    await judge(page, "edit", false);
    await watch(page); await page.getByRole("button", { name: "Inspection", exact: true }).first().click(); await menu(page, "Edit", /Undo/u); await page.waitForTimeout(3000);
    await judge(page, "undo", false);
    await watch(page);
    await page.getByRole("button", { name: /Example|Forest Left/u }).or(page.getByRole("combobox", { name: /Example/u })).first().click();
    await page.getByRole("option", { name: new RegExp(other, "u") }).or(page.getByRole("menuitem", { name: new RegExp(other, "u") })).first().click();
    await page.waitForTimeout(8000);
    await judge(page, "example switch", false);
    await watch(page);
    await page.keyboard.press("Alt+n");
    await page.waitForTimeout(8000);
    await judge(page, "New", undefined);
    await leave(page, (await page.isClosed()) ? false : (await header(page)) !== "saved", "after New");
    await context.close();
  });
  await part("import", async () => {
    const { context, page } = await open(false);
    const download = page.waitForEvent("download", { timeout: 30_000 });
    await menu(page, "File", /^\d?Export Document/u);
    const file = join(scratch, "own.s");
    await (await download).saveAs(file);
    await edit(page, "Before import"); await page.waitForTimeout(3000);
    await watch(page);
    const chooser = page.waitForEvent("filechooser", { timeout: 15_000 });
    await menu(page, "File", /^\d?Import Document/u);
    await (await chooser).setFiles(file);
    await page.waitForTimeout(1500);
    const discard = page.getByRole("button", { name: "Continue without saving" });
    if (await discard.isVisible()) console.log(`FAIL ${route} document import: a dialog asked before the document was replaced`);
    await page.waitForTimeout(10_000);
    await judge(page, "document import", false);
    await leave(page, false, "saved after import");
    await context.close();
  });
  await part("refused store", async () => {
    const { context, page } = await open(true);
    await page.waitForTimeout(3000);
    await judge(page, "store refused, untouched", undefined);
    await watch(page); await edit(page, "Never stored"); await page.waitForTimeout(4000);
    await judge(page, "store refused, after edit", true);
    await leave(page, true, "store refused, after edit");
    await context.close();
  });
} finally {
  await browser.close();
  await rm(scratch, { recursive: true, force: true });
}
