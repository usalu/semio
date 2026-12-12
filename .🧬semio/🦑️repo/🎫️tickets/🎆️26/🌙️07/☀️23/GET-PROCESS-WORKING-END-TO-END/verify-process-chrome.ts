/** 🌐 Runs mounted Process scenario vectors in installed Google Chrome and records rendered WebGL evidence. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { join } from "node:path";
import { chromium } from "playwright";
import { PNG } from "pngjs";
import { driveProcessChromeInput, processChromeKey, requireProcessChromeWorldDrop } from "./chrome-input.ts";

type Step = {
  name: string; js: string; input?: string; pointer?: string; button?: 0 | 1 | 2; keys?: string[];
  viewport?: { width: number; height: number }; capture?: boolean; minCanvasPixels?: number;
  files?: { selectorJs: string; paths: string[] }; save?: { js: string; path: string };
  until?: string; timeoutMs?: number; settleMs?: number;
};

/** ⏳ Polls resolved browser results from vectors whose predicates may return promises. */
async function poll<T>(read: () => Promise<T | undefined>, timeoutMs: number, message: string): Promise<T> {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const value = await read();
    if (value !== undefined) return value;
    await Bun.sleep(250);
  }
  throw new Error(message);
}

const scenario = process.env.SCENARIO ?? "process-interactions.json";
const tag = process.env.TAG ?? "process-chrome";
assert.match(scenario, /^[a-z0-9][a-z0-9-]*\.json$/u);
assert.match(tag, /^[a-z0-9][a-z0-9-]*$/u);
const url = process.env.PROCESS_URL ?? "http://127.0.0.1:6022/";
const scenarioDir = process.env.SCENARIO_DIR ?? import.meta.dir;
const source = readFileSync(join(scenarioDir, scenario), "utf8");
const steps: Step[] = JSON.parse(source);
const supported = new Set(["name", "js", "input", "pointer", "button", "keys", "viewport", "capture", "minCanvasPixels", "files", "save", "until", "timeoutMs", "settleMs"]);
for (const step of steps) {
  assert.ok(Object.keys(step).every(field => supported.has(field)), `Unsupported Chrome scenario action in ${step.name}`);
}
const preload = process.env.PROCESS_ACTION_PRELOAD === "1" ? readFileSync(join(import.meta.dir, "actions-preload.js"), "utf8") : undefined;
const output = join(scenarioDir, "🗑️generated");
const saved = new Map<string, { path: string; sha256: string }>();
let filesDirectory: string | undefined;
const fixtureFile = /^(?<store>@run|🗑️generated)\/(?<name>[a-zA-Z0-9][a-zA-Z0-9._-]*)$/u;

/** 📁 Resolves only ticket fixtures or an export produced during this browser run. */
function resolveFixture(identifier: string, operation: "upload" | "save"): string {
  const match = fixtureFile.exec(identifier)?.groups;
  assert.ok(match, `Invalid fixture name ${identifier}`);
  const { store, name } = match;
  if (operation === "save") {
    assert.equal(store, "@run");
    filesDirectory ??= mkdtempSync(join(output, `${tag}-files-`));
    return join(filesDirectory, name);
  }
  if (store === "🗑️generated") return join(output, name);
  const witness = saved.get(identifier);
  assert.ok(witness, `No same-run export for ${identifier}`);
  assert.equal(createHash("sha256").update(readFileSync(witness.path)).digest("hex"), witness.sha256);
  return witness.path;
}
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const report: {
  browser?: string; scenario: string; scenarioSha256: string; url: string; receipt?: unknown; preloadSha256?: string;
  steps: { name: string; result: unknown; canvas?: CanvasEvidence }[]; errors: string[]; canvas?: CanvasEvidence;
  failure?: string; documentText?: string; savedFiles?: Record<string, { path: string; sha256: string }>;
  diagnostics: { at: string; step: string; event: string; detail: string }[];
} = { scenario, scenarioSha256: createHash("sha256").update(source).digest("hex"), url, steps: [], errors: [], diagnostics: [] };
type Page = Awaited<ReturnType<typeof browser.newPage>>;
type CanvasEvidence = { width: number; height: number; differing: number };

/** 🖼 Counts screenshot colors after hiding unrelated page chrome. */
async function captureCanvas(page: Page, file: string): Promise<CanvasEvidence> {
  const canvas = page.locator("canvas").first();
  await canvas.waitFor({ timeout: 60000 });
  const box = await canvas.boundingBox();
  const viewport = page.viewportSize();
  assert.ok(box && viewport, "The Process canvas must have a viewport rectangle");
  const x = Math.max(0, Math.ceil(box.x));
  const y = Math.max(0, Math.ceil(box.y));
  const width = Math.min(viewport.width, Math.floor(box.x + box.width)) - x;
  const height = Math.min(viewport.height, Math.floor(box.y + box.height)) - y;
  assert.ok(width > 0 && height > 0, "The Process canvas must intersect the viewport");
  await page.screenshot({ path: file });
  const visibility = await page.addStyleTag({ content: "body *{visibility:hidden!important} canvas{visibility:visible!important}" });
  let image: ReturnType<typeof PNG.sync.read>;
  try {
    image = PNG.sync.read(await page.screenshot({ clip: { x, y, width, height }, timeout: 10000 }));
  } finally {
    await visibility.evaluate(element => element.parentNode?.removeChild(element));
  }
  const counts = new Map<number, number>();
  for (let offset = 0; offset < image.data.length; offset += 4) {
    const pixel = image.data.readUInt32BE(offset);
    counts.set(pixel, (counts.get(pixel) ?? 0) + 1);
  }
  const background = [...counts.values()].reduce((maximum, count) => Math.max(maximum, count), 0);
  return { width: image.width, height: image.height, differing: image.width * image.height - background };
}

let page: Page | undefined;
let activeStep = "startup";
const diagnostic = (event: string, detail: string) => {
  report.diagnostics.push({ at: new Date().toISOString(), step: activeStep, event, detail });
};
try {
  const browserSession = await browser.newBrowserCDPSession();
  const version = await browserSession.send("Browser.getVersion");
  report.browser = version.product;
  assert.match(version.product, /^(?:Headless)?Chrome\//u);
  const localReceipt = process.env.HUB_RECEIPT;
  if (localReceipt) {
    const expected = JSON.parse(readFileSync(localReceipt, "utf8"));
    const endpoint = new URL("/🔌️plugin-modules/🏭️process/🧾️receipt.json", url);
    const response = await fetch(endpoint, { signal: AbortSignal.timeout(10000) });
    assert.ok(response.ok, `Process receipt request returned ${response.status}`);
    report.receipt = await response.json();
    assert.deepEqual(report.receipt, expected);
  }
  const currentPage = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  page = currentPage;
  page.on("pageerror", error => {
    report.errors.push(String(error));
    diagnostic("page-error", error.stack ?? String(error));
  });
  page.on("crash", () => report.errors.push("Chrome page crashed"));
  page.on("framenavigated", frame => { if (frame === page?.mainFrame()) diagnostic("navigation", frame.url()); });
  page.on("console", message => {
    const detail = message.text();
    if (message.type() === "error") {
      report.errors.push(detail);
      diagnostic("console-error", detail);
    } else if (detail.startsWith("[vite]") && /(?:hot updated|reload|disconnect)/iu.test(detail)) {
      diagnostic("vite", detail);
    }
  });
  if (preload) {
    await page.addInitScript({ content: `(${preload})()` });
    report.preloadSha256 = createHash("sha256").update(preload).digest("hex");
  }
  if (scenario === "process-actions-reconnect.json") {
    const watchFolder = mkdtempSync(join(output, `${tag}-watch-`));
    mkdirSync(join(watchFolder, ".semio"));
    const modulePath = join(import.meta.dir, "../../../../../../..", "🧰️framework/🔨️modules/🚪️io/🔀️stream-mux/🟦️.ts");
    const moduleUrl = `/@fs${pathToFileURL(modulePath).pathname}`;
    await page.addInitScript({ content: `(${readFileSync(join(import.meta.dir, "reconnect-preload.js"), "utf8")})(${JSON.stringify(moduleUrl)}, ${JSON.stringify(`folder://${watchFolder}`)})` });
  }
  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  for (const step of steps) {
    activeStep = step.name;
    if (step.viewport) await page.setViewportSize(step.viewport);
    console.log(JSON.stringify({ start: step.name }));
    const result = scenario === "process-actions-world.json" && step.name === "D1f deliver HTML drag events when Firefox BiDi omits drop and dragend"
      ? requireProcessChromeWorldDrop(await page.evaluate(() => {
        const { __timelineDrag: drag } = window as Window & { __timelineDrag?: { events: Set<string>; listeners: AbortController } };
        drag?.listeners.abort();
        return Array.from(drag?.events ?? []);
      }))
      : await page.evaluate(step.js);
    if (step.pointer) {
      const pointer = step.pointer;
      const [x, y] = await poll(async () => {
        try {
          const [x, y] = JSON.parse(await currentPage.evaluate<string>(pointer));
          if (Number.isFinite(x) && Number.isFinite(y)) return [x, y] as const;
        } catch { }
      }, 30000, `Could not locate pointer target for ${step.name}`);
      await currentPage.mouse.click(x, y, { button: (["left", "middle", "right"] as const)[step.button ?? 0] });
    }
    if (step.input) await driveProcessChromeInput(await page.evaluate<string>(step.input), page.mouse, Bun.sleep);
    if (step.files) {
      const handle = await page.evaluateHandle(expression => {
        const input = eval(expression);
        return input instanceof HTMLInputElement && input.type === "file" ? input : null;
      }, step.files.selectorJs);
      const input = handle.asElement();
      assert.ok(input, `Missing file input for ${step.name}`);
      try {
        await input.setInputFiles(step.files.paths.map(path => resolveFixture(path, "upload")));
      } finally {
        await handle.dispose();
      }
    }
    if (step.save) {
      const encoded = await page.evaluate<string>(step.save.js);
      const data = Buffer.from(encoded, "base64");
      assert.ok(data.length > 0 && data.toString("base64") === encoded, `Invalid base64 export for ${step.name}`);
      const path = resolveFixture(step.save.path, "save");
      writeFileSync(path, data, { flag: "wx" });
      saved.set(step.save.path, { path, sha256: createHash("sha256").update(data).digest("hex") });
    }
    for (const key of step.keys ?? []) await page.keyboard.press(processChromeKey(key));
    const until = step.until ??
      (step.name === "app usable: Viewer" ? "String(!document.querySelector('[role=combobox]') && !!document.querySelector('canvas'))" :
      step.name === "app usable: Editor" ? "String(!!document.querySelector('[role=combobox]') && !!document.querySelector('canvas'))" : undefined);
    if (until) {
      await poll(async () => await currentPage.evaluate(until) === "true" || undefined,
        step.timeoutMs ?? 120000, `Condition not met for ${step.name}`);
    }
    await page.waitForTimeout(step.settleMs ?? 0);
    const canvas = step.capture ? await captureCanvas(page, join(output, `${tag}-${report.steps.length}.png`)) : undefined;
    if (step.minCanvasPixels !== undefined) assert.ok(canvas && canvas.differing >= step.minCanvasPixels, `Canvas pixels below required threshold after ${step.name}`);
    report.steps.push({ name: step.name, result, canvas });
    console.log(JSON.stringify({ step: step.name, result, canvas }));
    assert.deepEqual(report.errors, [], `Browser errors after ${step.name}`);
  }
  report.canvas = await captureCanvas(page, join(output, `${tag}.png`));
  assert.ok(report.canvas.differing >= 200, "The mounted Process canvas must contain rendered geometry");
  assert.deepEqual(report.errors, []);
} catch (error) {
  report.failure = String(error);
  process.exitCode = 1;
  if (page) {
    report.documentText = await page.locator("body").innerText({ timeout: 1000 }).then(text => text.slice(0, 4000), () => "");
    await page.screenshot({ path: join(output, `${tag}-failure.png`), timeout: 3000 }).catch(() => undefined);
  }
} finally {
  if (saved.size) report.savedFiles = Object.fromEntries(saved);
  writeFileSync(join(output, `${tag}-report.json`), JSON.stringify(report, null, 2));
  console.log(JSON.stringify(report));
  await browser.close();
}
