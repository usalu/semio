/** 🧰️ App-independent parts of the raster browser checks: pixel oracles, clipboard, timing and the check runner. */
import { mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, type Browser, type BrowserContext, type BrowserContextOptions, type Page } from "playwright";
import sharp from "sharp";
import { browserArgs } from "./🔬️raster-check-driver.ts";

//#region 🔖️Pixels
/** 🖼️ Straight-alpha RGBA8 pixels. */
export type Pixels = { data: Buffer; info: { width: number; height: number } };

export async function decode(bytes: Buffer): Promise<Pixels> {
  return sharp(bytes).toColourspace("srgb").ensureAlpha().raw().toBuffer({ resolveWithObject: true });
}

/** 🟥️ A rectangle of one colour as a PNG, alpha 0..255. */
export function solid(width: number, height: number, [r, g, b, a = 255]: readonly number[]) {
  return sharp({ create: { width, height, channels: 4, background: { r: r!, g: g!, b: b!, alpha: a / 255 } } }).png().toBuffer();
}

/** 🏞️ An opaque deterministic PNG whose channels vary smoothly, or per pixel with `noise`. */
export function pattern(width: number, height: number, noise = false) {
  const data = Buffer.alloc(width * height * 4);
  let seed = 2463534242;
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const i = (y * width + x) * 4;
    if (noise) { seed ^= seed << 13; seed >>>= 0; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0; }
    data[i] = noise ? seed & 255 : Math.floor((x * 255) / width);
    data[i + 1] = noise ? (seed >>> 8) & 255 : Math.floor((y * 255) / height);
    data[i + 2] = noise ? (seed >>> 16) & 255 : 128;
    data[i + 3] = 255;
  }
  return sharp(data, { raw: { width, height, channels: 4 } }).png({ compressionLevel: 6 }).toBuffer();
}

/** 🥞️ The independent compositing oracle: every layer centred on a transparent canvas, bottom first. */
export async function centred(width: number, height: number, layers: readonly Buffer[]): Promise<Pixels> {
  const inputs = [];
  for (const input of layers) {
    const meta = await sharp(input).metadata();
    inputs.push({ input, left: Math.floor((width - meta.width!) / 2), top: Math.floor((height - meta.height!) / 2) });
  }
  return sharp({ create: { width, height, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } }).composite(inputs).raw().toBuffer({ resolveWithObject: true });
}

export type Tolerance = { max?: number; mean?: number };

/** 📏️ Channel differences of two images; fully transparent pairs are equal whatever their colour. */
export function difference(actual: Pixels, expected: Pixels) {
  if (actual.info.width !== expected.info.width || actual.info.height !== expected.info.height) {
    return { sameSize: false, max: 255, mean: 255, differing: -1, text: `size ${actual.info.width}x${actual.info.height}, expected ${expected.info.width}x${expected.info.height}` };
  }
  let max = 0, sum = 0, differing = 0, first = -1;
  for (let i = 0; i < actual.data.length; i += 4) {
    if (actual.data[i + 3] === 0 && expected.data[i + 3] === 0) continue;
    let pixel = 0;
    for (let c = 0; c < 4; c++) {
      const delta = Math.abs(actual.data[i + c]! - expected.data[i + c]!);
      sum += delta;
      pixel = Math.max(pixel, delta);
    }
    if (pixel) { differing++; if (first < 0) first = i / 4; }
    max = Math.max(max, pixel);
  }
  const mean = sum / actual.data.length;
  const at = first < 0 ? "" : `, first at (${first % actual.info.width},${Math.floor(first / actual.info.width)}) ${[...actual.data.subarray(first * 4, first * 4 + 4)]} expected ${[...expected.data.subarray(first * 4, first * 4 + 4)]}`;
  return { sameSize: true, max, mean, differing, text: `max ${max}, mean ${mean.toFixed(3)}, ${differing} pixels differ${at}` };
}

export function assertPixels(actual: Pixels, expected: Pixels, what: string, { max = 0, mean = max }: Tolerance = {}) {
  const result = difference(actual, expected);
  if (!result.sameSize || result.max > max || result.mean > mean) throw new Error(`${what}: ${result.text} (allowed max ${max}, mean ${mean})`);
  return result;
}
//#endregion 🔖️Pixels

//#region 🔖️Clipboard
export async function writeClipboardImage(page: Page, png: Buffer) {
  await page.evaluate(async (base64) => {
    const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
    await navigator.clipboard.write([new ClipboardItem({ "image/png": new Blob([bytes], { type: "image/png" }) })]);
  }, png.toString("base64"));
}

export async function readClipboardImage(page: Page): Promise<Buffer | null> {
  const base64 = await page.evaluate(async () => {
    for (const item of await navigator.clipboard.read()) {
      if (!item.types.includes("image/png")) continue;
      const bytes = new Uint8Array(await (await item.getType("image/png")).arrayBuffer());
      let text = "";
      for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
      return btoa(text);
    }
    return null;
  });
  return base64 === null ? null : Buffer.from(base64, "base64");
}
//#endregion 🔖️Clipboard

//#region 🔖️Timing
export function statistics(values: readonly number[]) {
  const sorted = [...values].sort((a, b) => a - b);
  const at = (share: number) => Math.round(sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))]! * 10) / 10;
  return sorted.length ? { samples: sorted.length, median: at(0.5), p95: at(0.95), max: at(1) } : { samples: 0 };
}

export async function timed<T>(run: () => Promise<T>) {
  const started = performance.now();
  const value = await run();
  return { value, milliseconds: Math.round(performance.now() - started) };
}

/** 🎞️ Intervals between animation frames of the page while `run` executes, plus its long tasks. */
export async function frameTimes(page: Page, run: () => Promise<void>) {
  const recorder = await page.evaluateHandle(() => {
    const frames: number[] = [];
    const long: number[] = [];
    let last: number | undefined;
    let requested = 0;
    const tick = (now: number) => {
      if (last !== undefined) frames.push(now - last);
      last = now;
      requested = requestAnimationFrame(tick);
    };
    requested = requestAnimationFrame(tick);
    const supportsLongTasks = typeof PerformanceObserver !== "undefined" && PerformanceObserver.supportedEntryTypes.includes("longtask");
    const observer = supportsLongTasks ? new PerformanceObserver(list => {
      for (const entry of list.getEntries()) long.push(entry.duration);
    }) : undefined;
    observer?.observe({ type: "longtask" });
    return () => {
      cancelAnimationFrame(requested);
      const pending = observer?.takeRecords() ?? [];
      observer?.disconnect();
      for (const entry of pending) long.push(entry.duration);
      return { frames, long, supportsLongTasks };
    };
  });
  const stop = async () => {
    try { return await recorder.evaluate(finish => finish()); }
    finally { await recorder.dispose(); }
  };
  try { await run(); }
  catch (error) {
    await stop().catch(() => undefined);
    throw error;
  }
  const result = await stop();
  return { frameInterval: statistics(result.frames), longTasks: statistics(result.long), supportsLongTasks: result.supportsLongTasks };
}

/** ⏱️ Milliseconds from `trigger` to the first composited frame in which the CSS-pixel `probe` satisfies `painted`; null when no frame showed it. */
export async function paintLatency(page: Page, probe: { x: number; y: number }, painted: (rgb: readonly number[]) => boolean, trigger: () => Promise<void>, timeout = 10_000): Promise<number | null> {
  const session = await page.context().newCDPSession(page);
  const frames: { data: string; at: number }[] = [];
  session.on("Page.screencastFrame", (frame: { data: string; sessionId: number; metadata: { timestamp?: number } }) => {
    frames.push({ data: frame.data, at: (frame.metadata.timestamp ?? 0) * 1000 });
    void session.send("Page.screencastFrameAck", { sessionId: frame.sessionId }).catch(() => undefined);
  });
  const viewport = page.viewportSize()!;
  const read = async (data: string) => {
    const { data: rgb, info } = await sharp(Buffer.from(data, "base64")).removeAlpha().raw().toBuffer({ resolveWithObject: true });
    const x = Math.round((probe.x * info.width) / viewport.width), y = Math.round((probe.y * info.height) / viewport.height);
    return [...rgb.subarray((y * info.width + x) * 3, (y * info.width + x) * 3 + 3)];
  };
  try {
    await session.send("Page.startScreencast", { format: "png", everyNthFrame: 1, maxWidth: viewport.width, maxHeight: viewport.height });
    await page.waitForTimeout(300);
    if (frames.length && painted(await read(frames.at(-1)!.data))) return null;
    const started = Date.now();
    await trigger();
    for (let index = 0; Date.now() - started < timeout; ) {
      if (index >= frames.length) { await page.waitForTimeout(20); continue; }
      const frame = frames[index++]!;
      if (frame.at >= started && painted(await read(frame.data))) return Math.round(frame.at - started);
    }
    return null;
  } finally {
    await session.send("Page.stopScreencast").catch(() => undefined);
    await session.detach().catch(() => undefined);
  }
}
//#endregion 🔖️Timing

//#region 🔖️Runner
export class NotChecked extends Error {}

export type Outcome = "pass" | "fail" | "not checked" | "measured";
export type Result = { name: string; outcome: Outcome; reason: string; observed: string[]; metrics: Record<string, unknown>; notes: string[]; consoleErrors: string[]; pageErrors: string[]; failedRequests: string[]; screenshots: string[]; milliseconds: number };

export type CheckContext = {
  readonly address: string;
  /** 🌐️ A fresh isolated browser context with diagnostics collected; storage is never shared between checks. */
  open(options?: BrowserContextOptions): Promise<Page>;
  observed(what: string): void;
  metric(name: string, value: unknown): void;
  note(text: string): void;
};

export type Check = { name: string; title: string; measure?: boolean; timeout?: number; run(context: CheckContext): Promise<void> };

export function watch(page: Page, result: Pick<Result, "consoleErrors" | "pageErrors" | "failedRequests">) {
  const push = (list: string[], line: string) => { if (list.length < 60 && !list.includes(line)) list.push(line); };
  page.on("console", (message) => { if (message.type() === "error") push(result.consoleErrors, message.text().slice(0, 600)); });
  page.on("pageerror", (error) => push(result.pageErrors, error.message.slice(0, 600)));
  page.on("requestfailed", (request) => push(result.failedRequests, `${request.failure()?.errorText ?? "failed"} ${decodeURIComponent(request.url()).slice(0, 300)}`));
  page.on("response", (response) => { if (response.status() >= 400) push(result.failedRequests, `HTTP ${response.status()} ${decodeURIComponent(response.url()).slice(0, 300)}`); });
}

export async function runCheck(check: Check, address: string, outputRoot: string, prepare?: (context: BrowserContext, page: Page) => Promise<void>): Promise<Result> {
  const result: Result = { name: check.name, outcome: "fail", reason: "", observed: [], metrics: {}, notes: [], consoleErrors: [], pageErrors: [], failedRequests: [], screenshots: [], milliseconds: 0 };
  const output = join(outputRoot, check.name);
  await rm(output, { recursive: true, force: true });
  await mkdir(output, { recursive: true });
  const started = performance.now();
  let browser: Browser | undefined;
  const pages: Page[] = [];
  let expired: ReturnType<typeof setTimeout> | undefined;
  try {
    browser = await chromium.launch({ headless: process.env.RASTER_BROWSER_HEADED !== "1", downloadsPath: output, args: browserArgs });
    const context: CheckContext = {
      address,
      open: async (options = {}) => {
        const created = await browser!.newContext({ viewport: { width: 1600, height: 1050 }, locale: "en-US", acceptDownloads: true, ...options });
        await created.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(address).origin });
        const page = await created.newPage();
        page.setDefaultTimeout(30_000);
        watch(page, result);
        await prepare?.(created, page);
        pages.push(page);
        return page;
      },
      observed: (what) => result.observed.push(what),
      metric: (name, value) => { result.metrics[name] = value; },
      note: (text) => result.notes.push(text),
    };
    const limit = check.timeout ?? 600_000;
    await Promise.race([check.run(context), new Promise<never>((_, reject) => { expired = setTimeout(() => reject(new Error(`check exceeded ${limit / 1000} s`)), limit); })]);
    if (result.pageErrors.length) throw new Error(`uncaught page error: ${result.pageErrors[0]}`);
    if (check.measure) {
      const values = Object.values(result.metrics);
      result.outcome = values.length && !values.includes("not checked") ? "measured" : "not checked";
      result.reason = result.outcome === "measured" ? "" : "at least one number could not be observed";
    } else if (result.observed.length) result.outcome = "pass";
    else { result.outcome = "not checked"; result.reason = "the check observed nothing"; }
  } catch (error) {
    result.outcome = error instanceof NotChecked ? "not checked" : "fail";
    result.reason = (error instanceof Error ? error.message : String(error)).replace(/\u001b\[[0-9;]*m/g, "").slice(0, 1500);
  } finally {
    clearTimeout(expired);
    if (result.outcome === "fail" || result.outcome === "not checked") {
      for (const [index, page] of pages.entries()) {
        const path = join(output, `failure-${index}.png`);
        await page.screenshot({ path, timeout: 8_000 }).then(() => result.screenshots.push(path), () => result.notes.push(`screenshot ${index} could not be taken`));
      }
    }
    await browser?.close().catch(() => undefined);
    result.milliseconds = Math.round(performance.now() - started);
    await writeFile(join(output, "result.json"), JSON.stringify(result, null, 2));
  }
  return result;
}

export function report(result: Result) {
  console.log(`[${result.outcome.toUpperCase()}] ${result.name} (${Math.round(result.milliseconds / 1000)} s)${result.reason ? `: ${result.reason}` : ""}`);
  for (const [name, value] of Object.entries(result.metrics)) console.log(`  ${name}: ${JSON.stringify(value)}`);
  for (const note of result.notes) console.log(`  note: ${note}`);
  for (const [label, list] of [["page error", result.pageErrors], ["console error", result.consoleErrors], ["failed request", result.failedRequests]] as const) {
    for (const line of list.slice(0, 8)) console.log(`  ${label}: ${line}`);
    if (list.length > 8) console.log(`  ${label}: ${list.length - 8} more in result.json`);
  }
  for (const path of result.screenshots) console.log(`  screenshot: ${path}`);
}
//#endregion 🔖️Runner
