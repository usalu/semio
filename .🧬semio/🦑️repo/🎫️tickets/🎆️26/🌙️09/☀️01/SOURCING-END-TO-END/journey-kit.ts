import { strict as assert } from "node:assert";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { createRequire } from "node:module";
import { join } from "node:path";
import type { Browser, Locator, Page } from "playwright";

/** 🧰️ Shared kit of the sourcing browser journeys: Playwright from the repo browser path, the localized labels, one locale session with console-fault recording, per-step verdicts with screenshots, and a runner that writes `<name>.json` under `🗑️generated/journey`.
 * @see ./sourcing-journey.ts */

export const root = process.cwd();
const osDev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
export const url = process.env.SOURCING_URL ?? "http://127.0.0.1:6081/";
export const out = process.env.JOURNEY_ARTIFACTS ?? join(import.meta.dir, "🗑️generated", "journey");
export const languages = process.argv.slice(2).length > 0 ? process.argv.slice(2) : ["en", "de"];
assert.ok(languages.every(language => language === "en" || language === "de"), "Journeys support only en and de");
const { ensureRepositoryBrowserPathV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts"));
export const { awaitBeacon, dismissIntroduction } = await import(join(root, osDev, "🧪️tests/🧮️program-matrix/🟦️.ts"));
const require = createRequire(join(root, osDev, "📦️packages/🟦️typescript/package.json"));
ensureRepositoryBrowserPathV1(root, process.env);
export const { chromium } = require("playwright") as typeof import("playwright");
await mkdir(out, { recursive: true });

export type Verdict = { step: string; pass: boolean; evidence: Record<string, unknown> };
export const verdicts: Verdict[] = [];
export const text = {
  en: { pool: "Pool", curated: "Curated", preview: "Preview", grid: "Grid", search: "Search", minimum: "Minimum availability", remove: "Remove", curate: "Curate", availability: "Availability", name: "Name", noSelection: "No selection", increase: "Increase Curated", increaseCount: "Increase Count", moduleSlabs: "Slabs", typology: "Typology", allTypologies: "All Typologies" },
  de: { pool: "Pool", curated: "Kuratiert", preview: "Vorschau", grid: "Raster", search: "Suchen", minimum: "Mindestverfügbarkeit", remove: "Entfernen", curate: "Kuratieren", availability: "Verfügbarkeit", name: "Name", noSelection: "Keine Auswahl", increase: "Erhöhen Kuratiert", increaseCount: "Erhöhen Anzahl", moduleSlabs: "Slabs", typology: "Typologie", allTypologies: "Alle Typologien" },
} as const;
export const kinds = ["Glulam GL24h 200×400", "KVH C24 100×200", "Steel IPE 200", "Steel HEA 160", "Casement Window 100×120", "Fixed Window 150×150", "Tilt & Turn Window 120×140", "Concrete Slab 240mm", "CLT Slab 160mm", "Hollow Core Slab 265mm"];
export const reuse = "Hexagonal Cut Concrete Forest";
/** 🗣️ The demo stock names the editor shows per language (English document names, German catalog names); `reuse` is the common prefix of both reuse rows. */
export const stockNames = {
  en: { kinds, reuse, reuseRows: ["Hexagonal Cut Concrete Forest Left", "Hexagonal Cut Concrete Forest Right"] },
  de: { kinds: ["Brettschichtholz GL24h 200×400", "Konstruktionsvollholz C24 100×200", "Stahl IPE 200", "Stahl HEA 160", "Drehflügelfenster 100×120", "Festverglasung 150×150", "Dreh-Kipp-Fenster 120×140", "Betondecke 240 mm", "BSP-Decke 160 mm", "Hohlkörperdecke 265 mm"], reuse: "Sechseckig geschnittener Betonwald", reuseRows: ["Sechseckig geschnittener Betonwald links", "Sechseckig geschnittener Betonwald rechts"] },
} as const;
const allEnglish = [...kinds, "Hexagonal Cut Concrete Forest Left", "Hexagonal Cut Concrete Forest Right"];
const allGerman = [...stockNames.de.kinds, ...stockNames.de.reuseRows];
export const BAD = /program load failed sourcing|plugin\.descriptor-invalid|ui\.fixed-capacity|program module unavailable sourcing|Plugin Recovery/u;
export const DEBUG = /\[DEBUG\]/u;
export const incidents: string[] = [];
const sessions: { language: string; faults: string[] }[] = [];

/** 🚨️ Names who ended the browser: the last warden cancellation of this runner or its browser tree, read from the warden log, or the page's own crash. */
async function wardenCancellation(): Promise<string> {
  const log = await readFile(join(homedir(), "Library/Caches/semio/host-capacity/warden/warden.log"), "utf8").catch(() => "");
  const line = log.split("\n").reverse().find(entry => entry.startsWith("[warden] cancelled") && entry.includes(`pid ${process.pid} `));
  return line ? `warden: ${line.slice(0, 400)}` : "warden: no cancellation of this runner in the log";
}
/** 🚨️ Records one browser-loss incident once, with its cause evidence. */
async function lost(what: string) {
  incidents.push(`${new Date().toISOString()} ${what}; ${await wardenCancellation()}`);
}

/** 🪟️ One browser session in one locale with console-fault recording and per-step verdicts. */
export async function session(browser: Browser, language: "en" | "de") {
  const context = await browser.newContext({ locale: language === "en" ? "en-US" : "de-DE", viewport: { width: 1800, height: 1100 } });
  const page = await context.newPage();
  const faults: string[] = [];
  sessions.push({ language, faults });
  page.on("crash", () => { faults.push("crash: page renderer crashed"); void lost(`${language}: page crash event (renderer died)`); });
  page.on("pageerror", error => faults.push(`pageerror: ${error.message}`.slice(0, 400)));
  page.on("console", message => { if (!DEBUG.test(message.text()) && (message.type() === "error" || BAD.test(message.text()))) faults.push(`${message.type()}: ${message.text()}`.slice(0, 400)); });
  const t = text[language];
  const names_ = stockNames[language];
  const n = (english: string) => language === "en" ? english : allGerman[allEnglish.indexOf(english)] ?? english;
  const shot = (name: string) => page.screenshot({ path: join(out, `${process.env.JOURNEY ?? "journey"}-${language}-${name}.png`) });
  const panel = (name: string) => page.getByRole("tabpanel", { name, exact: true });
  const pool = () => panel(t.pool);
  const curated = () => panel(t.curated);
  const preview = () => panel(t.preview);
  const rowIn = (scope: Locator, name: string) => scope.getByRole("row").filter({ hasText: name }).first();
  const countIn = (scope: Locator, name: string) => rowIn(scope, name).getByRole("spinbutton").first();
  const names = async (scope: Locator) => scope.locator("tbody tr").evaluateAll(rows => rows.map(row => row.querySelector("td")?.textContent?.replace(/^\s*(Drag to window|Verschieben)\s*/u, "").trim() ?? ""));
  const body = () => page.evaluate(() => document.body.innerText);
  const settle = (ms = 700) => page.waitForTimeout(ms);
  const eventually = async (check: () => Promise<void>, timeout = 10_000) => {
    const deadline = Date.now() + timeout;
    for (;;) { try { return await check(); } catch (error) { if (Date.now() > deadline) throw error; await page.waitForTimeout(250); } }
  };
  const step = async (name: string, run: () => Promise<Record<string, unknown>>) => {
    const before = faults.length;
    let verdict: Verdict;
    try { verdict = { step: `${language}: ${name}`, pass: true, evidence: await run() }; }
    catch (error) { verdict = { step: `${language}: ${name}`, pass: false, evidence: { error: String(error).slice(0, 1200) } }; }
    await shot(`${verdicts.length}`).catch(() => undefined);
    const fresh = faults.slice(before);
    if (fresh.some(line => line.startsWith("pageerror: ") || BAD.test(line))) verdict.pass = false;
    verdict.evidence.faults = fresh.slice(0, 6);
    verdicts.push(verdict);
  };
  return { context, page, faults, t, kinds: [...names_.kinds], reuse: names_.reuse, n, shot, pool, curated, preview, rowIn, countIn, names, body, settle, eventually, step };
}

/** 📣️ Starts recording every transient notice (`data-notice-code`) the page ever shows, so a short-lived refusal is still provable after it faded. */
export async function recordNotices(page: Page) {
  await page.evaluate(() => {
    const seen: Record<string, string> = {};
    (window as unknown as { __notices: Record<string, string> }).__notices = seen;
    const scan = () => document.querySelectorAll("[data-notice-code]").forEach(element => { const text = (element.textContent ?? "").trim(); if (text) seen[element.getAttribute("data-notice-code")!] = text; });
    new MutationObserver(scan).observe(document.body, { subtree: true, childList: true, characterData: true });
    scan();
  });
}

/** 📣️ The notices recorded by {@link recordNotices}, as `{ code: text }`. */
export const noticesSeen = (page: Page) => page.evaluate(() => ({ ...(window as unknown as { __notices?: Record<string, string> }).__notices }));

/** 🪟️ The part of a Grid pane a pointer gesture can start and end in: the pane box spans the whole viewport under the navbar and footer, so the window's Actions chip row above and its utility bar below are excluded. */
export async function gridArea(grid: Locator) {
  const box = (await grid.boundingBox())!;
  return { x: box.x, y: box.y + 100, width: box.width, height: box.height - 230 };
}

/** 🎛️ The footer Command panel category tab (`command.category.<category>`) of every verb the sourcing editor offers as a Command; document and transfer verbs are no window Actions any more. */
export const commandCategories = { curationSetCount: "document", stockFromCatalogue: "document", setActiveExample: "document", exportArtifactDocument: "transfer", importArtifactDocument: "transfer", saveArtifactFile: "transfer", openArtifactFile: "transfer" } as const;
export type CommandId = keyof typeof commandCategories;
export const isCommand = (id: string): id is CommandId => id in commandCategories;

/** 🎛️ Drives the footer Command panel through its accessible controls: opens the panel, returns from a staged form, selects the category tab and presses the command row; {@link commandForm} fills and executes a staged form.
 * @see ./journey-kit.ts */
export function commandKit(page: Page, settle: (ms?: number) => Promise<void>, eventually: (check: () => Promise<void>, timeout?: number) => Promise<unknown>) {
  const row = (id: string) => page.locator(`[id^="command."][id$=".${id}"]:not([id^="command.category."])`).first();
  const visible = (selector: string) => page.locator(selector).first().isVisible().catch(() => false);
  const execute = (id: string) => page.locator(`[id^="command-"][id$=".${id}-execute"]`).first();
  const open = async (id: CommandId) => {
    const tab = `[id="command.category.${commandCategories[id]}"]`;
    if (!(await visible(tab))) await page.locator('[id="framework.category.command"]').click();
    await eventually(async () => assert.ok(await visible(tab), `Command panel category ${commandCategories[id]} not visible`));
    if (!(await row(id).isVisible()) && !(await execute(id).isVisible())) await page.locator(tab).click();
    await eventually(async () => assert.ok(await row(id).isVisible() || await execute(id).isVisible(), `command ${id} not listed in ${commandCategories[id]}`));
    if (await execute(id).isVisible()) return;
    await row(id).click();
    await settle(900);
  };
  const offered = () => page.evaluate(() => [...document.querySelectorAll('[id^="command."][role=treeitem], [id^="command-"][id$="-execute"]')].filter(element => !element.id.includes(".arg.") && !element.id.startsWith("command.category.")).map(element => element.id.replace(/^command[.-]app\..*#[a-z]+\./u, "").replace(/-execute$/u, "")));
  const list = async (category: string) => {
    const tab = `[id="command.category.${category}"]`;
    if (!(await visible(tab))) await page.locator('[id="framework.category.command"]').click();
    await eventually(async () => assert.ok(await visible(tab), `Command panel category ${category} not visible`));
    const known = Object.entries(commandCategories).filter(([, name]) => name === category).map(([id]) => id);
    if (!(await offered()).some(id => known.includes(id))) await page.locator(tab).click();
    await eventually(async () => assert.ok((await offered()).some(id => known.includes(id)), `Command panel category ${category} lists none of ${known}`));
    return offered();
  };
  const commandForm = async (id: CommandId, args: Record<string, string | number>) => {
    await open(id);
    await eventually(async () => assert.ok(await execute(id).isVisible(), `no staged form for ${id}`));
    const field = (name: string) => page.locator(`[id^="command."][id$=".${id}.arg.${name}.input"]`).first();
    for (const input of await page.locator(`input[id^="command."][id*=".${id}.arg."][id$=".input"]`).all()) {
      const name = /\.arg\.(.+)\.input$/u.exec((await input.getAttribute("id"))!)![1]!;
      if (!(name in args)) await input.fill("");
    }
    for (const [name, value] of Object.entries(args)) {
      if ((await field(name).getAttribute("role")) === "combobox") { await field(name).click(); await page.getByRole("option").nth(Number(value)).click(); }
      else await field(name).fill(String(value));
    }
    await settle(300);
    await execute(id).click();
    await settle(1200);
  };
  const focused = () => page.evaluate(() => { const element = document.activeElement as HTMLElement | null; return { id: element?.id ?? "", role: element?.getAttribute("role") ?? "", name: (element?.innerText ?? "").replace(/\s+/gu, " ").trim() }; });
  const keyboardOpen = async (id: CommandId) => {
    const category = commandCategories[id], tab = `[id="command.category.${category}"]`;
    if (!(await visible(tab))) { await page.locator('[id="framework.category.command"]').focus(); await page.keyboard.press("Enter"); }
    await eventually(async () => assert.ok(await visible(tab), `Command panel category ${category} not visible`));
    if (!(await row(id).isVisible()) && !(await execute(id).isVisible())) {
      await page.locator(tab).focus();
      await page.keyboard.press("Enter");
    }
    await eventually(async () => assert.ok(await row(id).isVisible() || await execute(id).isVisible(), `command ${id} not listed in ${category}`));
    if (await execute(id).isVisible()) return focused();
    await page.locator('[id^="command.app"][role=treeitem][tabindex="0"]').first().focus();
    await page.keyboard.press("Home");
    for (let step = 0; step < 12 && !(await focused()).id.endsWith(`.${id}`); step++) { await page.keyboard.press("ArrowDown"); await settle(150); }
    const reached = await focused();
    assert.ok(reached.id.endsWith(`.${id}`), `the arrow keys never reached ${id}: ${JSON.stringify(reached)}`);
    await page.keyboard.press("Enter");
    await settle(900);
    return reached;
  };
  return { open, list, keyboardOpen, commandForm, row, execute };
}

/** 📎️ Attaches `folder` through the sync status menu and waits for the first sync; a folder remembered by an earlier step is forgotten first. */
export async function attachFolder(s: { page: Page; settle: (ms?: number) => Promise<void> }, folder: string) {
  const forget = s.page.locator("#s-folder-forget");
  if (await forget.count() > 0) { await forget.click(); await s.settle(1500); }
  const group = s.page.locator("[id='ui.utilities.group.sync']"), entry = s.page.locator("[id='framework.sync.folder']"), path = s.page.locator("[id='framework.sync.folder.path']");
  if (!(await path.isVisible())) {
    if (!(await entry.isVisible())) {
      if (!(await group.isVisible())) await s.page.locator("#s-sync-status").click();
      await group.click();
    }
    await entry.click();
  }
  await path.fill(folder);
  await s.page.getByRole("button", { name: /^(Attach|Verbinden)$/u }).click();
  await s.settle(2500);
}

/** 🏁️ Runs one journey per requested language in a fresh browser, writes `<name>.json` of all verdicts and sets the exit code. */
export async function runJourneys(name: string, journey: (browser: Browser, language: "en" | "de") => Promise<void>) {
  const firstSession = sessions.length;
  const browser = await chromium.launch();
  let closing = false;
  browser.on("disconnected", () => { if (!closing) void lost("browser disconnected (process gone, not closed by the journey)"); });
  try {
    for (const language of languages) await journey(browser, language as "en" | "de").catch(error => verdicts.push({ step: `${language}: journey`, pass: false, evidence: { error: String(error).slice(0, 1500) } }));
  } finally {
    closing = true;
    await browser.close().catch(() => undefined);
    for (const { language, faults } of sessions.slice(firstSession)) {
      const pageerrors = faults.filter(line => line.startsWith("pageerror: "));
      if (pageerrors.length) verdicts.push({ step: `${language}: page errors`, pass: false, evidence: { faults: pageerrors } });
    }
    if (incidents.length > 0) verdicts.push({ step: "browser: lost during the journey", pass: false, evidence: { incidents } });
    if (verdicts.length === 0) verdicts.push({ step: "journey: no steps ran", pass: false, evidence: {} });
    await writeFile(join(out, `${name}.json`), `${JSON.stringify(verdicts, null, 2)}\n`);
  }
  for (const verdict of verdicts) console.log(`${verdict.pass ? "PASS" : "FAIL"} ${verdict.step}`);
  process.exitCode = verdicts.every(verdict => verdict.pass) ? 0 : 1;
}
export { assert, join, writeFile };
export type { Browser, Locator, Page };
