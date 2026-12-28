import {spawnSync} from "node:child_process";
import {mkdirSync} from "node:fs";
import {createRequire} from "node:module";
import {join, resolve} from "node:path";
import type {Download, FileChooser, Page} from "playwright";
import {launchManagedBrowser} from "./xlsx-managed-browser.ts";

/** 🧪️ Every file the editor hands out is checked as a package and as a workbook; `null` when it is sound, else why not. A journey
 * that produced a broken file fails, whatever else it shows. */
export function verifyFile(path: string): string | null {
  const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
  const run = spawnSync(python, ["-I", "-W", "ignore", join(import.meta.dir, "xlsx-verify-file.py"), path], {encoding: "utf8", timeout: 300_000});
  return run.status === 0 ? null : `${run.stdout}${run.stderr}${run.error?.message ?? ""}`.trim().slice(0, 600);
}

export const root = resolve(import.meta.dir, "../../../../../../..");
/** 📦️ Where the test code of the repository is read from: `XLSX_HARNESS_SOURCES` names a frozen copy, so that a half-landed change in live does not stop a run. */
const sources = process.env.XLSX_HARNESS_SOURCES ?? root;
const osDev = join(sources, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
export const matrix = await import(join(osDev, "🧪️tests/🧮️program-matrix/🟦️.ts"));
const {repoPlaywrightBrowsersPath} = await import(join(sources, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(root);
const browserTools = createRequire(join(osDev, "📦️packages/🟦️typescript/package.json"))("playwright") as typeof import("playwright");

export type Verdict = {step: string; status: "pass" | "fail"; detail: string};

/** 🧭 One headless shell session with notice capture, a scripted file picker, downloads and fault capture, shared by the probe and the end-to-end journey. */
export async function session(locale: "en" | "de", serve: string, out: string, launch?: import("playwright").LaunchOptions) {
  mkdirSync(out, {recursive: true});
  const {awaitBeacon, dismissIntroduction, seatLocale, readShell, unfoldActionsRail, clickUncovered} = matrix;
  const windowIds = matrix.windowIds as (page: Page) => Promise<string[]>;
  const wasmFlags = process.env.SEMIO_XLSX_TEST_LOW_MEMORY === "1" ? ["--js-flags=--liftoff-only --wasm-lazy-compilation"] : [];
  const engine = process.env.XLSX_BROWSER_ENGINE ?? "chromium";
  if (engine !== "chromium" && engine !== "firefox" && engine !== "webkit") throw Error("Unknown XLSX browser engine");
  const args = engine === "chromium" ? [...wasmFlags, "--use-angle=swiftshader", "--in-process-gpu", "--disable-accelerated-2d-canvas"] : [];
  const browser = await launchManagedBrowser(browserTools[engine], { args, env: {...process.env}, ...launch });
  const page: Page = await browser.newPage({...(process.env.XLSX_TOUCH ? {viewport: {width: Number(process.env.XLSX_TOUCH) > 100 ? Number(process.env.XLSX_TOUCH) : 390, height: 844}, hasTouch: true, isMobile: true} : {viewport: {width: 1600, height: 1000}}), acceptDownloads: true, locale: locale === "de" ? "de-DE" : "en-US"});
  await page.addInitScript(() => {
    const events: string[] = [];
    (window as unknown as {__notices: string[]}).__notices = events;
    const seen = new WeakMap<Element, string>();
    new MutationObserver(() => { for (const el of document.querySelectorAll("[data-semio-transient-notice]")) { const text = `${el.getAttribute("data-notice-code") ?? ""}|${(el.textContent ?? "").trim()}`; if (seen.get(el) !== text) { seen.set(el, text); events.push(text); } } }).observe(document, {childList: true, subtree: true, attributes: true, characterData: true});
  });
  page.setDefaultNavigationTimeout(180_000);
  const downloads: Download[] = [], faults: string[] = [], verdicts: Verdict[] = [];
  const picker: {next: Uint8Array | null; name: string; chosenAt: number} = {next: null, name: "", chosenAt: 0};
  page.on("download", d => downloads.push(d));
  page.on("console", async m => { if (m.type() === "error" && /\[os-shell\]/.test(m.text())) { const args = await Promise.all(m.args().map(a => a.evaluate((v: any) => (v instanceof Error ? v.name + ": " + v.message + " " + (v.stack ?? "").slice(0, 400) : String(v))).catch(() => "?"))); console.log(`[e2e ${locale}] shell-error ${m.text().slice(0, 200)} :: ${args.slice(1).join(" | ").slice(0, 700)}`); } });
  const consoleLog = process.env.XLSX_CONSOLE_LOG;
  if (consoleLog) { const {appendFileSync} = await import("node:fs"); page.on("console", m => { const t = m.text(); if (!t.startsWith("[stallprobe]")) appendFileSync(consoleLog, `${new Date().toISOString()} ${m.type()}: ${t.slice(0, 2000)}\n`); }); }
  page.on("pageerror", error => {
    faults.push("pageerror: " + error.message.slice(0, 300));
    console.error(`[e2e ${locale}] pageerror ${(error.stack || error.message).slice(0, 1200)}`);
  });
  page.on("crash", () => { faults.push("page crashed"); console.log(`[e2e ${locale}] page crashed ${new Date().toISOString()}`); });
  browser.on("disconnected", () => console.log(`[e2e ${locale}] browser disconnected ${new Date().toISOString()}`));
  page.on("console", message => {
    if (/command stalled.*(?:ingress|stage|command)/iu.test(message.text())) console.log(`[e2e ${locale}] ${message.text().slice(0, 1200)}`);
  });
  page.on("console", m => { const t = m.text(); if (/unreachable|trapped|panicked|Uncaught|dispatch-failed|refused:/i.test(t)) { if (/instance-(?:sealed|retired)\b/.test(t)) console.log(`[e2e ${locale}] tolerated ${new Date().toISOString()} ${t.slice(0, 260)}`); else faults.push(`${m.type()}: ${t.slice(0, 300)}`); } });
  page.on("filechooser", (c: FileChooser) => { const bytes = picker.next; picker.next = null; picker.chosenAt = performance.now(); void c.setFiles(bytes === null ? [] : [{name: picker.name, mimeType: "application/octet-stream", buffer: Buffer.from(bytes)}]); });
  const record = (step: string, ok: boolean, detail: string) => { verdicts.push({step, status: ok ? "pass" : "fail", detail}); console.log(`[e2e ${locale}] ${ok ? "PASS" : "FAIL"} ${step}: ${detail}`); return ok; };
  const notices = (): Promise<string[]> => page.evaluate(() => (window as unknown as {__notices: string[]}).__notices ?? []);
  const shot = (name: string) => page.screenshot(process.env.XLSX_SHOT_SMALL ? {path: join(out, `${name}.jpg`), type: "jpeg", quality: 45, scale: "css"} : {path: join(out, `${name}.png`)}).catch(() => undefined);
  async function waitFor<T>(ms: number, probe: () => Promise<T | null | false | undefined>): Promise<T | null> {
    const end = Date.now() + ms;
    while (Date.now() < end) { const v = await probe(); if (v) return v as T; await page.waitForTimeout(300); }
    return null;
  }
  const commandPanelOpen = () => page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])').first().isVisible().catch(() => false);
  const commandRow = (id: string) => page.locator(`[id^="command."][id$=".${id}"]:not([id^="command.category."])`).first();
  async function findCommand(id: string) {
    if (!(await commandPanelOpen())) { await clickUncovered(page, '[id="framework.category.command"]'); await page.waitForTimeout(1_200); }
    const categories = await page.evaluate(() => [...document.querySelectorAll('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])')].map(e => e.id));
    for (const category of categories) {
      if (await commandRow(id).isVisible().catch(() => false)) return true;
      await page.evaluate(c => (document.getElementById(c) as HTMLElement | null)?.click(), category);
      await page.waitForTimeout(500);
    }
    return commandRow(id).isVisible().catch(() => false);
  }
  const closeCommandPanel = async () => { if (await commandPanelOpen()) { await page.evaluate(() => (document.getElementById("framework.category.command") as HTMLElement | null)?.click()); await page.waitForTimeout(500); } };
  const railHas = async (id: string) => {
    await unfoldActionsRail(page).catch(() => undefined);
    if ((await readShell(page)).actions.includes(`action.${id}`)) return true;
    const found = await findCommand(id);
    await closeCommandPanel();
    return found;
  };
  const clickAppCommand = async (id: string, keepOpen = false) => {
    if (!(await findCommand(id))) return false;
    await commandRow(id).click({timeout: 8_000}).catch(() => commandRow(id).click({force: true}));
    await page.waitForTimeout(500);
    if (!keepOpen) await closeCommandPanel();
    return true;
  };
  /** 📱️ On a phone layout there is no command entry: File actions are reached through the compact menu. */
  const phoneMenu = async (item: RegExp) => {
    await page.locator('[id="ui.menuBar.compact"]').first().tap({ timeout: 15_000 });
    await page.getByRole("menuitem", { name: /File|Datei/u }).first().tap({ timeout: 15_000 });
    await page.getByRole("menuitem", { name: item }).first().tap({ timeout: 15_000 });
  };
  const phoneItems: Readonly<Record<string, RegExp>> = { openArtifactFile: /Open File|Datei öffnen/u, saveArtifactFile: /Save File|Datei speichern/u };
  const clickAction = async (id: string, keepOpen = false) => {
    if (process.env.XLSX_TOUCH && phoneItems[id]) return phoneMenu(phoneItems[id]!);
    await unfoldActionsRail(page).catch(() => undefined);
    if ((await readShell(page)).actions.includes(`action.${id}`)) { await clickUncovered(page, `[data-slot="window-action-pane"] [id="action.${id}"]`); return; }
    await clickAppCommand(id, keepOpen);
  };
  const clearNotices = () => page.evaluate(() => { for (const el of document.querySelectorAll("[data-semio-transient-notice]")) el.querySelector("button")?.click(); });
  async function settleOpen(before: string[], seen: number, minimumWindows: number, primaryApp?: string) {
    const opened = await waitFor(120_000, async () => {
      const notes = (await notices()).slice(seen);
      if (notes.some(n => n.startsWith("shell.documentTransfer.file-opened|"))) {
        const ids = [...new Set(await windowIds(page))];
        const windows = primaryApp === undefined ? ids.filter(id => !before.includes(id)) : ids;
        const correctApp = primaryApp === undefined
          || await page.locator(`[id="playground.navbar.roles.editor"][data-app-id=${JSON.stringify(primaryApp)}]`).isVisible();
        if (correctApp && windows.length >= minimumWindows) return {opened: windows as string[], notes};
      }
      if (notes.some(n => n.startsWith("shell.openFile.") || n.startsWith("shell.documentTransfer.file-open-failed|"))) return {opened: [] as string[], notes};
      return null;
    });
    return opened ?? {opened: [] as string[], notes: (await notices()).slice(seen)};
  }
  async function spawnFromPalette(query: string, itemId: string, minimumWindows = 1) {
    const before = await windowIds(page);
    await dismissIntroduction(page);
    await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    const input = page.locator("[role='dialog'] [data-slot='command-input']").first();
    await input.waitFor({state: "visible", timeout: 15_000}).catch(() => undefined);
    await input.fill(query);
    const item = page.locator(`[data-slot="command-item"][data-command-item-id="${itemId}"]`).first();
    await item.waitFor({state: "visible", timeout: 8_000}).catch(() => undefined);
    if ((await item.count()) === 0) { await page.keyboard.press("Escape"); return [] as string[]; }
    await item.click({timeout: 8_000}).catch(() => item.click({force: true}));
    const fresh = await waitFor(120_000, async () => {
      const windows = [...new Set(await windowIds(page))].filter(id => !before.includes(id));
      return windows.length >= minimumWindows ? windows : null;
    });
    await page.waitForTimeout(3_000);
    return fresh ?? [];
  }
  async function openViaPicker(bytes: Uint8Array, name: string, minimumWindows = 1, primaryApp?: string) {
    let bootstrap: string[] = [];
    if (primaryApp === undefined && !(await railHas("openArtifactFile"))) {
      bootstrap = await spawnFromPalette("xlsx", `spawn.stdio-office.s.stdio.xlsx@ecma-376/${process.env.XLSX_DIALECT ?? "transitional"}#editor`);
    }
    const before = await windowIds(page), seen = (await notices()).length;
    picker.next = bytes; picker.name = name;
    if (primaryApp === undefined) await clickAction("openArtifactFile");
    else if (process.env.XLSX_TOUCH) await phoneMenu(phoneItems.openArtifactFile!);
    else if (!(await clickAppCommand("openArtifactFile"))) throw new Error("Open File is missing from the app command panel.");
    const result = await settleOpen(before, seen, minimumWindows, primaryApp);
    return {...result, bootstrap, chosenAt: picker.chosenAt};
  }
  async function closeWindows(ids: string[]) {
    for (const id of ids) {
      const clicked = await waitFor(10_000, () => page.evaluate(wid => {
        const tab = [...document.querySelectorAll('[data-slot="mode-dock-tab"]')].find(el => el.getAttribute("data-window-id") === wid);
        const close = tab?.querySelector('[data-slot="mode-dock-tab-close"]') ?? tab?.parentElement?.querySelector('[data-slot="mode-dock-tab-close"]');
        if (!(close instanceof HTMLElement)) return false;
        close.click();
        return true;
      }, id));
      if (clicked) await waitFor(15_000, async () => !(await windowIds(page)).includes(id));
    }
  }
  async function download(trigger: () => Promise<void>, path: string, timeout = 90_000) {
    const cursor = downloads.length, seen = (await notices()).length;
    await trigger();
    await waitFor(timeout, async () => downloads.length > cursor);
    const dl = downloads[cursor];
    if (!dl) return {ok: false as const, notes: (await notices()).slice(seen), stalls: await page.locator("[data-semio-command-stall-id]").allTextContents()};
    await dl.saveAs(path);
    const broken = verifyFile(path);
    if (broken !== null) {
      record("file-integrity", false, broken);
      return {ok: false as const, notes: [`the downloaded file is corrupt: ${broken}`], stalls: [] as string[]};
    }
    return {ok: true as const, name: dl.suggestedFilename(), path, notes: (await notices()).slice(seen)};
  }
  const settingsOpen = () => page.evaluate(() => [...document.querySelectorAll('[id^="framework.settings.driver"]')].some(e => (e as HTMLElement).offsetParent !== null));
  async function boot() {
    await page.goto(serve, {waitUntil: "commit"});
    const beacon = await awaitBeacon(page, Date.now() + 300_000);
    record("boot", !!beacon?.startsWith("ready"), String(beacon));
    if (!beacon?.startsWith("ready")) throw new Error("shell not ready");
    await dismissIntroduction(page);
    if (!(await page.evaluate(() => document.documentElement.lang)).startsWith(locale)) await seatLocale(page, locale);
    await page.waitForTimeout(500);
    for (let attempt = 0; attempt < 4 && (await settingsOpen()); attempt += 1) { await clickUncovered(page, '[id="framework.settings"]').catch(() => undefined); await page.waitForTimeout(1_000); }
    record("settings-closed", !(await settingsOpen()), "settings panel closed after seating the locale");
    const lang = await page.evaluate(() => document.documentElement.lang);
    record("locale", lang.startsWith(locale), `html.lang=${lang}`);
  }
  const offer = (bytes: Uint8Array, name: string) => { picker.next = bytes; picker.name = name; };
  return {offer, browser, page, downloads, faults, verdicts, record, notices, shot, waitFor, railHas, clickAction, clickAppCommand, closeCommandPanel, clearNotices, openViaPicker, closeWindows, download, boot, spawnFromPalette, windowIds: () => windowIds(page)};
}
