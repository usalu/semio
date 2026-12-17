import {mkdirSync} from "node:fs";
import {createRequire} from "node:module";
import {basename, join, resolve} from "node:path";
import {verifyOfficeCore} from "./xlsx-browser-office-core.ts";
import type {Download, FileChooser, Page, Response as BrowserResponse} from "playwright";

export const root = resolve(import.meta.dir, "../../../../../../..");
const osDev = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
export const matrix = await import(join(osDev, "🧪️tests/🧮️program-matrix/🟦️.ts"));
const {ensureRepositoryBrowserPathV1} = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts"));
ensureRepositoryBrowserPathV1(root, process.env);
const {chromium} = createRequire(join(osDev, "📦️packages/🟦️typescript/package.json"))("playwright") as typeof import("playwright");

export type Verdict = {step: string; status: "pass" | "fail"; detail: string};

/** 🧭 One headless shell session with notice capture, a scripted file picker, downloads and fault capture, shared by the probe and the end-to-end journey. */
export async function session(locale: "en" | "de", serve: string, out: string, launch?: import("playwright").LaunchOptions, device?: Pick<import("playwright").BrowserContextOptions, "viewport" | "isMobile" | "hasTouch">) {
  mkdirSync(out, {recursive: true});
  const {awaitBeacon, dismissIntroduction, seatLocale, windowIds, readShell, unfoldActionsRail, clickUncovered} = matrix;
  const wasmFlags = process.env.SEMIO_XLSX_TEST_LOW_MEMORY === "1" ? "--experimental-wasm-jspi --liftoff-only --wasm-lazy-compilation" : "--experimental-wasm-jspi";
  const browser = await chromium.launch({
    ...launch,
    args: [`--js-flags=${wasmFlags}`, "--use-angle=swiftshader", "--in-process-gpu", "--disable-accelerated-2d-canvas", ...(launch?.args ?? [])],
    env: {...process.env, ...launch?.env},
  });
  const page: Page = await browser.newPage({viewport: {width: 1600, height: 1000}, ...device, acceptDownloads: true, locale: locale === "de" ? "de-DE" : "en-US"});
  const diagnostics = process.env.SEMIO_XLSX_TEST_DIAGNOSTICS === "1";
  await page.addInitScript(diagnostics => {
    if (diagnostics && location.protocol.startsWith("http")) localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1");
    const events: string[] = [];
    (window as unknown as {__notices: string[]}).__notices = events;
    const seen = new WeakMap<Element, string>();
    new MutationObserver(() => { for (const el of document.querySelectorAll("[data-semio-transient-notice]")) { const text = `${el.getAttribute("data-notice-code") ?? ""}|${(el.textContent ?? "").trim()}`; if (seen.get(el) !== text) { seen.set(el, text); events.push(text); } } }).observe(document, {childList: true, subtree: true, attributes: true, characterData: true});
  }, diagnostics);
  if (diagnostics) {
    page.on("console", message => {
      const line = message.text();
      if (/xlsx-create-array|create-array-formula|command stalled|completion-unconfirmed|more-work streak|typed.operation|publication stall/iu.test(line)) {
        console.log(`[e2e trace] ${line.slice(0, 1800)}`);
      }
    });
  }
  page.setDefaultNavigationTimeout(180_000);
  const downloads: Download[] = [], faults: string[] = [], verdicts: Verdict[] = [];
  const picker: {next: Uint8Array | null; name: string} = {next: null, name: ""};
  page.on("download", d => downloads.push(d));
  page.on("console", async m => { if (m.type() === "error" && /\[os-shell\]/.test(m.text())) { const args = await Promise.all(m.args().map(a => a.evaluate((v: any) => (v instanceof Error ? v.name + ": " + v.message + " " + (v.stack ?? "").slice(0, 400) : String(v))).catch(() => "?"))); console.log(`[e2e ${locale}] shell-error ${m.text().slice(0, 200)} :: ${args.slice(1).join(" | ").slice(0, 700)}`); } });
  page.on("pageerror", error => {
    const diagnostic = "pageerror: " + error.message.slice(0, 600);
    faults.push(diagnostic);
    console.log(`[e2e ${locale}] ${diagnostic}`);
  });
  page.on("requestfailed", request => {
    const url = new URL(request.url());
    if (url.origin === new URL(serve).origin) {
      console.log(`[e2e ${locale}] request failed ${url.pathname}: ${request.failure()?.errorText ?? "unknown"}`);
    }
  });
  const officeCore = process.env.XLSX_OFFICE_CORE_WASM;
  const origin = new URL(serve).origin;
  let officeResponse: BrowserResponse | undefined;
  page.on("response", response => {
    const url = new URL(response.url());
    if (officeCore && response.ok() && url.origin === origin && url.pathname.split("/").at(-1) === encodeURIComponent(basename(officeCore))) officeResponse = response;
    if (response.status() >= 400 && url.origin === origin) {
      console.log(`[e2e ${locale}] HTTP ${response.status()} ${url.pathname}`);
    }
  });
  page.on("console", message => {
    if (/command stalled.*(?:ingress|stage|command)/iu.test(message.text())) console.log(`[e2e ${locale}] ${message.text().slice(0, 1200)}`);
  });
  page.on("console", m => { const t = m.text(); if (/unreachable|trapped|panicked|Uncaught|dispatch-failed|refused:/i.test(t)) { if (/instance-(?:sealed|retired)\b/.test(t)) console.log(`[e2e ${locale}] tolerated ${new Date().toISOString()} ${t.slice(0, 260)}`); else faults.push(`${m.type()}: ${t.slice(0, 300)}`); } });
  page.on("filechooser", (c: FileChooser) => { const bytes = picker.next; picker.next = null; void c.setFiles(bytes === null ? [] : [{name: picker.name, mimeType: "application/octet-stream", buffer: Buffer.from(bytes)}]); });
  const record = (step: string, ok: boolean, detail: string) => { verdicts.push({step, status: ok ? "pass" : "fail", detail}); console.log(`[e2e ${locale}] ${ok ? "PASS" : "FAIL"} ${step}: ${detail}`); return ok; };
  const notices = (): Promise<string[]> => page.evaluate(() => (window as unknown as {__notices: string[]}).__notices ?? []);
  const shot = (name: string) => page.screenshot({path: join(out, `${name}.png`)}).catch(() => undefined);
  async function waitFor<T>(ms: number, probe: () => Promise<T | null | false | undefined>): Promise<T | null> {
    const end = Date.now() + ms;
    while (Date.now() < end) { const v = await probe(); if (v) return v as T; await page.waitForTimeout(300); }
    return null;
  }
  const commandPanelOpen = () => page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])').first().isVisible().catch(() => false);
  const commandRow = (id: string) => page.locator(`[id^="command."][id$=".${id}"]:not([id^="command.category."])`).first();
  const commandToggle = page.locator('[id="framework.category.command"]').first();
  const mobilePanel = page.locator('[id="ui.mobilePanel.toggle"]');
  let openedMobilePanel = false;
  async function findCommand(id: string) {
    if (!(await commandPanelOpen())) {
      if (device?.hasTouch && !(await commandToggle.isVisible()) && await mobilePanel.isVisible()) {
        await mobilePanel.tap();
        openedMobilePanel = true;
      }
      if (!(await commandToggle.isVisible())) return false;
      if (device?.hasTouch) await commandToggle.tap();
      else await clickUncovered(page, '[id="framework.category.command"]');
      await page.waitForTimeout(1_200);
    }
    const categories = await page.evaluate(() => [...document.querySelectorAll('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])')].map(e => e.id));
    for (const category of categories) {
      if (await commandRow(id).isVisible().catch(() => false)) return true;
      await page.evaluate(c => (document.getElementById(c) as HTMLElement | null)?.click(), category);
      await page.waitForTimeout(500);
    }
    return commandRow(id).isVisible().catch(() => false);
  }
  const closeCommandPanel = async () => {
    if (await commandPanelOpen()) {
      await page.evaluate(() => (document.getElementById("framework.category.command") as HTMLElement | null)?.click());
      await page.waitForTimeout(500);
    }
    if (openedMobilePanel) {
      openedMobilePanel = false;
      if (await mobilePanel.getAttribute("aria-pressed") === "true") await mobilePanel.tap();
    }
  };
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
  const clickAction = async (id: string, keepOpen = false) => {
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
        const fresh = ids.filter(id => !before.includes(id));
        const windows = primaryApp === undefined && fresh.length ? fresh : ids;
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
    const requestedAt = performance.now();
    let bootstrap: string[] = [];
    if (primaryApp === undefined && !(await railHas("openArtifactFile"))) {
      bootstrap = await spawnFromPalette("xlsx", "spawn.stdio-office.s.stdio.xlsx@ecma-376/transitional#editor");
    }
    const before = await windowIds(page), seen = (await notices()).length;
    picker.next = bytes; picker.name = name;
    const pickedAt = performance.now();
    if (primaryApp === undefined) await clickAction("openArtifactFile");
    else if (!(await clickAppCommand("openArtifactFile"))) throw new Error("Open File is missing from the app command panel.");
    const dispatchedAt = performance.now();
    const result = await settleOpen(before, seen, minimumWindows, primaryApp);
    const settledAt = performance.now();
    const timing = {
      preparation: Math.round(pickedAt - requestedAt),
      dispatch: Math.round(dispatchedAt - pickedAt),
      settlement: Math.round(settledAt - dispatchedAt),
    };
    return {...result, bootstrap, timing};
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
    return {ok: true as const, name: dl.suggestedFilename(), path, notes: (await notices()).slice(seen)};
  }
  const settingsOpen = () => page.evaluate(() => [...document.querySelectorAll('[id^="framework.settings.driver"]')].some(e => (e as HTMLElement).offsetParent !== null));
  async function boot() {
    let bootFault: ((error: Error) => void) | undefined;
    const failure = new Promise<string>(resolve => {
      bootFault = error => resolve(`error: ${error.message.slice(0, 600)}`);
      page.on("pageerror", bootFault);
    });
    let beacon: string | null;
    try {
      await page.goto(serve, {waitUntil: "commit"});
      beacon = await Promise.race([awaitBeacon(page, Date.now() + 300_000), failure]);
    } finally {
      if (bootFault) page.off("pageerror", bootFault);
    }
    record("boot", !!beacon?.startsWith("ready"), String(beacon));
    if (!beacon?.startsWith("ready")) throw new Error(`Shell not ready (${beacon ?? "no beacon"})${faults.length ? `: ${faults.join(" | ")}` : ""}`);
    await dismissIntroduction(page);
    if (!(await page.evaluate(() => document.documentElement.lang)).startsWith(locale)) await seatLocale(page, locale);
    await page.waitForTimeout(500);
    for (let attempt = 0; attempt < 4 && (await settingsOpen()); attempt += 1) { await clickUncovered(page, '[id="framework.settings"]').catch(() => undefined); await page.waitForTimeout(1_000); }
    record("settings-closed", !(await settingsOpen()), "settings panel closed after seating the locale");
    const lang = await page.evaluate(() => document.documentElement.lang);
    record("locale", lang.startsWith(locale), `html.lang=${lang}`);
  }
  const verifyOfficePublication = () => verifyOfficeCore(officeCore, officeResponse?.body.bind(officeResponse));
  return {browser, page, downloads, faults, verdicts, record, verifyOfficePublication, notices, shot, waitFor, railHas, clickAction, clickAppCommand, closeCommandPanel, clearNotices, openViaPicker, closeWindows, download, boot, spawnFromPalette, windowIds: () => windowIds(page) as Promise<string[]>};
}
