/** 🦊️ Process 3D e2e via stock headless Firefox over WebDriver BiDi: loads the editor, collects console/page errors, checks DOM and canvas, saves a screenshot. */
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { inflateSync } from "node:zlib";
import { connectFirefoxBiDi } from "./firefox-bidi-startup";
import { firefoxStartupCommandV1 } from "./firefox-startup-protocol";
import { capturePreviewAfterV1, isRecordedReceiptTimeoutV1, previewWaitMillisecondsV1 } from "./preview-retry-readiness";
import { firefoxKeyChord } from "./firefox-key-chords";
import { loadRendererProof } from "./browser-renderer-receipt.mjs";
import { COMPONENT_RECEIPT_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";

const url = process.env.PROCESS_URL ?? "http://127.0.0.1:6022/";
const out = join(import.meta.dir, "🗑️generated");
const scenarioName = process.env.SCENARIO ?? "";
const rendererProof = scenarioName === "process-actions-viewer.json"
  ? loadRendererProof(resolve(import.meta.dir, "../../../../../../.."), process.env.PROCESS_RENDERER_PROOF_MANIFEST)
  : undefined;
if (scenarioName && !/^(?:🗑️generated\/)?[a-zA-Z0-9][a-zA-Z0-9._-]*\.json$/.test(scenarioName)) throw new Error("Invalid browser scenario filename");
const scenarioText = scenarioName
  ? readFileSync(join(import.meta.dir, scenarioName), "utf8").replace(/\n+$/, "")
  : process.env.STEPS ?? readFileSync(join(import.meta.dir, "process-interactions.json"), "utf8").replace(/\n+$/, "");
const scenarioSha256 = createHash("sha256").update(scenarioText).digest("hex");
const fixtureDirectory = process.env.BROWSER_FIXTURE_DIRECTORY;
const fixtureReceiptText = fixtureDirectory ? readFileSync(join(fixtureDirectory, "receipt.json"), "utf8") : undefined;
const fixtureReceipt = fixtureReceiptText === undefined ? undefined : JSON.parse(fixtureReceiptText);
const fixtureReceiptSha256 = fixtureReceiptText === undefined ? undefined : createHash("sha256").update(fixtureReceiptText).digest("hex");
if (fixtureReceipt && fixtureReceipt.scenarios?.[scenarioName] !== scenarioSha256) throw new Error(`Scenario ${scenarioName} changed after preflight`);
const preload = process.env.PRELOAD;
const preloadSha256 = preload ? createHash("sha256").update(preload).digest("hex") : undefined;
const port = Number(process.env.BIDI_PORT ?? 9333);
const tag = process.env.TAG ?? "e2e";
const scenario: { name: string; js: string; keys?: string[]; pointer?: string; input?: string; button?: number; capture?: boolean; minCanvasPixels?: number; viewport?: { width: number; height: number }; until?: string; timeoutMs?: number; settleMs?: number; files?: { selectorJs: string; paths: string[] }; save?: { js: string; path: string } }[] = JSON.parse(scenarioText);
if (!Array.isArray(scenario)) throw new Error("Browser scenario must be an array");
const hasText = (value: unknown) => typeof value === "string" && value.trim().length > 0;
for (const [index, step] of scenario.entries()) {
  if (!hasText(step?.name)) throw new Error(`Browser scenario step ${index + 1} needs a name`);
  if (!hasText(step.js)) throw new Error(`${step.name} needs a JavaScript expression`);
  if (step.files !== undefined && (!hasText(step.files?.selectorJs) || !Array.isArray(step.files?.paths) || !step.files.paths.length || !step.files.paths.every(hasText))) {
    throw new Error(`${step.name} needs a file picker selector and input paths`);
  }
  if (step.save !== undefined && (!hasText(step.save?.js) || !hasText(step.save?.path))) {
    throw new Error(`${step.name} needs a download expression and output path`);
  }
}
const startedAt = new Date().toISOString();
function componentReceipt(path: string | undefined) {
  try { return JSON.parse(readFileSync(path ?? "", "utf8")); } catch { return null; }
}
let hubReceipt: ReturnType<typeof componentReceipt> = null;
let roboticReceipt: ReturnType<typeof componentReceipt> = null;
let startupPhase: string | undefined = "preview-refresh";
let startupFirefox: ReturnType<typeof spawn> | undefined;
let startupProfile: string | undefined;
function startupFailed(phase: string, error: unknown): never {
  if (startupFirefox) {
    startupFirefox.removeAllListeners("exit");
    if (startupFirefox.exitCode === null && startupFirefox.signalCode === null) startupFirefox.kill();
  }
  if (startupProfile) { try { rmSync(startupProfile, { recursive: true, force: true }); } catch {} }
  mkdirSync(out, { recursive: true });
  const report = { url, errors: [], consoleErrors: [], all: [], stepResults: [], run: { tag, scenario: scenarioName, scenarioSha256, fixtureReceiptSha256, preloadSha256, hubReceipt, roboticReceipt, url, bidiPort: port, startedAt, finishedAt: new Date().toISOString(), startupPhase: phase, savedFiles: {}, expectedSteps: scenario.length, ranSteps: 0, passed: false, failures: [String(error)] } };
  writeFileSync(join(out, `${tag}-report.json`), JSON.stringify(report, null, 2));
  console.error(`[FAIL] ${phase}: ${String(error)}`);
  process.exit(1);
}
async function startupCall<T>(phase: string, work: () => T | Promise<T>): Promise<T> {
  startupPhase = phase;
  try { return await work(); } catch (error) { return startupFailed(phase, error); }
}
await startupCall("preview-refresh", async () => {
  const previewRefresh = join(out, "serve-6022.REFRESH");
  const deadline = Date.now() + 600000;
  while (existsSync(previewRefresh) && Date.now() < deadline) await Bun.sleep(1000);
  if (existsSync(previewRefresh)) throw new Error("Process preview refresh did not complete");
});
hubReceipt = componentReceipt(process.env.HUB_RECEIPT);
roboticReceipt = componentReceipt(process.env.ROBOTIC_RECEIPT);
const expectedPublications = [
  { receipt: hubReceipt, path: process.env.HUB_RECEIPT, route: `${MODULE_PLUGIN_ROUTE}/🏭️process` },
  { receipt: roboticReceipt, path: process.env.ROBOTIC_RECEIPT, route: `${MODULE_EXTENSION_ROUTE}/🤖️process-extension-robotic` },
];
/** 🧾️ Reads an installed receipt, allowing a bounded retry for a suspended preview's connection timeout. */
let receiptPhase = "preflight";
let receiptFailure: { phase: string; endpoint: string; attemptStartedAt: number; failedAt: number; name: string } | undefined;
async function readServedReceipt(endpoint: URL): Promise<unknown> {
  for (let attempt = 1; ; attempt += 1) {
    const attemptStartedAt = Date.now();
    try {
      const response = await fetch(endpoint, { signal: AbortSignal.timeout(10000) });
      return response.ok ? await response.json() : null;
    } catch (error) {
      if (attempt === 3 || !(error instanceof DOMException) || error.name !== "TimeoutError") {
        if (attempt === 3 && error instanceof DOMException && error.name === "TimeoutError") receiptFailure = { phase: receiptPhase, endpoint: endpoint.href, attemptStartedAt, failedAt: Date.now(), name: error.name };
        throw error;
      }
    }
  }
}
async function verifyServedReceipts() {
  for (const { receipt, path, route } of expectedPublications) {
    if (!path) continue;
    const endpoint = new URL(`${route}/${COMPONENT_RECEIPT_FILE}`, url);
    if (!receipt || JSON.stringify(receipt) !== JSON.stringify(await readServedReceipt(endpoint))) {
      throw new Error(`The preview serves a different receipt at ${route}`);
    }
  }
}
if (process.env.BROWSER_RETRY_PREVIEW === "1") {
  try {
    const { previewRetryMetadata } = await import("./preview-retry-metadata.ts");
    const metadata = previewRetryMetadata(url);
    if (metadata) { mkdirSync(out, { recursive: true }); writeFileSync(join(out, `${tag}-preview-metadata.json`), JSON.stringify(metadata)); }
  } catch {}
}
const capturePreviewAfter = (timedOut: boolean, milliseconds: number, enabled = process.env.BROWSER_RETRY_PREVIEW === "1") =>
  capturePreviewAfterV1(enabled, timedOut, milliseconds, {
    now: Date.now,
    probe: async timeout => (await fetch(url, { signal: AbortSignal.timeout(timeout) })).ok,
    sleep: milliseconds => Bun.sleep(milliseconds),
    capture: async () => {
      const { previewRetryMetadata } = await import("./preview-retry-metadata.ts");
      const metadata = previewRetryMetadata(url);
      if (metadata) writeFileSync(join(out, `${tag}-preview-metadata-after.json`), JSON.stringify(metadata));
    },
  });
startupPhase = "receipt-preflight";
try { await verifyServedReceipts(); } catch (error) {
  if (!isRecordedReceiptTimeoutV1(error, receiptFailure, "preflight")) startupFailed("receipt-preflight", error);
  await capturePreviewAfter(true, 20000);
  mkdirSync(out, { recursive: true });
  const report = { url, errors: [], consoleErrors: [], all: [], stepResults: [], run: { tag, scenario: scenarioName, scenarioSha256, fixtureReceiptSha256, preloadSha256, hubReceipt, roboticReceipt, url, bidiPort: port, startedAt, finishedAt: new Date().toISOString(), startupPhase: "receipt-preflight", receiptFailure, savedFiles: {}, expectedSteps: scenario.length, ranSteps: 0, passed: false, failures: [String(error)] } };
  writeFileSync(join(out, `${tag}-report.json`), JSON.stringify(report, null, 2));
  console.error(String(error));
  process.exit(1);
}
await startupCall("port", () => new Promise<void>((resolve, reject) => {
  const listener = createServer();
  listener.once("error", reject);
  listener.listen(port, "127.0.0.1", () => listener.close((error) => error ? reject(error) : resolve()));
}));
const profile = await startupCall("firefox-profile", () => {
  mkdirSync(out, { recursive: true });
  const path = mkdtempSync(join(out, "ff-"));
  startupProfile = path;
  writeFileSync(join(path, "user.js"), `user_pref("browser.startup.page", 0);\nuser_pref("browser.startup.homepage", "about:blank");\nuser_pref("browser.newtabpage.enabled", false);\n${process.env.FF_PREFS ?? ""}`);
  mkdirSync(join(path, "crash-data"));
  return path;
});
const crashDir = join(profile, "crash-data");
const systemFirefox = process.platform === "darwin" ? "/Applications/Firefox.app/Contents/MacOS/firefox"
  : process.platform === "win32" && process.env.ProgramFiles ? join(process.env.ProgramFiles, "Mozilla Firefox", "firefox.exe")
  : "firefox";
startupPhase = "firefox-launch";
let firefox: ReturnType<typeof spawn>;
try {
  firefox = spawn(process.env.FIREFOX_BINARY ?? Bun.which("firefox") ?? systemFirefox, ["--headless", "--no-remote", "--profile", profile, `--remote-debugging-port=${port}`], { stdio: "ignore", env: { ...process.env, MOZ_CRASHREPORTER: "1", MOZ_CRASHREPORTER_NO_REPORT: "1", MOZ_CRASHREPORTER_DATA_DIRECTORY: crashDir } });
  startupFirefox = firefox;
  firefox.on("error", error => startupPhase ? startupFailed(startupPhase, error) : process.exit(1));
} catch (error) { startupFailed("firefox-launch", error); }
process.once("exit", () => {
  if (firefox.exitCode === null && firefox.signalCode === null) firefox.kill();
});
process.once("SIGTERM", () => process.exit(143));
process.once("SIGINT", () => process.exit(130));
/** 🖼️ Counts the pixels of a PNG (8-bit, non-interlaced) that differ from the most frequent colour. */
function nonBackgroundPixels(png: Buffer): { width: number; height: number; differing: number } {
  let width = 0, height = 0, channels = 4; const idat: Buffer[] = [];
  for (let at = 8; at < png.length;) { const length = png.readUInt32BE(at), type = png.toString("ascii", at + 4, at + 8), body = png.subarray(at + 8, at + 8 + length); if (type === "IHDR") { width = body.readUInt32BE(0); height = body.readUInt32BE(4); channels = body[9] === 2 ? 3 : 4; } else if (type === "IDAT") idat.push(body); at += 12 + length; }
  const raw = inflateSync(Buffer.concat(idat)), stride = width * channels, pixels = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) { const filter = raw[y * (stride + 1)], row = y * (stride + 1) + 1;
    for (let x = 0; x < stride; x++) { const left = x >= channels ? pixels[y * stride + x - channels] : 0, up = y ? pixels[(y - 1) * stride + x] : 0, upLeft = y && x >= channels ? pixels[(y - 1) * stride + x - channels] : 0; const p = left + up - upLeft, pa = Math.abs(p - left), pb = Math.abs(p - up), pc = Math.abs(p - upLeft);
      pixels[y * stride + x] = (raw[row + x] + (filter === 0 ? 0 : filter === 1 ? left : filter === 2 ? up : filter === 3 ? (left + up) >> 1 : pa <= pb && pa <= pc ? left : pb <= pc ? up : upLeft)) & 255; } }
  const counts = new Map<number, number>(); for (let i = 0; i < pixels.length; i += channels) { const key = (pixels[i] << 16) | (pixels[i + 1] << 8) | pixels[i + 2]; counts.set(key, (counts.get(key) ?? 0) + 1); }
  const background = [...counts.entries()].sort((a, b) => b[1] - a[1])[0]?.[0] ?? 0; let differing = 0;
  for (let i = 0; i < pixels.length; i += channels) { const key = (pixels[i] << 16) | (pixels[i + 1] << 8) | pixels[i + 2]; if (Math.abs((key >> 16) - (background >> 16)) + Math.abs(((key >> 8) & 255) - ((background >> 8) & 255)) + Math.abs((key & 255) - (background & 255)) > 24) differing++; }
  return { width, height, differing };
}
const wait = (ms: number) => new Promise(r => setTimeout(r, ms));
firefox.on("exit", (code, signal) => {
  try { if (existsSync(join(crashDir, "pending"))) cpSync(crashDir, join(out, `crash-data-${Date.now()}`), { recursive: true }); }
  catch (error) { console.error(`[FAIL] Could not preserve Firefox crash data: ${String(error)}`); }
  if (startupPhase) startupFailed(startupPhase, new Error(`firefox exited early code=${code} signal=${signal}`));
  console.error(`[FAIL] firefox exited early code=${code} signal=${signal}`);
  try { rmSync(profile, { recursive: true, force: true }); } catch {}
  process.exit(2);
});

const ws = await startupCall("connect", () => connectFirefoxBiDi(`ws://127.0.0.1:${port}/session`, { alive: () => firefox.exitCode === null && firefox.signalCode === null }));
let id = 0;
const pending = new Map<number, (v: any) => void>();
const logs: { level: string; text: string; at?: number; stack?: string }[] = [];
ws.onmessage = e => {
  let m: any;
  try { m = JSON.parse(String(e.data)); } catch (error) {
    if (startupPhase) startupFailed(startupPhase, error);
    throw error;
  }
  if (m.id !== undefined) pending.get(m.id)?.(m);
  else if (m.method === "log.entryAdded") { if ((process.env.LIVE_ALL || m.params.level !== "info") && process.env.LIVE_LOG) appendFileSync(process.env.LIVE_LOG, `${new Date().toISOString().slice(11, 19)} ${m.params.level} ${String(m.params.text ?? "").slice(0, 400).replace(/\n/g, " ")}\n`); logs.push({ level: m.params.level, text: String(m.params.text ?? "").slice(0, 3000), at: Number(m.params.timestamp ?? 0), stack: m.params.level === "error" ? JSON.stringify((m.params.stackTrace?.callFrames ?? []).slice(0, 14).map((f: { functionName?: string; url?: string; lineNumber?: number }) => `${f.functionName ?? ""}@${String(f.url ?? "").split("/").slice(-3).join("/")}:${f.lineNumber ?? 0}`)) : undefined }); }
};
const send = (method: string, params: object = {}, timeoutMs = 120000) => new Promise<any>((resolve, reject) => {
  const commandId = ++id;
  const timeout = setTimeout(() => {
    pending.delete(commandId);
    resolve({ error: "timeout", message: `${method} timed out` });
  }, timeoutMs);
  pending.set(commandId, response => {
    clearTimeout(timeout);
    pending.delete(commandId);
    resolve(response);
  });
  try {
    ws.send(JSON.stringify({ id: commandId, method, params }));
  } catch (error) {
    clearTimeout(timeout);
    pending.delete(commandId);
    reject(error);
  }
});

const checkedStartup = (phase: string, method: string, params: object) =>
  startupCall(phase, () => firefoxStartupCommandV1(send, phase, method, params));
await checkedStartup("session-new", "session.new", { capabilities: {} });
await checkedStartup("session-subscribe", "session.subscribe", { events: ["log.entryAdded"] });
const context = await startupCall("context-tree", async () => {
  const tree = await firefoxStartupCommandV1(send, "context-tree", "browsingContext.getTree", {});
  const contexts = tree.result.contexts;
  if (!Array.isArray(contexts) || !contexts.length || typeof contexts[0]?.context !== "string" || !contexts[0].context) throw new Error("context-tree: missing browsing context");
  return contexts[0].context as string;
});
await checkedStartup("viewport", "browsingContext.setViewport", { context, viewport: { width: 1440, height: 900 } });
if (scenarioName === "process-actions-viewer-close-diagnostic.json") {
  const functionDeclaration = `() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} }`;
  await checkedStartup("diagnostic-preload", "script.addPreloadScript", { functionDeclaration });
}
if (rendererProof) {
  await checkedStartup("renderer-preload", "script.addPreloadScript", { functionDeclaration: "() => performance.setResourceTimingBufferSize(50000)" });
}
if (preload) await checkedStartup("user-preload", "script.addPreloadScript", { functionDeclaration: preload });
const reconnectPreload = await startupCall("reconnect-preload", () => scenarioName === "process-actions-reconnect.json" ? readFileSync(join(import.meta.dir, "reconnect-preload.js"), "utf8") : undefined);
if (reconnectPreload !== undefined) {
  await startupCall("reconnect-preload", async () => {
    const watchFolder = mkdtempSync(join(out, "watch-"));
    mkdirSync(join(watchFolder, ".semio"));
    const modulePath = join(import.meta.dir, "../../../../../../..", "🧰️framework/🔨️modules/🚪️io/🔀️stream-mux/🟦️.ts");
    const moduleUrl = `/@fs${pathToFileURL(modulePath).pathname}`;
    const functionDeclaration = `() => (${reconnectPreload})(${JSON.stringify(moduleUrl)}, ${JSON.stringify(`folder://${watchFolder}`)})`;
    await firefoxStartupCommandV1(send, "reconnect-preload", "script.addPreloadScript", { functionDeclaration });
  });
}
if (process.env.NO_VITE_RELOAD !== "0") await checkedStartup("hmr-preload", "script.addPreloadScript", { functionDeclaration: `() => { const Native = window.WebSocket; const Quiet = function (url, protocols) { const hmr = protocols === "vite-hmr" || (Array.isArray(protocols) && protocols.includes("vite-hmr")); if (!hmr) return new Native(url, protocols); return { addEventListener() {}, removeEventListener() {}, send() {}, close() {}, readyState: 0 }; }; Quiet.prototype = Native.prototype; for (const key of ["CONNECTING", "OPEN", "CLOSING", "CLOSED"]) Quiet[key] = Native[key]; window.WebSocket = Quiet; }` });
if (process.env.BROWSER_RETRY_PREVIEW === "1") {
  try {
    const { previewRetryMetadata } = await import("./preview-retry-metadata.ts");
    const metadata = previewRetryMetadata(url);
    if (metadata) writeFileSync(join(out, `${tag}-preview-metadata.json`), JSON.stringify(metadata));
  } catch {}
}
await checkedStartup("navigate", "browsingContext.navigate", { context, url, wait: "complete" });
startupPhase = undefined;
const timeline: string[] = [];
const evaluate = async (expression: string, timeoutMs = 90000): Promise<string> => {
  const response = await send("script.evaluate", { target: { context }, awaitPromise: true, expression }, timeoutMs);
  if (response.error === "timeout") return "[timeout]";
  if (response.type === "error" || response.error) return `[exception] ${String(response.message ?? response.error)}`.slice(0, 600);
  if (response.result?.type === "exception") {
    const details = response.result.exceptionDetails;
    return `[exception] ${String(details?.text ?? "")} ${String(details?.exception?.value ?? "")}`.trim();
  }
  return String(response.result?.result?.value ?? response.result?.value ?? JSON.stringify(response).slice(0, 300));
};
const probeState = `JSON.stringify([document.title,document.querySelectorAll("canvas").length,(document.body.innerText.match(/has not answered[^\\n]*/i)||[""])[0]])`;
for (let t = 0; t < Number(process.env.SETTLE_MS ?? 45000); t += 5000) { await wait(5000); const state = await evaluate(probeState); timeline.push(`${(t + 5000) / 1000}s ${state}`); const canvases = (() => { try { return Number(JSON.parse(state)[1]); } catch { return 0; } })(); if (canvases >= 1 && process.env.UNTIL_CANVAS !== "0") break; }
let runFilesDir: string | undefined;
function resolveScenarioPath(path: string): string {
  const fixturePrefix = "🗑️generated/";
  if (path.startsWith(fixturePrefix)) {
    const name = path.slice(fixturePrefix.length);
    if (!/^[a-zA-Z0-9][a-zA-Z0-9._-]*$/.test(name)) throw new Error("Invalid browser fixture filename");
    const file = join(fixtureDirectory ?? out, name);
    if (fixtureReceipt && fixtureReceipt.fixtures?.[name] !== createHash("sha256").update(readFileSync(file)).digest("hex")) {
      throw new Error(`Fixture ${name} changed after preflight`);
    }
    return file;
  }
  const prefix = "@run/";
  if (!path.startsWith(prefix)) return path;
  const name = path.slice(prefix.length);
  if (!/^[a-zA-Z0-9][a-zA-Z0-9._-]*$/.test(name)) throw new Error("Invalid run fixture filename");
  runFilesDir ??= mkdtempSync(join(out, "files-"));
  return join(runFilesDir, name);
}
const stepResults: { name: string; result: string; newErrors: string[]; canvasPixels?: number }[] = [];
const savedFiles: Record<string, { path: string; sha256: string }> = Object.create(null);
function scenarioRelativePath(file: string): string {
  return relative(out, file).split(sep).join("/");
}
function uploadFileError(identifier: string, file: string): string {
  if (!existsSync(file)) return `missing upload file ${identifier}`;
  if (!identifier.startsWith("@run/")) return "";
  const saved = savedFiles[identifier];
  if (!saved || saved.path !== scenarioRelativePath(file)) return `missing same-run save receipt for ${identifier}`;
  return saved.sha256 === createHash("sha256").update(readFileSync(file)).digest("hex") ? "" : `saved upload ${identifier} changed`;
}
async function performActions(actions: readonly object[]): Promise<string> {
  const response = await send("input.performActions", { context, actions });
  return response.type === "error" || response.error ? String(response.message ?? response.error) : "";
}
if (process.env.INTERACT !== "0") for (const step of scenario) {
  const before = logs.filter(l => l.level === "error" && !l.text.startsWith("[DEBUG]") && !l.text.startsWith("[vite]")).length;
  let pointerFailure = "";
  if (step.viewport) {
    const { width, height } = step.viewport;
    if (![width, height].every(value => Number.isSafeInteger(value) && value > 0)) throw new Error("Invalid scenario viewport");
    const result = await send("browsingContext.setViewport", { context, viewport: { width, height } });
    if (result.type === "error" || result.error) throw new Error("Could not resize browser viewport: " + String(result.message ?? result.error));
  }
  const jsResult = await evaluate(step.js, step.timeoutMs ?? 90000);
  const newErrors = () => logs.filter(l => l.level === "error" && !l.text.startsWith("[DEBUG]") && !l.text.startsWith("[vite]")).slice(before).map(l => l.text.slice(0, 400));
  if (/^\[(exception|timeout)\]/.test(jsResult)) {
    if (process.env.LIVE_LOG) appendFileSync(process.env.LIVE_LOG, `${new Date().toISOString().slice(11, 19)} step ${step.name} => ${jsResult.slice(0, 300)}\n`);
    stepResults.push({ name: step.name, result: jsResult, newErrors: newErrors() });
    continue;
  }
  if (step.pointer) { const located = await evaluate(step.pointer); const at = (() => { try { return /^\[exception\]|^\[timeout\]/.test(located) ? null : JSON.parse(located); } catch { return null; } })() as [number, number] | null; if (!at) pointerFailure = located; else pointerFailure = await performActions([{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions: [{ type: "pointerMove", x: Math.round(at[0]), y: Math.round(at[1]) }, { type: "pointerDown", button: step.button ?? 0 }, { type: "pointerUp", button: step.button ?? 0 }] }]); }
  if (step.input) { const raw = await evaluate(step.input); const sources = (() => { try { return /^\[exception\]|^\[timeout\]/.test(raw) ? null : JSON.parse(raw); } catch { return null; } })(); if (!sources) pointerFailure = raw; else pointerFailure = await performActions(sources); }
  if (step.files && !pointerFailure) {
    const { paths, selectorJs } = step.files;
    const files = paths.map(resolveScenarioPath);
    pointerFailure = files.map((file, index) => uploadFileError(paths[index], file)).find(Boolean) ?? "";
    if (!pointerFailure) {
      const found = await send("script.evaluate", { target: { context }, awaitPromise: true, resultOwnership: "root", expression: selectorJs });
      const sharedId = found.result?.result?.sharedId;
      if (!sharedId) pointerFailure = `file input not found: ${JSON.stringify(found).slice(0, 300)}`;
      else {
        const set = await send("input.setFiles", { context, element: { sharedId }, files });
        if (set.type === "error" || set.error) pointerFailure = `setFiles failed: ${JSON.stringify(set).slice(0, 300)}`;
      }
    }
  }
  if (step.save && !pointerFailure) {
    const b64 = await evaluate(step.save.js);
    if (/^\[(exception|timeout)\]/.test(b64)) pointerFailure = `save: ${b64}`;
    else {
      const bytes = Buffer.from(b64, "base64");
      if (bytes.length === 0 || bytes.toString("base64") !== b64) pointerFailure = `save: invalid base64 for ${step.save.path}`;
      else {
        const path = resolveScenarioPath(step.save.path);
        writeFileSync(path, bytes);
        savedFiles[step.save.path] = {
          path: scenarioRelativePath(path),
          sha256: createHash("sha256").update(bytes).digest("hex"),
        };
      }
    }
  }
  if (step.keys?.length) {
    pointerFailure ||= await performActions([{ type: "key", id: "keyboard", actions: step.keys.flatMap(key => firefoxKeyChord(key)) }]);
  }
  let waited = "";
  if (step.until) { const deadline = Date.now() + (step.timeoutMs ?? 300000); while (Date.now() < deadline && (await evaluate(step.until)) !== "true") await wait(5000); waited = (await evaluate(step.until)) === "true" ? "" : "[timeout] until condition not reached"; }
  await wait(step.settleMs ?? 4000);
  if (process.env.LIVE_LOG) appendFileSync(process.env.LIVE_LOG, `${new Date().toISOString().slice(11, 19)} step ${step.name} => ${(pointerFailure || waited || jsResult).slice(0, 300)}\n`);
  let canvasAt: number | undefined, canvasFailure = "";
  if (step.capture) { const rect = JSON.parse(await evaluate(`JSON.stringify((()=>{const c=document.querySelector("canvas");if(!c)return null;const r=c.getBoundingClientRect();return {x:Math.max(0,Math.floor(r.x)),y:Math.max(0,Math.floor(r.y)),width:Math.floor(r.width),height:Math.floor(r.height)}})())`) || "null"); const index = stepResults.length; const full = await send("browsingContext.captureScreenshot", { context }); if (full.result?.data) writeFileSync(join(out, `${tag}-step${String(index).padStart(2, "0")}.png`), Buffer.from(full.result.data, "base64")); if (rect && rect.width > 0 && rect.height > 0) { await evaluate(`(()=>{const s=document.createElement("style");s.id="e2e-canvas-only";s.textContent="body *{visibility:hidden!important}canvas{visibility:visible!important}";document.head.appendChild(s);return "on"})()`); await wait(300); const clip = await send("browsingContext.captureScreenshot", { context, clip: { type: "box", ...rect } }); await evaluate(`(()=>{document.getElementById("e2e-canvas-only")?.remove();return "off"})()`); canvasAt = clip.result?.data ? nonBackgroundPixels(Buffer.from(clip.result.data, "base64")).differing : 0; } else canvasAt = 0; if (step.minCanvasPixels !== undefined && canvasAt < step.minCanvasPixels) canvasFailure = `[exception] canvas shows ${canvasAt} drawn pixels, expected at least ${step.minCanvasPixels}`; }
  stepResults.push({ name: step.name, result: (pointerFailure ? `[exception] browser input: ${pointerFailure}` : waited || canvasFailure || jsResult).slice(0, 3000), canvasPixels: canvasAt, newErrors: newErrors() });
}
if (process.env.EVAL) { const ev = await send("script.evaluate", { target: { context }, awaitPromise: true, expression: process.env.EVAL }); console.log("[DEBUG] EVAL", JSON.stringify(ev).slice(0, 60000)); }
const probe = await send("script.evaluate", { target: { context }, awaitPromise: true, expression: `(async()=>JSON.stringify({title:document.title,canvases:document.querySelectorAll("canvas").length,text:document.body.innerText.slice(0,1500),res:performance.getEntriesByType("resource").filter(r=>/wasm|process/.test(r.name)).map(r=>[decodeURIComponent(r.name).slice(-80),Math.round(r.startTime),Math.round(r.responseEnd),r.transferSize]),pluginModules:performance.getEntriesByType("resource").map(r=>decodeURIComponent(r.name)).filter(n=>n.includes("plugin-modules")).map(n=>n.split("plugin-modules")[1]).slice(0,20)}))()` });
const canvasRects = JSON.parse(await evaluate(`JSON.stringify([...document.querySelectorAll("canvas")].map(c=>{const r=c.getBoundingClientRect();return {x:Math.max(0,Math.floor(r.x)),y:Math.max(0,Math.floor(r.y)),width:Math.floor(r.width),height:Math.floor(r.height)}}))`) || "[]") as { x: number; y: number; width: number; height: number }[];
await evaluate(`(()=>{const s=document.createElement("style");s.id="e2e-canvas-only";s.textContent="body *{visibility:hidden!important}canvas{visibility:visible!important}";document.head.appendChild(s);return "on"})()`);
await wait(500);
const canvasPixels: { width: number; height: number; differing: number }[] = [];
for (const rect of canvasRects.filter(r => r.width > 0 && r.height > 0)) { const clip = await send("browsingContext.captureScreenshot", { context, clip: { type: "box", ...rect } }); canvasPixels.push(clip.result?.data ? nonBackgroundPixels(Buffer.from(clip.result.data, "base64")) : { width: 0, height: 0, differing: 0 }); }
await evaluate(`(()=>{document.getElementById("e2e-canvas-only")?.remove();return "off"})()`);
const minDrawn = Number(process.env.MIN_CANVAS_PIXELS ?? 200);
const canvasDrawn = canvasPixels.some(c => c.differing >= minDrawn);
const shot = await send("browsingContext.captureScreenshot", { context });
if (shot.result?.data) writeFileSync(join(out, `${tag}.png`), Buffer.from(shot.result.data, "base64"));
const relevant = logs.filter(l => /wasm|plugin|process|worker|instantiat|example|fail|refus/i.test(l.text)).slice(-40);
const report = { url, timeline, relevant, probe: JSON.parse(probe.result?.result?.value ?? "{}"), errors: logs.filter(l => l.level === "error"), warnings: logs.filter(l => l.level === "warn").length, logCount: logs.length, all: logs.filter(l => !l.text.includes("staged plugin module")) };
const consoleErrors = logs.filter(l => l.level === "error" && !l.text.startsWith("[DEBUG]") && !l.text.startsWith("[vite]"));
(report as Record<string, unknown>).canvasRects = canvasRects; (report as Record<string, unknown>).canvasPixels = canvasPixels; (report as Record<string, unknown>).stepResults = stepResults; (report as Record<string, unknown>).consoleErrors = consoleErrors;
const failures = [...consoleErrors.map(e => `console: ${e.text.slice(0, 300)}`), ...stepResults.filter(step => step.newErrors.length || /^\[(exception|timeout)\]/.test(step.result)).map(step => `step ${step.name}: ${step.result.slice(0, 300)}`), ...(stepResults.length === (process.env.INTERACT === "0" ? 0 : scenario.length) ? [] : [`ran ${stepResults.length} of ${scenario.length} steps`]), ...((report.probe as { canvases?: number }).canvases === 0 ? ["no canvas"] : []), ...(process.env.CANVAS_CHECK !== "0" && !canvasDrawn ? ["canvas not drawn"] : [])];
for (const { receipt, path } of expectedPublications) {
  if (path && (!receipt || JSON.stringify(receipt) !== JSON.stringify(componentReceipt(path)))) failures.push(`component receipt changed or is missing: ${path}`);
}
let renderer: Awaited<ReturnType<NonNullable<typeof rendererProof>["capture"]>> | undefined;
if (rendererProof) {
  try {
    const resources = JSON.parse(await evaluate('JSON.stringify(performance.getEntriesByType("resource").map(resource => resource.name))'));
    renderer = await rendererProof.capture(url, resources);
  } catch (error) {
    failures.push(String(error));
  }
  for (const log of logs) {
    if (/dropped action "(?:setHover|worldPick)".*process-workpiece-view/.test(log.text)) failures.push(`Viewer interaction: ${log.text}`);
  }
}
let firefoxClosed = false;
async function closeFirefox(early = false) {
  if (firefoxClosed) return;
  firefoxClosed = true;
  firefox.removeAllListeners("exit");
  firefox.once("exit", () => { try { rmSync(profile, { recursive: true, force: true }); } catch {} });
  await send("session.end", {}, early ? 2000 : 120000).catch(() => {});
  if (firefox.exitCode === null && firefox.signalCode === null) firefox.kill();
  await wait(1500);
  try { rmSync(profile, { recursive: true, force: true }); } catch {}
}
receiptPhase = "post-scenario";
let postReceiptTimeout = false;
try { await verifyServedReceipts(); } catch (error) {
  failures.push(String(error));
  postReceiptTimeout = isRecordedReceiptTimeoutV1(error, receiptFailure, "post-scenario");
}
const recoveryWait = previewWaitMillisecondsV1(process.env.BROWSER_PREVIEW_WAIT_SECONDS);
const recoverPreview = process.env.BROWSER_RETRY_PREVIEW === "1" && (!postReceiptTimeout || recoveryWait !== undefined);
if (recoverPreview && postReceiptTimeout) await closeFirefox(true);
await capturePreviewAfter(postReceiptTimeout, recoveryWait ?? 0, recoverPreview);
(report as Record<string, unknown>).run = { tag, scenario: scenarioName, scenarioSha256, fixtureReceiptSha256, preloadSha256, ...(reconnectPreload !== undefined && { reconnectPreloadSha256: createHash("sha256").update(reconnectPreload).digest("hex") }), hubReceipt, roboticReceipt, url, bidiPort: port, startedAt, finishedAt: new Date().toISOString(), ...(receiptFailure && { receiptFailure }), ...(renderer && { renderer }), savedFiles, expectedSteps: scenario.length, ranSteps: stepResults.length, passed: failures.length === 0, failures };
writeFileSync(join(out, `${tag}-report.json`), JSON.stringify(report, null, 2));
console.log(JSON.stringify(report, null, 2).slice(0, 6000));
await closeFirefox();
if (failures.length) { for (const failure of failures) console.error(`[FAIL] ${failure}`); process.exit(1); }
process.exit(0);
