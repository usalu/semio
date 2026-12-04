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
export const out = process.env.CAD_JOURNEY_OUTPUT ?? join(import.meta.dir, "🗑️generated", "journey");
export const languages = process.argv.slice(2).length > 0 ? process.argv.slice(2) : ["en", "de"];
const { ensureRepositoryBrowserPathV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts"));
export const { awaitBeacon, dismissIntroduction } = await import(join(root, osDev, "🧪️tests/🧮️program-matrix/🟦️.ts"));
const require = createRequire(join(root, osDev, "📦️packages/🟦️typescript/package.json"));
ensureRepositoryBrowserPathV1(root, process.env);
export const { chromium } = require("playwright") as typeof import("playwright");
await mkdir(out, { recursive: true });

export type Verdict = { step: string; pass: boolean; evidence: Record<string, unknown> };
const verdicts: Verdict[] = [];
const lifecycleEnabled = process.env.CAD_BROWSER_LIFECYCLE_TRACE === "1";
const lifecycle = (event: string, detail: Record<string, unknown> = {}) => { if (lifecycleEnabled) console.error("[cad-browser-lifecycle]", JSON.stringify({ at: new Date().toISOString(), pid: process.pid, event, ...detail })); };

/** 📣️ Publishes the verdict as soon as its step finishes, before later scenarios run. */
function recordVerdict(verdict: Verdict) {
  verdicts.push(verdict);
  console.log(`${verdict.pass ? "PASS" : "FAIL"} ${verdict.step}`);
  if (!verdict.pass) console.error(JSON.stringify(verdict.evidence).slice(0, 1800));
}
export const BAD = /^http (4|5)\d\d: |^requestfailed: |program load failed cad|plugin\.descriptor-invalid|ui\.fixed-capacity|program module unavailable cad|Plugin Recovery|shell\.documentTransfer\.import-failed/u;
export const DEBUG = /\[DEBUG\]/u;

/** 🪟️ One browser session in one locale with console-fault recording and per-step verdicts. */
export async function session(browser: Browser, language: "en" | "de") {
  const context = await browser.newContext({ locale: language === "en" ? "en-US" : "de-DE", viewport: { width: 1800, height: 1100 } });
  const diagnoseArchive = process.env.CAD_ARCHIVE_DIAGNOSTICS === "1";
  if (diagnoseArchive) await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  const page = await context.newPage();
  if (lifecycleEnabled) {
    lifecycle("page-open", { language });
    page.on("crash", () => lifecycle("page-crash", { language }));
    page.on("close", () => lifecycle("page-close", { language }));
    context.on("close", () => lifecycle("context-close", { language }));
  }
  if (diagnoseArchive) page.on("console", message => {
    const value = message.text();
    if (/document load stalled|worker quarantine at plugin_runtime_live_cleanup|maintenance stage=14 elapsed|live cleanup continuation/u.test(value)) console.log("[cad-archive-diagnostic]", value);
  });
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
    lifecycle("step-start", { language, name });
    const before = faults.length;
    let verdict: Verdict;
    try { verdict = { step: `${language}: ${name}`, pass: true, evidence: await run() }; }
    catch (error) { verdict = { step: `${language}: ${name}`, pass: false, evidence: { error: String(error).slice(0, 1200) } }; }
    const fresh = faults.slice(before);
    if (fresh.some(line => BAD.test(line))) verdict.pass = false;
    verdict.evidence.faults = [...fresh.filter(line => BAD.test(line)), ...fresh.filter(line => !BAD.test(line))].slice(0, 6);
    const seen = await page.evaluate(() => (window as unknown as { __notices?: Record<string, string> }).__notices ?? {}).catch(() => ({}));
    if (Object.keys(seen).length > 0) verdict.evidence.notices = seen;
    await shot(`${verdicts.length}`).catch(() => undefined);
    recordVerdict(verdict);
    lifecycle("step-end", { language, name, pass: verdict.pass });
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

type ArchiveLoadRecord = {
  members: number;
  parentBytes: number;
  phase?: { operation: number; state: string; completed: number; total: number };
  terminal?: { operation: number; state: string; completed: number; total: number; elapsedMs: number };
};

/** 🧾️ Captures the archive reply before the channel acknowledges it and the shell clears the progress UI. */
export async function observeArchiveLoads(page: Page) {
  const moduleSuffix = "/🧰️framework/🔨️modules/🧾️app-channel/🟦️.ts";
  await page.route(url => decodeURIComponent(url.pathname).endsWith(moduleSuffix), async route => {
    const response = await route.fetch();
    const source = await response.text();
    if (!response.ok() || !source.includes("export class AppChannelClient")) {
      await route.fulfill({ response });
      return;
    }
    await route.fulfill({ response, body: source + `
const observeLoad = AppChannelClient.prototype.loadDocumentArchive;
AppChannelClient.prototype.loadDocumentArchive = function(archive, signal, progress) {
  const load = { members: archive.members.length, parentBytes: archive.parent_pack.length };
  const started = performance.now();
  (globalThis.__cadDocumentArchiveLoads ??= []).push(load);
  return observeLoad.call(this, archive, signal, status => {
    const sample = { operation: status.operation, state: status.state, completed: status.completed, total: status.total };
    if (status.state === "pending" || status.state === "running") load.phase = sample;
    else load.terminal = { ...sample, elapsedMs: performance.now() - started };
    progress?.(status);
  }).catch(error => {
    const fault = error?.fault;
    load.failure = { error: String(error), code: fault?.code, message: fault?.message, params: fault?.params };
    console.error("[cad-archive-probe]", JSON.stringify(load.failure));
    throw error;
  });
};
` });
  });
}

/** 🔎️ Reads the actual archive load replies captured by the browser host. */
export const readArchiveLoads = (page: Page) => page.evaluate(() => (globalThis as typeof globalThis & { __cadDocumentArchiveLoads?: ArchiveLoadRecord[] }).__cadDocumentArchiveLoads ?? []);

/** 🏁️ Runs one journey per requested language in a fresh browser, writes `<name>.json` of all verdicts and sets the exit code. */
export async function runJourneys(name: string, journey: (browser: Browser, language: "en" | "de") => Promise<void>) {
  lifecycle("browser-launch-start", { name });
  const browser = await chromium.launch();
  if (lifecycleEnabled) browser.on("disconnected", () => lifecycle("browser-disconnected", { name }));
  lifecycle("browser-launched", { name });
  try {
    for (const language of languages) await journey(browser, language as "en" | "de").catch(error => recordVerdict({ step: `${language}: journey`, pass: false, evidence: { error: String(error).slice(0, 1500) } }));
  } finally {
    lifecycle("browser-close-requested", { name });
    await browser.close();
    lifecycle("browser-close-completed", { name });
    await writeFile(join(out, `${name}.json`), `${JSON.stringify(verdicts, null, 2)}\n`);
  }
  process.exitCode = verdicts.every(verdict => verdict.pass) ? 0 : 1;
}

/** 🗣️ The exact en/de names the cad journeys assert (sources: `CadLabels` terminology, app manifest, history actions). */
export const panelNames = { en: { artifact: "Artifact", catalogue: "Catalogue", inspection: "Inspection" }, de: { artifact: "Dokument", catalogue: "Katalog", inspection: "Inspektion" } } as const;

export const names = {
  en: { windows: ["Shape", "Building", "Energy", "Structure Classic"], addObject: "Add Object", duplicate: "Duplicate Object", delete: "Delete Object", importFile: "Import CAD File", utilities: "Utilities", dislocate: "Dislocate", move: "Move", actions: "Actions", action: "Action", loadRaw: "Import CAD File", exportDocument: "Export Document", saveCurrent: "Save Current", setExample: "Set Active Example", undo: "Undo", redo: "Redo", idle: "Idle", position: "Position", buildingObjects: ["1 Slab", "10 Column"], placeWall: "Place Wall", exampleForest: "Hexagonal Cut Concrete Forest Left" },
  de: { windows: ["Form", "Gebäude", "Energie", "Tragwerk Klassisch"], addObject: "Objekt hinzufügen", duplicate: "Objekt duplizieren", delete: "Objekt löschen", importFile: "CAD-Datei importieren", utilities: "Hilfsmittel", dislocate: "Versetzen", move: "Verschieben", actions: "Aktionen", action: "Aktion", loadRaw: "CAD-Datei importieren", exportDocument: "Dokument exportieren", saveCurrent: "Aktuelles speichern", setExample: "Aktives Beispiel festlegen", undo: "Rückgängig", redo: "Wiederholen", idle: "Bereit", position: "Position", buildingObjects: ["1 Platte", "10 Stütze"], placeWall: "Wand platzieren", exampleForest: "Sechseckig geschnittener Betonwald links" },
} as const;

/** ⏱️ First-load timings in ms measured from navigation: `readyMs` (ready beacon) and `loadedMs` (document replay finished). */
export const timings: Record<string, number> = {};

/** 🚀️ Opens the host, waits for the ready beacon, dismisses the introduction and settles; returns the beacon. */
export async function boot(s: Awaited<ReturnType<typeof session>>): Promise<string | null> {
  const started = Date.now();
  await s.page.goto(url, { waitUntil: "domcontentloaded", timeout: 60_000 });
  const beacon = await awaitBeacon(s.page, Date.now() + 300_000);
  timings.readyMs = Date.now() - started;
  timings.started = started;
  await dismissIntroduction(s.page);
  await recordNotices(s.page);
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
  /** 🧱️ A named fixture object in the Artifact tree. */
  buildingObject(label: string) {
    return page.getByRole("treeitem").and(page.locator('[aria-level="1"]')).filter({ has: page.getByText(label, { exact: true }) }).first();
  },
  /** 🎯️ Drags a confirmed translation handle by 70 CSS pixels in the owning canvas. */
  async dragGumball(windowName: string) {
    const pane = page.getByRole("tabpanel", { name: windowName, exact: true });
    const world = pane.locator("[data-gumball-hits]").first();
    const canvas = world.locator("canvas").first();
    await world.and(page.locator(':not([data-gumball-hits="[]"])')).waitFor({ state: "visible", timeout: 15_000 });
    await world.hover();
    const box = await canvas.boundingBox();
    assert.ok(box, "building canvas has no bounds");
    const hits: { kind: string; sx: number; sy: number; ndcZ: number }[] = JSON.parse((await world.getAttribute("data-gumball-hits")) ?? "[]");
    const origin = hits.find(hit => hit.kind === "origin");
    assert.ok(origin && Math.abs(origin.ndcZ) <= 1, "gumball origin is outside the camera clip range");
    const axes = hits.filter(hit => hit.kind.startsWith("move")).map(hit => {
      const x = hit.sx - origin.sx, y = hit.sy - origin.sy;
      return { kind: hit.kind, x, y, length: Math.hypot(x, y) };
    });
    const candidates = axes.filter(axis => axis.length > 10).sort((first, second) => second.length - first.length).flatMap(axis =>
      [0.4, 0.55, 0.3, 0.62].map(fraction => ({ axis, x: box.x + origin.sx + axis.x * fraction, y: box.y + origin.sy + axis.y * fraction })),
    );
    let hit: (typeof candidates)[number] | undefined;
    for (const candidate of candidates) {
      await page.mouse.move(candidate.x, candidate.y);
      if (await world.getAttribute("data-gumball-handle-hit") === candidate.axis.kind) {
        hit = candidate;
        break;
      }
    }
    assert.ok(hit, `no translation handle accepted a pointer hit from ${origin.sx}, ${origin.sy} in ${JSON.stringify(box)}`);
    const { axis, x, y } = hit;
    await page.mouse.down();
    try {
      assert.equal(await world.getAttribute("data-gumball-drag-handle", { timeout: 2_000 }), axis.kind, `press at ${x}, ${y} did not reach ${axis.kind}`);
      await page.mouse.move(x + 70 * axis.x / axis.length, y + 70 * axis.y / axis.length, { steps: 14 });
    } finally {
      await page.mouse.up();
    }
    assert.equal(await world.getAttribute("data-gumball-drag-handle", { timeout: 2_000 }), null, "gumball kept the handle after release");
    return { axis: axis.kind, origin: [origin.sx, origin.sy] };
  },
  /** 📍 Reads the position of a selected object from the Inspection row. */
  async selectedPosition(label: string) {
    const row = page.getByRole("treeitem").filter({ has: page.getByText(label, { exact: true }) }).first();
    const value = (await row.innerText({ timeout: 15_000 })).replace(/\s+/gu, " ");
    assert.match(value, /-?\d[^,]*, -?\d[^,]*, -?\d/u);
    return value;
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
    if (await tab.getAttribute("aria-pressed") !== "true" && await tab.getAttribute("aria-selected") !== "true") await tab.click({ timeout: 60_000 });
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
