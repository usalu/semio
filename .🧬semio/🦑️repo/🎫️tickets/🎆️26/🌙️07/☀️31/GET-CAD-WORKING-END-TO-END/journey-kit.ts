import { strict as assert } from "node:assert";
import { mkdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import type { Browser, Locator, Page } from "playwright";

/** 🧰️ Shared kit of the cad browser journeys: Playwright from the repo browser path, the localized labels, one locale session with console-fault recording, per-step verdicts with screenshots, and a runner that writes `<name>.json` under `🗑️generated/journey`.
 * @see ./cad-journey.ts */

export const root = process.cwd();
const osDev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
export const url = process.env.CAD_URL ?? "http://127.0.0.1:6020/";
export const out = join(import.meta.dir, "🗑️generated", "journey");
export const languages = process.argv.slice(2).length > 0 ? process.argv.slice(2) : ["en", "de"];
const { ensureRepositoryBrowserPathV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts"));
export const { awaitBeacon, dismissIntroduction } = await import(join(root, osDev, "🧪️tests/🧮️program-matrix/🟦️.ts"));
const require = createRequire(join(root, osDev, "📦️packages/🟦️typescript/package.json"));
ensureRepositoryBrowserPathV1(root, process.env);
export const { chromium } = require("playwright") as typeof import("playwright");
await mkdir(out, { recursive: true });

export type Verdict = { step: string; pass: boolean; evidence: Record<string, unknown> };
export const verdicts: Verdict[] = [];
export const BAD = /^http (4|5)\d\d: |^requestfailed: |program load failed cad|plugin\.descriptor-invalid|ui\.fixed-capacity|program module unavailable cad|Plugin Recovery/u;
export const DEBUG = /\[DEBUG\]/u;

/** 🪟️ One browser session in one locale with console-fault recording and per-step verdicts. */
export async function session(browser: Browser, language: "en" | "de") {
  const context = await browser.newContext({ locale: language === "en" ? "en-US" : "de-DE", viewport: { width: 1800, height: 1100 } });
  const page = await context.newPage();
  const faults: string[] = [];
  page.on("pageerror", error => faults.push(`pageerror: ${error.message}`.slice(0, 400)));
  page.on("response", response => { if (response.status() >= 400) faults.push(`http ${response.status()}: ${decodeURIComponent(response.url())}`.slice(0, 400)); });
  page.on("requestfailed", request => { if (request.failure()?.errorText !== "net::ERR_ABORTED") faults.push(`requestfailed: ${decodeURIComponent(request.url())} ${request.failure()?.errorText}`.slice(0, 400)); });
  page.on("worker", worker => worker.evaluate(() => 0).catch(() => faults.push(`worker lost: ${worker.url()}`)));
  page.on("console", message => { if (!DEBUG.test(message.text()) && (message.type() === "error" || BAD.test(message.text()))) faults.push(`${message.type()}: ${message.text()}`.slice(0, 400)); });
  const shot = (name: string) => page.screenshot({ path: join(out, `${process.env.JOURNEY ?? "journey"}-${language}-${name}.png`) });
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
    const fresh = faults.slice(before);
    if (fresh.some(line => BAD.test(line))) verdict.pass = false;
    verdict.evidence.faults = fresh.slice(0, 6);
    await shot(`${verdicts.length}`).catch(() => undefined);
    verdicts.push(verdict);
  };
  return { context, page, faults, shot, body, settle, eventually, step };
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

/** 🏁️ Runs one journey per requested language in a fresh browser, writes `<name>.json` of all verdicts and sets the exit code. */
export async function runJourneys(name: string, journey: (browser: Browser, language: "en" | "de") => Promise<void>) {
  const browser = await chromium.launch();
  try {
    for (const language of languages) await journey(browser, language as "en" | "de").catch(error => verdicts.push({ step: `${language}: journey`, pass: false, evidence: { error: String(error).slice(0, 1500) } }));
  } finally {
    await browser.close();
    await writeFile(join(out, `${name}.json`), `${JSON.stringify(verdicts, null, 2)}\n`);
  }
  for (const verdict of verdicts) console.log(`${verdict.pass ? "PASS" : "FAIL"} ${verdict.step}`);
  process.exitCode = verdicts.every(verdict => verdict.pass) ? 0 : 1;
}

/** 🗣️ The exact en/de names the cad journeys assert (sources: `CadLabels` terminology, app manifest, history actions). */
export const panelNames = { en: { artifact: "Artifact", catalogue: "Catalogue", inspection: "Inspection" }, de: { artifact: "Dokument", catalogue: "Katalog", inspection: "Inspektion" } } as const;

export const names = {
  en: { windows: ["Shape", "Building", "Energy", "Structure Classic"], addObject: "Add Object", duplicate: "Duplicate Object", delete: "Delete Object", importFile: "Import CAD File", utilities: "Utilities", dislocate: "Dislocate", move: "Move", actions: "Actions", action: "Action", loadRaw: "Import CAD File", exportDocument: "Export Document", saveCurrent: "Save Current", setExample: "Set Active Example", undo: "Undo", redo: "Redo", idle: "Idle", position: "Position", exampleForest: "Hexagonal Cut Concrete Forest Left" },
  de: { windows: ["Form", "Gebäude", "Energie", "Tragwerk Klassisch"], addObject: "Objekt hinzufügen", duplicate: "Objekt duplizieren", delete: "Objekt löschen", importFile: "CAD-Datei importieren", utilities: "Werkzeuge", dislocate: "Versetzen", move: "Verschieben", actions: "Aktionen", action: "Aktion", loadRaw: "CAD-Datei importieren", exportDocument: "Dokument exportieren", saveCurrent: "Aktuelles speichern", setExample: "Aktives Beispiel festlegen", undo: "Rückgängig", redo: "Wiederholen", idle: "Bereit", position: "Position", exampleForest: "Sechseckig geschnittener Betonwald links" },
} as const;

/** ⏱️ First-load timings in ms measured from navigation: `readyMs` (ready beacon) and `loadedMs` (document replay finished). */
export const timings: Record<string, number> = {};

/** 🚀️ Opens the host, waits for the ready beacon, dismisses the introduction and settles; returns the beacon. */
export async function boot(s: Awaited<ReturnType<typeof session>>): Promise<string | null> {
  const started = Date.now();
  await s.page.goto(url);
  const beacon = await awaitBeacon(s.page, Date.now() + 300_000);
  timings.readyMs = Date.now() - started;
  timings.started = started;
  await dismissIntroduction(s.page);
  await s.settle(3000);
  return beacon;
}

/** 🔢️ Sum of the first rows' stamped section sizes (see `cad().treeCount`). */
export const c_total = (page: Page) => cad(page).treeCount();

/** 🪟️ A window-chrome button (Utilities, Actions, Window Options, Projection) of one window: the chrome buttons sit outside the window's tabpanel in window order, so the DOM text (the accessible name differs, role queries find none) of the n-th match belongs to the n-th window of \`names.*.windows\`. */
export function c_windowButton(page: Page, windowName: string, buttonName: string) {
  const order = [...names.en.windows, ...names.de.windows];
  const index = order.indexOf(windowName as never) % 4;
  return page.locator("button").filter({ hasText: new RegExp(`^\\s*${buttonName}\\s*$`, "u") }).nth(index);
}

/** 🎛️ Cad page probes shared by the cad journeys. */
export const cad = (page: Page) => ({
  treeItems: () => page.getByRole("treeitem"),
  objectItems: () => page.getByRole("treeitem").filter({ hasText: /^\s*\d+ \S/u }),
  /** 🔢️ The stamped object total: each tree section's first row (aria-posinset 1 at level 1) carries the section's aria-setsize; the sum is the number of objects and references the sections hold, independent of the rendered slice. */
  treeCount: () => page.evaluate(() => [...document.querySelectorAll("[role='treeitem']")].filter(row => row.getAttribute("aria-posinset") === "1" && row.getAttribute("aria-level") === "1").reduce((sum, row) => sum + Number(row.getAttribute("aria-setsize") ?? 0), 0)),
  renderedCount: () => page.getByRole("treeitem").count(),
  stepText: () => page.locator("#cad-step").first().innerText().catch(() => ""),
  statusText: () => page.locator("#cad-status").first().innerText().catch(() => ""),
  window: (name: string) => page.getByRole("tabpanel", { name, exact: true }),
  /** 🎹️ Opens the palette, types `command`, moves the highlight (ArrowDown) onto the named row and presses Enter; a mouse click on the row did not run the command within 30 s in the live host, and cmdk also matches descriptions so a bare Enter could run another row. `id` selects by `data-command-item-id` suffix, else the row whose label starts with `command`. */
  async palette(command: string, commandId?: string) {
    await page.keyboard.press("Escape");
    await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    const input = page.locator("[role='dialog'] [data-slot='command-input']").first();
    await input.waitFor({ state: "visible", timeout: 15_000 });
    await input.fill("");
    await page.keyboard.type(command);
    const escaped = command.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
    const row = commandId ? page.locator(`[data-command-item-id$="${commandId}"]`).first() : page.getByRole("option").filter({ hasText: new RegExp(`^\\s*${escaped}(?![a-z])`, "u") }).first();
    await row.waitFor({ state: "visible", timeout: 10_000 });
    await page.waitForTimeout(400);
    const wanted = new RegExp(`^\\s*${escaped}(?![a-z])`, "u");
    for (let step = 0; step < 12; step++) {
      const active = page.locator("[role='option'][aria-selected='true']").first();
      const text = await active.innerText().catch(() => ""), id = (await active.getAttribute("data-command-item-id").catch(() => null)) ?? "";
      if (commandId ? id.endsWith(commandId) : wanted.test(text)) break;
      await page.keyboard.press("ArrowDown");
    }
    await page.keyboard.press("Enter");
  },
  /** 🧭️ Activates the Dislocate utility of `windowName` with Move on (Utilities menu, then the Dislocate entry, then the Move toggle when it is not pressed); the gumball only exists while it is active (`gumball_active` in the editor's edit mode). */
  async activateDislocate(windowName: string, labels: { utilities: string; dislocate: string; move: string }) {
    await c_windowButton(page, windowName, labels.utilities).click({ timeout: 15_000 });
    await page.waitForTimeout(600);
    await page.getByRole("menuitem", { name: labels.dislocate, exact: true }).or(page.getByRole("button", { name: labels.dislocate, exact: true })).or(page.getByRole("option", { name: labels.dislocate, exact: true })).first().click({ timeout: 10_000 });
    await page.waitForTimeout(800);
    const move = page.getByRole("button", { name: labels.move, exact: true }).or(page.getByRole("switch", { name: labels.move, exact: true })).or(page.getByRole("checkbox", { name: labels.move, exact: true })).first();
    if (await move.count() && (await move.getAttribute("aria-pressed")) === "false") await move.click();
    await page.waitForTimeout(600);
  },
  /** 🎯️ Finds the cad.gumball handle by pixel difference: `before` and `after` are canvas screenshots with the utility off and on; the changed saturated pixels are the gumball, their centroid is the selection centre and the red (x axis) pixel farthest from it is the axis handle tip. Returns page coordinates. */
  async findGumball(canvas: Locator, before: Buffer, after: Buffer) {
    const box = await canvas.boundingBox();
    if (!box) return null;
    const found = await page.evaluate(async ([a, b]) => {
      const load = (data: string) => new Promise<HTMLImageElement>(resolve => { const image = new Image(); image.onload = () => resolve(image); image.src = `data:image/png;base64,${data}`; });
      const [one, two] = await Promise.all([load(a!), load(b!)]);
      const w = one.width, h = one.height, draw = (image: HTMLImageElement) => { const surface = document.createElement("canvas"); surface.width = w; surface.height = h; const context = surface.getContext("2d")!; context.drawImage(image, 0, 0); return context.getImageData(0, 0, w, h).data; };
      const p = draw(one), q = draw(two);
      let sx = 0, sy = 0, count = 0, tip: [number, number, number] = [0, 0, 0];
      const changed: [number, number, number, number, number][] = [];
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const i = (y * w + x) * 4; const d = Math.abs(p[i]! - q[i]!) + Math.abs(p[i + 1]! - q[i + 1]!) + Math.abs(p[i + 2]! - q[i + 2]!); if (d > 90) { sx += x; sy += y; count++; changed.push([x, y, q[i]!, q[i + 1]!, q[i + 2]!]); } }
      if (count < 20) return { count };
      const cx = sx / count, cy = sy / count;
      for (const [x, y, r, g, bl] of changed) if (r > 150 && g < 100 && bl < 100) { const dist = Math.hypot(x - cx, y - cy); if (dist > tip[2]) tip = [x, y, dist]; }
      return { count, cx, cy, tip, w, h };
    }, [before.toString("base64"), after.toString("base64")] as const);
    if (!("cx" in found)) return { count: found.count };
    const scale = box.width / found.w!;
    return { count: found.count, centre: [box.x + found.cx! * scale, box.y + found.cy! * scale] as const, tip: found.tip![2] > 0 ? [box.x + found.tip![0] * scale, box.y + found.tip![1] * scale] as const : null };
  },
  /** ⌨️ Focuses the window's action line (the REPL command input, labelled Action) and returns it. */
  async focusActionInput(windowName: string, label: string) {
    await c_windowButton(page, windowName, label === "Action" ? "Actions" : "Aktionen").click({ timeout: 10_000 }).catch(() => undefined);
    const input = page.getByRole("textbox", { name: new RegExp(label, "u") }).or(page.getByRole("combobox", { name: new RegExp(label, "u") })).first();
    await input.click({ timeout: 10_000 });
    return input;
  },
  /** ⏳️ Waits until the tree count has not changed for \`quietMs\` (persisted events keep replaying after the load indicator ends) and returns it. */
  async stableCount(quietMs = 6000, timeout = 120_000) {
    const deadline = Date.now() + timeout; let last = await c_total(page), since = Date.now();
    while (Date.now() < deadline) { await page.waitForTimeout(500); const now = await c_total(page); if (now !== last) { last = now; since = Date.now(); } else if (Date.now() - since >= quietMs) break; }
    return last;
  },
  async openPanel(name: string) {
    const tab = page.getByRole("button", { name, exact: true }).or(page.getByRole("tab", { name, exact: true })).first();
    await tab.click({ timeout: 20_000 });
    await page.waitForTimeout(800);
  },
  async awaitDocumentLoaded(timeout = 240_000) {
    const deadline = Date.now() + timeout;
    while (Date.now() < deadline && /Document load|Dokument laden|Dokumentladen/u.test(await page.evaluate(() => document.body.innerText))) await page.waitForTimeout(500);
    timings.loadedMs ??= Date.now() - (timings.started ?? Date.now());
  },
  async positionValue(label: string) {
    const row = page.getByText(label, { exact: true }).first();
    return (await row.locator("xpath=ancestor::*[self::tr or self::div][1]").innerText().catch(() => "")).replace(/\s+/gu, " ");
  },
});

export { assert, join, writeFile };
export type { Browser, Locator, Page };
