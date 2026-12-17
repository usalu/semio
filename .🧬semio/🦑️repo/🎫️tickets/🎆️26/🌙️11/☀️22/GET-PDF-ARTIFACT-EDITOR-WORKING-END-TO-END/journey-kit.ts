import { python } from "./command-python.ts";
import { strict as assert } from "node:assert";
import { mkdir, rename, writeFile } from "node:fs/promises";
import { createWriteStream } from "node:fs";
import { productFingerprint } from "./browser-fingerprint.ts";
import { editorCoreNames } from "./core-receipts.mjs";
import { observeEditorCores } from "./editor-core-observer.ts";
import { finished } from "node:stream/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import type { Browser, BrowserContext, ConsoleMessage, Download, Page } from "playwright";

/** 🧰️ Shared kit of the PDF 1.7 pane journeys (port 6260): one browser session per step with notice, console-fault and download recorders, form-driven actions, Save and Open through the real Actions rail, and the verdict runner.
 * Used by `pdf-pane-journey.ts` and the action sweeps (`sweep-*.ts`); host from `serve-pdf-native.sh`.
 * @see ./🌐️pdf-browser-journey.md */


export const root = process.cwd();
const osDev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
export const fixture = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
const url = process.env.PDF_PANE_URL ?? "http://127.0.0.1:6260/";
export const fixtures = process.env.PDF_JOURNEY_FIXTURES ?? join(import.meta.dir, "🗑️generated", "fixtures");
export let out = resolve(import.meta.dir, "🗑️generated", process.env.PDF_CONNECTED_HUB_URL ? "pdf-journey" : process.env.PDF_JOURNEY_OUT ?? "pdf-journey");
/** 🧷️ Selects a received connected journey's admitted evidence directory. */
export async function selectConnectedOutputV1(output: string): Promise<void> { out = output; await mkdir(out, { recursive: true }); }
const OPEN_BOUND_MS = Number(process.env.PDF_OPEN_BOUND_MS ?? 120_000);
const OPENED = /^shell\.(?:documentTransfer\.(?:file-opened|file-open-failed|open-cancelled|transfer-busy)|openFile\.[^|]+)\|/u;

const { ensureRepositoryBrowserPathV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts"));
export const { awaitBeacon, clickCommandRow, clickUncovered, dismissIntroduction, unfoldActionsRail } = await import(join(root, osDev, "🧪️tests/🧮️program-matrix/🟦️.ts"));
const require = createRequire(join(root, osDev, "📦️packages/🟦️typescript/package.json"));
ensureRepositoryBrowserPathV1(root, process.env);
const playwright = require("playwright") as typeof import("playwright");
export const { chromium } = playwright;
const deviceName = process.env.PDF_JOURNEY_DEVICE;
const device = deviceName ? playwright.devices[deviceName] : undefined;
if (deviceName && !device) throw new Error(`Unknown Playwright device ${deviceName}`);
if (!process.env.PDF_CONNECTED_HUB_URL) await mkdir(out, { recursive: true });

export type Verdict = { step: string; pass: boolean; evidence: Record<string, unknown> };
export const verdicts: Verdict[] = [];
const consoleWrites: Promise<void>[] = [];
export const labels = { en: { save: "Save File", open: "Open File…", insertPage: "Insert Page…", title: "Title", pageSize: ["Page width", "Page height"], range: /^Page 99 does not exist\. Enter a page number from 1 to \d+\.$/u, unknownField: /^The document has no field nonexistent\.$/u }, de: { save: "Datei speichern", open: "Datei öffnen …", insertPage: "Seite einfügen …", title: "Titel", pageSize: ["Seitenbreite", "Seitenhöhe"], range: /^Seite 99 existiert nicht\. Geben Sie eine Seitenzahl von 1 bis \d+ ein\.$/u, unknownField: /^Das Dokument hat kein Feld nonexistent\.$/u } };

/** 🎛️ Resolves PDF commands, actions and history rows from the descriptor served to this page. */
export function pdfPaneControls(page: Page) {
  let verbs: { commands: Set<string>; history: Set<string> } | undefined;
  const verbsOf = async () => {
    if (verbs === undefined) {
      const response = await page.request.get(new URL("/🔌️plugin-modules/📘️stdio-pdf/🔣️.json", page.url()).href);
      if (!response.ok()) throw new Error(`PDF descriptor request returned ${response.status()}`);
      const { manifest } = await response.json() as { manifest: { apps: { id: string; actions?: { id: string; kind?: string }[]; commands?: { id: string }[]; modes?: { commands?: { id: string }[] }[] }[] } };
      const app = manifest.apps.find(candidate => candidate.id === "s.stdio.pdf@1.7/*#editor");
      if (app === undefined) throw new Error("PDF 1.7 editor descriptor is missing from the served manifest");
      verbs = { commands: new Set([...(app.commands ?? []), ...(app.modes ?? []).flatMap(mode => mode.commands ?? [])].map(command => command.id)), history: new Set((app.actions ?? []).filter(action => action.kind === "history").map(action => action.id)) };
    }
    return verbs;
  };
  const isCommand = async (id: string) => (await verbsOf()).commands.has(id);
  const historyRow = (id: string) => `[id="panel:framework.panel.history/framework.history.${id}"]`;
  const press = async (id: string, waitForHistoryControl = false) => {
    if (await isCommand(id)) return clickCommandRow(page, id);
    if ((await verbsOf()).history.has(id)) {
      if (await page.locator(historyRow(id)).count() === 0) await clickUncovered(page, '[id="framework.panel.history"]');
      const row = page.locator(historyRow(id)).first();
      if (waitForHistoryControl) {
        await row.click({ timeout: 10_000 });
        return "ok";
      }
      await row.waitFor({ state: "attached", timeout: 10_000 });
      return clickUncovered(page, historyRow(id));
    }
    const selector = `[data-slot="window-action-pane"] [id="action.${id}"]`;
    if (await page.locator(selector).count() === 0) await unfoldActionsRail(page);
    return clickUncovered(page, selector);
  };
  const camelOf = (id: string) => id.replace(/-(\w)/gu, (_, letter: string) => letter.toUpperCase());
  const fieldSelector = async (id: string, key: string) => await isCommand(id) ? `[id^="command."][id$=".${id}.arg.${key}"] :is(input,textarea,select,[contenteditable="true"])` : `[id$="action.${camelOf(id)}.arg.${key}.input"]`;
  const executeSelector = async (id: string) => await isCommand(id) ? `[id^="command-"][id$=".${id}-execute"]` : `[id$="action.${camelOf(id)}.execute"]`;
  const field = async (id: string, key: string) => page.locator(await fieldSelector(id, key)).first();
  const submit = async (id: string) => clickUncovered(page, await executeSelector(id));
  return { isCommand, press, fieldSelector, executeSelector, field, submit };
}

/** 🧾️ Compares the official instance module with fresh staging and hashes the editor cores Chromium received. */
export async function observeOfficialEditor(context: BrowserContext, page: Page, locale: "en-US" | "de-DE") {
  const proofPath = process.env.PDF_OFFICIAL_COMPONENT_PROOF;
  if (!proofPath) return;
  const instance = process.env.PDF_OFFICIAL_INSTANCE;
  assert.ok(instance, "the official serve instance path is required for component proof");
  const proof = await Bun.file(proofPath).json() as { files: Record<string, string> };
  const expected = proof.files;
  const actual = await productFingerprint(join(instance, "modules", "📘️stdio-pdf"));
  assert.deepEqual(actual, expected, "the official PDF instance must have the verified staged module");
  const expectedCores = editorCoreNames(expected);
  const finish = await observeEditorCores(context, page, url, join(instance, "modules", "📘️stdio-pdf"), expected);
  return async () => {
    const { served, errors: workerErrors, redirected: invalidRedirect, stats: streamStats, verified } = await finish();
    verdicts.push({ step: "the official browser received fresh PDF 1.7 editor WASM", pass: verified, evidence: { locale, instance, proofPath, expectedCores, served, invalidRedirect, workerErrors, streamStats } });
  };
}

/** 🪟️ One pane session in one browser locale with notice, console-fault and download recorders. */
export async function session(browser: Browser, locale: "en-US" | "de-DE", step: string, viewport?: { width: number; height: number }, options?: { officialProof?: boolean; retirementDiagnostics?: boolean }) {
  const context = await browser.newContext({
    locale, acceptDownloads: true, viewport: viewport ?? device?.viewport ?? { width: 1600, height: 1000 },
    hasTouch: device?.hasTouch, isMobile: device?.isMobile, deviceScaleFactor: device?.deviceScaleFactor, userAgent: device?.userAgent,
  });
  const page = await context.newPage();
  const verifyOfficialEditor = options?.officialProof ? await observeOfficialEditor(context, page, locale) : undefined;
  let canvasSource: Promise<{ url: string; status: number; cameraOwner: boolean; adoptsAuthoredCamera: boolean }> | undefined;
  if (process.env.PDF_JOURNEY_CANVAS_SOURCE_PROOF === "1") {
    const origin = new URL(url).origin;
    context.on("response", response => {
      const source = new URL(response.url());
      if (canvasSource || source.origin !== origin || !decodeURIComponent(source.pathname).endsWith("/📐️Canvas2dHost/🔶️scene/🟦️.tsx")) return;
      canvasSource = response.text().then(text => ({
        url: source.href, status: response.status(), cameraOwner: text.includes("Canvas2dCameraSyncContext"), adoptsAuthoredCamera: text.includes("framingEnded"),
      }), error => ({ url: source.href, status: response.status(), cameraOwner: false, adoptsAuthoredCamera: false, error: String(error) }));
    });
  }
  if (process.env.SEMIO_RUNTIME_DIAGNOSTICS === "1") await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  if (options?.retirementDiagnostics) await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_INSTANCE_RETIREMENT", "1"));
  await page.addInitScript(() => {
    const seen: string[] = [];
    const observed = new WeakMap<Element, string>();
    const announced: { code: string; role: string | null; live: string | null; text: string }[] = [];
    Object.defineProperty(window, "__journeyNotices", { value: seen });
    Object.defineProperty(window, "__journeyAnnounced", { value: announced });
    new MutationObserver(() => {
      for (const element of document.querySelectorAll("[data-semio-transient-notice]")) {
        const text = (element.firstChild?.textContent ?? element.textContent ?? "").trim();
        const line = `${element.getAttribute("data-notice-code") ?? ""}|${text}`.slice(0, 300);
        if (observed.get(element) !== line) { observed.set(element, line); seen.push(line); announced.push({ code: element.getAttribute("data-notice-code") ?? "", role: element.getAttribute("role"), live: element.getAttribute("aria-live"), text }); }
      }
    }).observe(document, { subtree: true, childList: true, characterData: true });
  });
  const faults: string[] = [];
  const trace = join(out, `console-${step}-${locale}.log`);
  const stream = createWriteStream(trace);
  consoleWrites.push(finished(stream));
  context.once("close", () => stream.end());
  page.on("pageerror", error => { faults.push(`pageerror: ${error.message}`.slice(0, 300)); stream.write(`pageerror: ${error.stack ?? error.message}\n`); });
  page.on("console", message => { if (!/^\[DEBUG\] (?:admit|scope|end)/u.test(message.text())) stream.write(`${message.type()}: ${message.text()}\n`); if ((message.type() === "error" || /failed|refused/u.test(message.text())) && !/semio-stream-mux|^\[DEBUG\]/u.test(message.text())) faults.push(`${message.type()}: ${message.text()}`.slice(0, 400)); });
  const notices = () => page.evaluate(() => [...((window as unknown as { __journeyNotices?: string[] }).__journeyNotices ?? [])]);
  await page.goto(url);
  const beacon = await awaitBeacon(page, Date.now() + 240_000);
  assert.match(beacon ?? "", /^ready/u, `the pane must report ready, got ${beacon}`);
  if (process.env.PDF_JOURNEY_CANVAS_SOURCE_PROOF === "1") {
    const source = await canvasSource;
    verdicts.push({ step: `${step}: browser loads the camera ownership fix`, pass: source?.status === 200 && source.cameraOwner && source.adoptsAuthoredCamera, evidence: { source } });
  }
  await dismissIntroduction(page);
  const { isCommand, press, fieldSelector, executeSelector, field, submit } = pdfPaneControls(page);
  const open = async (path: string, timeout = OPEN_BOUND_MS, options?: { abort?: () => string | undefined; progress?: (phase: string, elapsedMs: number) => void; beforeChoose?: () => Promise<void> }) => {
    const started = Date.now();
    const status = (phase: string) => options?.progress?.(phase, Date.now() - started);
    const stopped = () => options?.abort?.();
    const read = async <T>(request: Promise<T>): Promise<{ value: T } | { timeout: true }> => {
      if (!options) return { value: await request };
      let timer: ReturnType<typeof setTimeout> | undefined;
      try { return await Promise.race([request.then(value => ({ value })), new Promise<{ timeout: true }>(resolve => { timer = setTimeout(() => resolve({ timeout: true }), 10_000); })]); }
      finally { if (timer !== undefined) clearTimeout(timer); }
    };
    const early = stopped();
    if (early) return { pressed: "not pressed", notice: "aborted on Page custody failure", aborted: early };
    status("dismiss-notice");
    const previous = page.locator("[data-semio-transient-notice] button");
    const count = await read(previous.count());
    if ("timeout" in count) return { pressed: "not pressed", notice: "notice lookup timed out", readTimeout: true };
    if (count.value) {
      const beforeDismiss = stopped();
      if (beforeDismiss) return { pressed: "not pressed", notice: "aborted on Page custody failure", aborted: beforeDismiss };
      await previous.first().click({ timeout: 1500 }).catch(() => undefined);
    }
    const beforeNotices = stopped();
    if (beforeNotices) return { pressed: "not pressed", notice: "aborted on Page custody failure", aborted: beforeNotices };
    const initialNotices = await read(notices());
    if ("timeout" in initialNotices) return { pressed: "not pressed", notice: "notice read timed out", readTimeout: true };
    const cursor = initialNotices.value.length;
    status("choose-file");
    const choose = async () => {
      await options?.beforeChoose?.();
      return Promise.all([page.waitForEvent("filechooser", { timeout: 30_000 }).catch(() => undefined), press("openArtifactFile")]);
    };
    let [chooser, pressed] = await choose();
    if (!chooser) { status(`choose-file retry (first press: ${pressed})`); [chooser, pressed] = await choose(); }
    if (!chooser) throw new Error(`Open File showed no file chooser after two presses (last press: ${pressed})`);
    await chooser.setFiles(path);
    status("wait-open-notice");
    let notice: string | undefined;
    let lastStatus = Date.now();
    for (const deadline = Date.now() + timeout; notice === undefined && Date.now() < deadline;) {
      const failure = stopped();
      if (failure) { status("aborted"); return { pressed, notice: "aborted on Page custody failure", aborted: failure }; }
      const currentNotices = await read(notices());
      if ("timeout" in currentNotices) { status("notice-read-timeout"); return { pressed, notice: "notice read timed out", readTimeout: true }; }
      notice = currentNotices.value.slice(cursor).find(line => OPENED.test(line));
      if (notice !== undefined) break;
      if (Date.now() - lastStatus >= 10_000) { status("wait-open-notice"); lastStatus = Date.now(); }
      await new Promise(resolve => setTimeout(resolve, 500));
    }
    status(notice === undefined ? "timeout" : "opened");
    return { pressed, notice: notice ?? "no notice within the bound" };
  };
  const save = async (name: string, timeout = Number(process.env.PDF_SAVE_BOUND_MS ?? 90_000)) => {
    let resolveDownload!: (download: Download) => void;
    let rejectDownload!: (reason: Error) => void;
    let pressResult: string | undefined;
    const terminal = new Promise<Download>((resolve, reject) => { resolveDownload = resolve; rejectDownload = reject; });
    const onConsole = (entry: ConsoleMessage) => {
      if (/\bshell\.documentTransfer\.file-save-failed\b/u.test(entry.text())) rejectDownload(new Error(entry.text()));
    };
    const onClose = () => rejectDownload(new Error("The page closed during Save"));
    page.on("download", resolveDownload).on("console", onConsole).on("close", onClose);
    const timer = setTimeout(() => rejectDownload(new Error(`No download within ${timeout} ms after Save File ${pressResult ?? "pending"}`)), timeout);
    const saving = press("saveArtifactFile").then(pressed => {
      pressResult = pressed;
      if (pressed !== "ok") throw new Error(`Save File did not execute: ${pressed}`);
      return pressed;
    });
    const [download, pressed] = await Promise.all([terminal, saving]).finally(() => {
      clearTimeout(timer);
      page.off("download", resolveDownload).off("console", onConsole).off("close", onClose);
    });
    const path = join(out, name);
    await download.saveAs(path);
    return { pressed, path, suggested: download.suggestedFilename(), bytes: new Uint8Array(await Bun.file(path).arrayBuffer()) };
  };
  const shot = (name: string) => page.screenshot({ path: join(out, `${name}.png`) });
  const text = () => page.evaluate(() => document.body.innerText);
  const pageRows = () => page.evaluate(() => [...new Set((document.body.textContent ?? "").match(/(?:Page|Seite) \d+ \/ \d+/gu) ?? [])]);
  const canvasHash = () => page.evaluate(() => [...document.querySelectorAll("canvas")].map(canvas => { try { const data = canvas.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data; if (data === undefined) return `${canvas.width}x${canvas.height}:gl`; let hash = 0; for (let index = 0; index < data.length; index += 4) hash = (hash * 31 + data[index] + data[index + 1] * 3 + data[index + 2] * 7) | 0; return `${canvas.width}x${canvas.height}:${hash}`; } catch { return `${canvas.width}x${canvas.height}:unreadable`; } }));
  const insertText = async (value: string, pageNumber = "1") => {
    let pressed = await press("insert-text");
    if (await page.locator(await fieldSelector("insert-text", "page")).count() === 0) pressed = await press("insert-text");
    const filled: string[] = [];
    for (const [key, entry] of Object.entries({ page: pageNumber, x: "72", y: "700", text: value, height: "14" })) {
      await (await field("insert-text", key)).fill(entry);
      filled.push(`${key}=${entry}`);
    }
    const submitted = await submit("insert-text");
    const started = Date.now();
    while (Date.now() - started < Number(process.env.INSERT_WAIT_MS ?? 20_000) && !(await text()).includes(value)) await page.waitForTimeout(250);
    return { pressed, filled, submitted, visibleAfterMs: Date.now() - started };
  };
  const alerts = () => page.evaluate(() => [...document.querySelectorAll('[role="alert"],[role="status"],[aria-live],[data-semio-transient-notice]')].map(element => (element.textContent ?? "").trim().slice(0, 300)).filter(line => line.length > 0));
  const noticeWithCode = async (code: string, pattern: RegExp) => {
    let found: { role: string | null; live: string | null; text: string } | undefined;
    for (const deadline = Date.now() + 15_000; found === undefined && Date.now() < deadline; await page.waitForTimeout(500)) {
      const candidates = await page.evaluate((wanted) => [...document.querySelectorAll(`[data-semio-transient-notice][data-notice-code="${wanted}"]`)].map(element => ({ role: element.getAttribute("role"), live: element.getAttribute("aria-live"), text: (element.firstChild?.textContent ?? "").trim() })), code);
      found = candidates.find(candidate => pattern.test(candidate.text)) ?? (await page.evaluate((wanted) => ((window as unknown as { __journeyAnnounced?: { code: string; role: string | null; live: string | null; text: string }[] }).__journeyAnnounced ?? []).filter(entry => entry.code === wanted), code)).find(candidate => pattern.test(candidate.text));
    }
    return found ?? null;
  };
  const setTitle = async (language: "en" | "de", title: string) => {
    const field = page.getByRole("textbox", { name: labels[language].title, exact: true }).first();
    await field.waitFor({ state: "visible", timeout: 30_000 });
    await field.fill(title);
    await field.press("Enter");
    await page.waitForTimeout(1000);
  };
  const act = async (id: string, args: Record<string, string>) => {
    const first = Object.keys(args)[0]!;
    const executeId = await executeSelector(id);
    let pressed = await press(id);
    if (await page.locator(await fieldSelector(id, first)).count() === 0) pressed = await press(id);
    for (const [key, entry] of Object.entries(args)) {
      const input = await field(id, key);
      if (await input.getAttribute("role") === "combobox") {
        await input.click();
        await page.getByRole("listbox").locator(`[role="option"][data-value=${JSON.stringify(entry)}]`).click();
      } else {
        const untouched = entry === "" && await input.evaluate(element => (element instanceof HTMLTextAreaElement || element instanceof HTMLInputElement && /^(text|password|search|email|tel|url)$/u.test(element.type)) && element.value === "");
        if (untouched) await input.fill(" ");
        await input.fill(entry);
      }
    }
    const form = await page.evaluate(() => [...document.querySelectorAll('[id*="action."][id$=".input"],[id^="command."][id*=".arg."] :is(input,textarea,select)')].map(element => `${element.id.slice(-48)}=${(element as HTMLInputElement).value}`));
    const executeState = await page.evaluate((selector) => [...document.querySelectorAll(selector)].map(element => `${(element as HTMLButtonElement).disabled}|${element.getAttribute("aria-disabled")}|${(element.textContent ?? "").trim()}`), executeId);
    const hit = await page.evaluate((selector) => [...document.querySelectorAll(selector)].map(element => { element.scrollIntoView({ block: "center", inline: "center" }); const box = element.getBoundingClientRect(); const top = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2); return `${Math.round(box.left)},${Math.round(box.top)},${Math.round(box.width)}x${Math.round(box.height)} top=${top === element || element.contains(top) ? "self" : `${top?.tagName}#${top?.id}.${(top?.className as string | undefined)?.toString().slice(0, 60)}`}`; }), executeId);
    const covered = hit.some(line => !line.endsWith("top=self"));
    const submitted = await submit(id);
    await page.waitForTimeout(Number(process.env.ACT_WAIT_MS ?? 2500));
    const after = await page.evaluate(() => [...document.querySelectorAll("input")].filter(input => /rotation|drehung/iu.test(`${input.getAttribute("aria-label") ?? ""} ${input.id}`)).map(input => `${input.getAttribute("aria-label")}=${input.value}`));
    return { id, pressed, submitted, covered, hit, form, executeState, after, notices: (await notices()).slice(-4), alerts: await alerts() };
  };
  const titleValue = (language: "en" | "de") => page.getByRole("textbox", { name: labels[language].title, exact: true }).first().inputValue().catch(() => "");
  return { context, page, faults, notices, alerts, noticeWithCode, open, save, shot, text, pageRows, press, act, isCommand, field, submit, executeSelector, insertText, setTitle, titleValue, canvasHash, verifyOfficialEditor };
}

export const pdfText = (bytes: Uint8Array) => new TextDecoder("latin1").decode(bytes);
export const titleInFile = (content: string, title: string) => content.includes(title) || content.includes(title.replace("ä", "\\344")) || content.includes(Buffer.from(title, "latin1").toString("hex").toUpperCase());
export const isPrefix = (prefix: Uint8Array, bytes: Uint8Array) => bytes.byteLength > prefix.byteLength && prefix.every((value, index) => bytes[index] === value);
/** 🎯️ The input ledger's one console line for the refusals a step provokes on purpose and checks in its own verdict (the out-of-range insert answers `stdio.pdf.page-number-out-of-range`, shown as an announced localized notice). */
export const intended = /^warning: input #\d+ insert-text refused: dispatch-failed \(user[^)]*\) — stdio\.pdf\.page-number-out-of-range$/u;
export const consoleVerdict = (language: string, pane: { faults: string[] }, allowed = intended) => {
  const unexpected = pane.faults.filter(fault => !allowed.test(fault));
  verdicts.push({ step: `${language}: no console errors beyond known noise`, pass: unexpected.length === 0, evidence: { faults: unexpected.slice(0, 12), intended: pane.faults.filter(fault => allowed.test(fault)) } });
};

/** 🔮️ Runs the third-party oracle (`journey-oracle.py`, pymupdf and pypdf) with `args`; returns its exit and output. */
export const oracle = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "journey-oracle.py"), ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: run.exitCode === 0, output: `${run.stdout.toString()}${run.stderr.toString()}`.slice(-2000) }; };

/** 🖥️ Launch arguments of every journey browser: the headless shell's out-of-process GPU process leaves the first 2D-canvas draw (`fillRect`, hit by the bundled lottie probe of three-stdlib during boot) blocked forever with an idle renderer on this macOS, so the page never reaches ready and every step runs into its deadline; the in-process GPU draws normally.
 * @see ./📓️journey-step-hang.md */
export const BROWSER_ARGS = ["--in-process-gpu"];

/** ⏱️ Wall-clock bound of one journey step: a step that does not finish in this time fails with a verdict instead of holding the suite (`PDF_STEP_DEADLINE_MS`, default 20 minutes). */
const STEP_DEADLINE_MS = Number(process.env.PDF_STEP_DEADLINE_MS ?? 1_200_000);

/** 🧭️ Runs `steps` (argv, else `defaults`) with `handlers`, each step in its own browser process, so one step's tree footprint never carries into the next (the host warden cancels a headless browser tree above its cap); a disconnect that the journey did not ask for is recorded with the step it hit. Writes `journey.json` and sets the exit code. */
export async function runSteps(defaults: string[], handlers: Record<string, (browser: Browser) => Promise<void>>) {
  const steps = process.argv.slice(2).length > 0 ? process.argv.slice(2) : defaults;
  const signals: string[] = [];
  let stopping = false;
  let active: Browser | undefined;
  let reported = 0;
  const checkpoint = async () => {
    const pending = join(out, "journey.pending");
    await writeFile(pending, `${JSON.stringify(verdicts, (_, value) => value instanceof Uint8Array ? `${value.byteLength} bytes` : value, 2)}\n`);
    await rename(pending, join(out, "journey.json"));
    for (const verdict of verdicts.slice(reported)) console.log(`${verdict.pass ? "PASS" : "FAIL"} ${verdict.step}`);
    reported = verdicts.length;
  };
  for (const signal of ["SIGTERM", "SIGHUP", "SIGINT"] as const) process.on(signal, () => {
    stopping = true;
    signals.push(`${new Date().toISOString()} ${signal}`);
    void active?.close().catch(() => undefined);
  });
  try {
    for (const step of steps) {
      if (stopping) break;
      let closing = false;
      try {
        const handler = handlers[step];
        if (handler === undefined) throw new Error(`Unknown journey step: ${step}`);
        console.log(`RUN ${step}`);
        active = await chromium.launch({ args: BROWSER_ARGS, handleSIGHUP: false, handleSIGINT: false, handleSIGTERM: false });
        active.on("disconnected", () => {
          if (!closing && !stopping) signals.push(`${new Date().toISOString()} ${step}: browser disconnected`);
        });
        if (!stopping) {
          const work = handler(active);
          let timer: ReturnType<typeof setTimeout> | undefined;
          const expired = new Promise<"expired">(resolve => { timer = setTimeout(() => resolve("expired"), STEP_DEADLINE_MS); });
          const outcome = await Promise.race([work.then(() => "done" as const), expired]).finally(() => clearTimeout(timer));
          if (outcome === "expired") {
            work.catch(() => undefined);
            verdicts.push({ step, pass: false, evidence: { error: `step exceeded its ${STEP_DEADLINE_MS} ms deadline and was abandoned` } });
          }
        }
      } catch (error) {
        verdicts.push({ step, pass: false, evidence: { error: String(error).slice(0, 2000) } });
      } finally {
        closing = true;
        await active?.close().catch(() => undefined);
        await Promise.all(consoleWrites.splice(0));
        active = undefined;
        await checkpoint();
      }
    }
  } finally {
    if (signals.length > 0) verdicts.push({ step: "driver signals and browser disconnects", pass: false, evidence: { signals } });
    await checkpoint();
  }
  process.exitCode = verdicts.length > 0 && verdicts.every(verdict => verdict.pass) ? 0 : 1;
}
