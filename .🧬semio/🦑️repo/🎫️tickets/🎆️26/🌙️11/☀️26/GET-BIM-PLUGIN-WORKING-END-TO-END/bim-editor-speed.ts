import { pagesWindowSurface } from "./site/window-surface.mjs";
/** 🏎️ Reaction speed of the BIM editor in a real browser: real pointer and key events, visible change read off the canvas (or the table DOM) after the scene revision moved, median, p95 and maximum per action against its target. Missed targets are reported; only functional failures exit non-zero.
 *
 * Usage: `repo tools exec --light bun -- <this file> --url <origin> --model default|house|office|empty --out <file.json> [--samples 8] [--memory on|off] [--bytes on|off] [--gpu on|off]`. */
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { navigationWitnessV1, bimSpeedFixtureIdsV1, bimSpeedModelFingerprintV1, bimSpeedModelsV1, speedCanMissV1 } from "./bim-speed-proof.ts";

export const MODELS = ["default", "house", "office", "empty"] as const;
export type Options = Readonly<{ url: string; model: (typeof MODELS)[number]; out: string; samples: number; memory: boolean; bytes: boolean; gpu: boolean }>;

/** 🧾️ The command line, refused whole when a flag is unknown or a value is missing. */
export function parseOptions(argv: readonly string[]): Options {
  const values: Record<string, string> = { url: "", model: "house", out: "", samples: "8", memory: "on", bytes: "on", gpu: "on" };
  for (let index = 0; index < argv.length; index += 2) {
    const flag = argv[index]!.replace(/^--/u, "");
    if (!argv[index]!.startsWith("--") || !(flag in values) || argv[index + 1] === undefined) throw new Error(`unknown or unfinished option ${argv[index]}`);
    values[flag] = argv[index + 1]!;
  }
  const samples = Number(values.samples);
  if (!values.url || !values.out) throw new Error("--url and --out are required");
  if (!(MODELS as readonly string[]).includes(values.model!)) throw new Error(`--model is one of ${MODELS.join(", ")}`);
  if (!Number.isInteger(samples) || samples < 1) throw new Error("--samples is a positive integer");
  for (const flag of ["memory", "bytes", "gpu"]) if (values[flag] !== "on" && values[flag] !== "off") throw new Error(`--${flag} is on or off`);
  return { url: new URL(values.url!).origin, model: values.model as Options["model"], out: resolve(values.out!), samples, memory: values.memory === "on", bytes: values.bytes === "on", gpu: values.gpu === "on" };
}

/** 📊️ Median (mean of the middle pair), nearest-rank p95 and maximum; `met` compares the p95 with the target and is null without samples or target. */
export function summarize(samples: readonly number[], targetMs: number | null) {
  const sorted = [...samples].sort((left, right) => left - right);
  const count = sorted.length;
  const round = (value: number) => Math.round(value * 10) / 10;
  if (count === 0) return { count, medianMs: null, p95Ms: null, maxMs: null, targetMs, met: null };
  const median = (sorted[(count - 1) >> 1]! + sorted[count >> 1]!) / 2;
  const p95 = sorted[Math.ceil(0.95 * count) - 1]!;
  return { count, medianMs: round(median), p95Ms: round(p95), maxMs: round(sorted[count - 1]!), targetMs, met: targetMs === null ? null : p95 <= targetMs };
}

/** 🖱️ Commits eight alternating moves of one wall, sampling previews only on the first move. */
export async function runDragCommitsV1(start: number, displacement: number, input: Readonly<{
  select: (y: number) => Promise<void>; press: () => Promise<void>; preview: (y: number) => Promise<void>;
  move: (y: number) => Promise<void>; release: () => Promise<void>; cleanup: () => Promise<void>;
}>): Promise<void> {
  const end = start + displacement;
  if (!Number.isFinite(start) || !Number.isFinite(end) || start < 0 || start > 1 || end < 0 || end > 1 || displacement === 0) throw new Error("drag bounds are invalid");
  for (let turn = 0; turn < 8; turn += 1) {
    const from = turn % 2 ? end : start, to = turn % 2 ? start : end;
    await input.select(from);
    let pressed = false;
    try {
      pressed = true;
      await input.press();
      if (turn === 0) for (let index = 1; index <= 8; index += 1) await input.preview(start + displacement * index / 8);
      else await input.move(to);
      await input.release();
      pressed = false;
    } finally {
      if (pressed) await input.cleanup();
    }
  }
}

/** 🎯️ Drives the measured drag action on one plan wall and observes both commit surfaces. */
export async function measureDragCommitsV1<T>(page: Readonly<{
  mouse: Readonly<{ click: (x: number, y: number) => Promise<unknown>; down: () => Promise<unknown>; move: (x: number, y: number) => Promise<unknown>; up: () => Promise<unknown> }>;
  waitForTimeout: (ms: number) => Promise<unknown>;
}>, plan: Readonly<{ at: (x: number, y: number) => [number, number] }>, y: number, measure: Readonly<{
  act: (type: string, windows: string[], input: () => Promise<unknown>, waitMs: number) => Promise<T>;
  record: (name: string, sample: T, revised: boolean) => void; committed: (name: string, sample: T) => void;
}>): Promise<void> {
  await runDragCommitsV1(y, 0.08, {
    select: async at => { await page.mouse.click(...plan.at(0.35, at)); await page.waitForTimeout(500); },
    press: async () => { await page.mouse.down(); },
    preview: async at => { measure.record("drag", await measure.act("pointermove", [WINDOWS.plan], () => page.mouse.move(...plan.at(0.35, at)), 600), false); },
    move: async at => { await page.mouse.move(...plan.at(0.35, at)); },
    release: async () => { measure.committed("commitDrag", await measure.act("pointerup", [WINDOWS.plan, WINDOWS.world], () => page.mouse.up(), 30000)); },
    cleanup: async () => { await page.mouse.up(); },
  });
}

/** 🧮️ Guest linear memory in bytes named by one console line, the per-turn trace or the ceiling warning. */
export function guestMemoryBytes(line: string): number | null {
  const found = /guest linear memory (?:turn=\d+ bytes=(\d+)|at (\d+) B)/u.exec(line);
  return found ? Number(found[1] ?? found[2]) : null;
}

/** 📦️ Payload bytes of one worker message: binary and number arrays by length, strings by UTF-16 length; stops after `budget` values. */
export function messageBytes(value: unknown, budget = 200000): number {
  let total = 0, visits = 0;
  const walk = (item: unknown): void => {
    if (++visits > budget || item === null) return;
    if (typeof item === "string") total += item.length;
    else if (typeof item === "number" || typeof item === "boolean" || typeof item === "bigint") total += 8;
    else if (item instanceof ArrayBuffer) total += item.byteLength;
    else if (ArrayBuffer.isView(item)) total += item.byteLength;
    else if (Array.isArray(item)) if (typeof item[0] === "number") total += item.length; else item.forEach(walk);
    else if (item instanceof Map) item.forEach(walk);
    else if (typeof item === "object") Object.values(item as object).forEach(walk);
  };
  walk(value);
  return total;
}

/** 🖥️ The browser arguments that draw on the platform's GPU in place of the repository's software renderer. */
export function gpuArguments(args: readonly string[], platform: string, gpu: boolean): string[] {
  if (!gpu) return [...args];
  const angle = platform === "darwin" ? "metal" : platform === "win32" ? "d3d11" : "vulkan";
  return [...args.filter((argument) => !/swiftshader|--use-gl=|--use-angle=/u.test(argument)), `--use-angle=${angle}`, "--enable-gpu", "--ignore-gpu-blocklist"];
}

/** 👁️ Whether a frame's wait reads a window's canvas back: a readback costs a render, so with more than one window watched it waits for the sign that the answer can be there, the moved geometry revision or an installed patch. */
export function readDue(watched: number, awaitsGeometry: boolean, installed: boolean, revised: boolean): boolean {
  return watched === 1 || (awaitsGeometry ? revised : installed || revised);
}

/** 🩺️ The in-page probe, serialised into the page before any application script runs. */
export function installProbe(sizeOf: (value: unknown) => number, countBytes: boolean, due: typeof readDue, windowSurface: typeof pagesWindowSurface) {
  const marks: { name: string; start: number; duration: number; surfaceId: string; instanceId?: number }[] = [];
  const traffic = { bytes: 0, messages: 0 };
  const probe: Record<string, unknown> = { marks, traffic };
  (globalThis as unknown as { __bimSpeed: unknown }).__bimSpeed = probe;
  new PerformanceObserver((list) => {
    for (const entry of list.getEntries()) {
      if (!entry.name.startsWith("semio.hop.")) continue;
      const { surfaceId, instanceId } = (entry as PerformanceMeasure).detail ?? {};
      marks.push({ name: entry.name.slice(10), start: entry.startTime, duration: entry.duration, surfaceId: String(surfaceId ?? ""), instanceId: typeof instanceId === "number" ? instanceId : undefined });
    }
  }).observe({ entryTypes: ["measure"] });
  if (countBytes) {
    const Native = globalThis.Worker;
    globalThis.Worker = class extends Native {
      constructor(url: string | URL, options?: WorkerOptions) {
        super(url, options);
        this.addEventListener("message", (event) => { traffic.messages += 1; traffic.bytes += sizeOf(event.data); });
      }
      postMessage(message: unknown, transfer?: unknown) {
        traffic.messages += 1;
        traffic.bytes += sizeOf(message);
        super.postMessage(message, transfer as Transferable[]);
      }
    } as typeof Worker;
  }
  const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, kind: string, attributes?: object) {
    return getContext.call(this, kind, kind.startsWith("webgl") ? { ...attributes, preserveDrawingBuffer: true } : attributes);
  } as typeof HTMLCanvasElement.prototype.getContext;
  const scratch = document.createElement("canvas");
  scratch.width = scratch.height = 256;
  const surface = (windowId: string) => document.querySelector<HTMLElement>(windowSurface(windowId));
  const read = (windowId: string) => {
    const element = surface(windowId);
    const canvases = element ? [...element.querySelectorAll("canvas")].filter((canvas) => canvas.width > 0 && canvas.height > 0) : [];
    const context = scratch.getContext("2d", { willReadFrequently: true })!;
    context.clearRect(0, 0, 256, 256);
    context.imageSmoothingQuality = "high";
    for (const canvas of canvases) context.drawImage(canvas, 0, 0, 256, 256);
    const pixels = new Uint32Array(context.getImageData(0, 0, 256, 256).data.buffer);
    let hash = 2166136261, uniform = true;
    for (const pixel of pixels) { hash = Math.imul(hash ^ pixel, 16777619); uniform &&= pixel === pixels[0]; }
    return { hash: hash >>> 0, blank: canvases.length === 0 || uniform, revision: element?.getAttribute("data-world-geometry-revision") ?? "" };
  };
  const nextFrame = (deadline: number) => new Promise<number | null>((done) => {
    const delay = deadline - performance.now();
    if (delay <= 0) { done(null); return; }
    let frame: number | undefined, channel: MessageChannel | undefined;
    const finish = (at: number | null) => {
      clearTimeout(timer);
      if (frame !== undefined) cancelAnimationFrame(frame);
      channel?.port1.close();
      channel?.port2.close();
      done(at !== null && at < deadline ? at : null);
    };
    const timer = setTimeout(() => finish(null), delay);
    frame = requestAnimationFrame(() => {
      channel = new MessageChannel();
      channel.port1.onmessage = () => finish(performance.now());
      channel.port2.postMessage(0);
    });
  });
  const capture = <T>(type: string, waitMs: number, onEvent: (event: Event) => T) => new Promise<Awaited<T> | null>((done, fail) => {
    function receive(event: Event) {
      clearTimeout(timer);
      try { void Promise.resolve(onEvent(event)).then(done, fail); } catch (error) { fail(error); }
    }
    const timer = setTimeout(() => {
      removeEventListener(type, receive, true);
      done(null);
    }, Math.max(waitMs, 5000));
    addEventListener(type, receive, { capture: true, once: true });
  });
  probe.read = read;
  const hasCurrentWorldDraw = (element: HTMLElement, allowEmpty = false) => {
    const scene = element.getAttribute("data-meshes-json") !== null ? element : element.querySelector<HTMLElement>("[data-meshes-json]");
    const meshes = scene?.getAttribute("data-meshes-json") ?? "";
    if (!scene || scene.querySelector("progress")) return false;
    if (allowEmpty && meshes === "[]") return true;
    if (meshes.length <= 2) return false;
    const revision = scene.getAttribute("data-world-geometry-revision");
    const canvas = scene.querySelector<HTMLCanvasElement>("canvas[data-world-geometry-drawn]");
    const vertices = Number(canvas?.dataset.worldGeometryVertices);
    return !!revision && !!canvas && canvas.dataset.worldGeometryRevision === revision &&
      canvas.width > 0 && canvas.height > 0 && Number.isSafeInteger(vertices) && vertices > 0;
  };
  const firstFrames = async (windows: readonly (readonly [string, boolean])[], t0: number, timeoutMs: number, afterCommit?: number) => {
    const baseline = afterCommit === undefined ? [] : windows.map(([windowId]) => read(windowId).hash);
    const frames: (number | null)[] = windows.map(() => null);
    const deadline = t0 + timeoutMs;
    for (let remaining = windows.length; remaining > 0;) {
      const at = await nextFrame(deadline);
      if (at === null) break;
      if (afterCommit !== undefined && !(Number(document.getElementById("playground.navbar.fixture")?.getAttribute("data-commit-sequence")) > afterCommit)) continue;
      for (const [index, [windowId, world]] of windows.entries()) {
        if (frames[index] !== null) continue;
        const element = surface(windowId);
        if (!element || element.querySelector("progress") || (world && !hasCurrentWorldDraw(element))) continue;
        const pixels = read(windowId);
        if (pixels.blank || pixels.hash === baseline[index]) continue;
        frames[index] = at - t0;
        remaining -= 1;
      }
    }
    return frames;
  };
  probe.firstFrames = firstFrames;
  probe.firstComplete = async (windowId: string, world: boolean, timeoutMs: number) => (await firstFrames([[windowId, world]], 0, performance.now() + timeoutMs))[0];
  probe.watchFixture = (windows: readonly (readonly [string, boolean])[], before: number, timeoutMs: number) => {
    probe.pending = capture("pointerup", timeoutMs, event => firstFrames(windows, event.timeStamp, timeoutMs, before));
  };
  probe.arm = (type: string, windows: string[], waitMs: number, geometry: boolean) => {
    const baseline = windows.map(read);
    const from = { marks: marks.length, bytes: traffic.bytes, messages: traffic.messages };
    probe.pending = capture(type, waitMs, async (event) => {
      const t0 = event.timeStamp;
      const deadline = t0 + waitMs;
      const rows = windows.map((windowId, index) => ({ windowId, changeMs: null as number | null, revisedMs: null as number | null, blankFrames: 0, before: baseline[index]! }));
      let sampling = 0, nextMark = from.marks;
      const patched = new Set<string>();
      while (rows.some((row) => (type === "pointermove" ? row.changeMs : row.revisedMs) === null)) {
        const at = await nextFrame(deadline);
        if (at === null) break;
        for (; nextMark < marks.length; nextMark += 1) {
          const mark = marks[nextMark]!;
          const owner = `${mark.instanceId}:`;
          if (mark.name === "patch.install" && mark.start >= t0 && mark.instanceId !== undefined && mark.surfaceId.startsWith(owner)) patched.add(mark.surfaceId.slice(owner.length));
        }
        for (const row of rows) {
          const installed = patched.has(`window:${row.windowId}`);
          const element = surface(row.windowId);
          const revised = (element?.getAttribute("data-world-geometry-revision") ?? "") !== row.before.revision;
          const awaitsWorld = geometry && !!row.before.revision;
          if (!due(rows.length, awaitsWorld, installed, revised)) continue;
          if (awaitsWorld && revised && (!element || !hasCurrentWorldDraw(element, true))) continue;
          const started = performance.now();
          const now = read(row.windowId);
          sampling = Math.max(sampling, performance.now() - started);
          if (now.blank) row.blankFrames += 1;
          if (now.hash === row.before.hash) continue;
          row.changeMs ??= at - t0;
          if (row.revisedMs === null && (!geometry || !row.before.revision || now.revision !== row.before.revision) && installed) row.revisedMs = at - t0;
        }
      }
      let seen = -1;
      while (seen !== marks.length && performance.now() - t0 < waitMs + 5000) { seen = marks.length; await new Promise((settled) => setTimeout(settled, 300)); }
      const stages: Record<string, number> = {};
      const installedSurfaces = new Set<string>();
      for (const mark of marks.slice(from.marks)) {
        if (mark.start < t0) continue;
        stages[mark.name] = (stages[mark.name] ?? 0) + 1;
        if (mark.name === "patch.install") installedSurfaces.add(mark.surfaceId);
      }
      return { surfaces: [...installedSurfaces], rows: rows.map(({ before: _before, ...row }) => row), stages, bytes: traffic.bytes - from.bytes, messages: traffic.messages - from.messages, samplingMs: sampling };
    });
  };
  probe.watchSchedule = (windowId: string, waitMs: number) => {
    const element = surface(windowId);
    const headings = (node: Element | null) => Array.from(node?.querySelectorAll("table thead th") ?? [], header => header.textContent?.trim() ?? "");
    const catalog = '[data-row-id^="preset:"], button[title="Show"]';
    const original = JSON.stringify(headings(element));
    const displayed = () => {
      const current = surface(windowId), columns = headings(current);
      return columns.length > 0 && JSON.stringify(columns) !== original && !current?.querySelector(catalog);
    };
    probe.pending = element?.querySelector(catalog) ? capture("pointerup", waitMs, async (event) => {
      const deadline = event.timeStamp + waitMs;
      const changed = await new Promise<boolean>((done) => {
        const finish = (seen: boolean) => { clearTimeout(timer); observer.disconnect(); done(seen); };
        const observer = new MutationObserver(() => { if (displayed()) finish(true); });
        const timer = setTimeout(() => finish(false), Math.max(0, deadline - performance.now()));
        observer.observe(element.parentElement ?? element, { subtree: true, childList: true, characterData: true });
      });
      const at = changed ? await nextFrame(deadline) : null;
      return { changeMs: at === null || !displayed() ? null : at - event.timeStamp };
    }) : Promise.resolve(null);
  };
  probe.frames = async () => {
    const gaps: number[] = [];
    let last: number | undefined, frame: number;
    const tick = (now: number) => {
      if (last !== undefined) gaps.push(now - last);
      last = now;
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    if (await nextFrame(performance.now() + 1000) === null) {
      cancelAnimationFrame(frame);
      throw Error("No starting animation frame");
    }
    probe.stopFrames = async () => {
      try {
        if (await nextFrame(performance.now() + 1000) === null) throw Error("No ending animation frame");
        return gaps;
      } finally { cancelAnimationFrame(frame); }
    };
  };
}

type Row = { windowId: string; changeMs: number | null; revisedMs: number | null; blankFrames: number };
type Sample = { surfaces: string[]; rows: Row[]; stages: Record<string, number>; bytes: number; messages: number; samplingMs: number };

type FixtureSelection = {
  open(): Promise<unknown>;
  close(): Promise<unknown>;
  selected(id: string): Promise<boolean>;
  sequence(): Promise<number>;
  arm(before: number): Promise<unknown>;
  pick(id: string): Promise<unknown>;
  committed(before: number): Promise<number>;
  frames(): Promise<(number | null)[] | null>;
};

/** 🏠 Selects an exact example and waits for an applied actor input before measuring its frames. */
export async function selectSpeedFixtureV1(model: string, operation: FixtureSelection) {
  const id = bimSpeedFixtureIdsV1[model];
  if (!Object.hasOwn(bimSpeedFixtureIdsV1, model) || !id) throw new Error("Unknown speed fixture " + model);
  await operation.open();
  if (await operation.selected(id)) {
    const before = await operation.sequence();
    await operation.pick(id === "house" ? "office" : "house");
    if (await operation.committed(before) <= before) throw new Error("Fixture switch did not advance");
    await operation.open();
  }
  const before = await operation.sequence();
  await operation.arm(before);
  await operation.pick(id);
  const after = await operation.committed(before);
  if (after <= before) throw new Error("Fixture switch did not advance");
  const frames = await operation.frames();
  await operation.open();
  try {
    if (!await operation.selected(id)) throw new Error("Fixture selection differs from the requested model");
  } finally { await operation.close(); }
  return { fixture: { id, before, after }, frames };
}

/** 🎯 Records observable navigation outside the measured frame interval. */
export async function witnessSpeedGestureV1(kind: string, read: () => Promise<unknown>, measure: () => Promise<void>) {
  const before = await read();
  await measure();
  const after = await read();
  if (!navigationWitnessV1(kind, before, after)) throw Error("Navigation did not change the viewport");
  return { kind, before, after };
}

const WINDOWS = { plan: "bim-edit-plan", world: "bim-edit-world", section: "bim-edit-section", schedule: "bim-edit-schedule" } as const;
const METHOD = {
  open: "ms from the example picker input to the first changed nonblank frame after its applied sequence, with no view progress bar and with a current geometry draw for a named 3D example",
  change: "ms from the input event's timeStamp to the first frame whose 256x256 downsample of the window's canvases, or 3D geometry revision, differs from before the event; read in a task after the frame callback, and with more than one window watched only once a patch was installed (3D: once the geometry revision moved)",
  revised: "as above, but only counted once a patch.install span for that window's surface started after the event and, for a 3D commit, drag or undo, after the new geometry revision is drawn or the scene becomes empty",
  dom: "ms from pointerup to the first frame showing the schedule instead of its catalog",
  frames: "intervals between animation frames while the gesture runs, no canvas sampling",
  trips: "semio.hop.* spans started per action (invoke = guest commands, refresh.turn = guest render turns)",
  bytes: "payload bytes of messages posted to and received from dedicated workers, estimated by walking them; includes non-guest workers and slows large messages slightly",
  memory: "largest guest linear memory reported by the guest trace in a separate run with SEMIO_RUNTIME_DIAGNOSTICS=1",
};

async function main(options: Options): Promise<number> {
  const workspace = process.cwd();
  const load = (path: string) => import(pathToFileURL(resolve(process.env.BIM_SOURCE_ROOT ?? workspace, path)).href);
  const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(workspace);
  const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
  const failures: string[] = [];
  const skipped: string[] = [];
  const latency: Record<string, number[]> = {};
  const traffic: Record<string, { bytes: number[]; messages: number[]; stages: Record<string, number>[] }> = {};
  const blank: Record<string, number> = {};
  const unseen: Record<string, number> = {};
  const surfaces = new Set<string>();
  const navigation: Record<string, { kind: string; before: unknown; after: unknown; observationsMs: number[] }[]> = {};
  const open: Record<string, number | null> = {};
  let fixture: { id: string; before: number; after: number; fingerprint: string } | null = null;
  let samplingMs = 0, renderer = "", guestPeakBytes: number | null = null;
  const launch = browserLaunchOptionsV1();
  const browser = await launchBrowserV1({ ...launch, args: gpuArguments(launch.args, process.platform, options.gpu) });

  const boot = async (diagnostics: boolean) => {
    const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-US" });
    page.on("pageerror", (error: Error) => failures.push(`page error: ${error.message}`));
    page.on("console", (message: { text(): string }) => {
      const bytes = guestMemoryBytes(message.text());
      if (bytes !== null) guestPeakBytes = Math.max(guestPeakBytes ?? 0, bytes);
    });
    if (diagnostics) await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
    await page.addInitScript(`(${installProbe})(${messageBytes}, ${options.bytes && !diagnostics}, ${readDue}, ${pagesWindowSurface})`);
    await page.goto(`${options.url}/`, { waitUntil: "domcontentloaded", timeout: 120000 });
    await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 300000 });
    return page;
  };

  type Page = Awaited<ReturnType<typeof boot>>;
  const call = <T>(page: Page, expression: string) => page.evaluate(expression) as Promise<T>;
  const prepare = async (page: Page) => {
    const windows = [[WINDOWS.plan, false], [WINDOWS.world, options.model !== "empty"]] as const;
    if (options.model === "default") {
      const at = await call<number>(page, "performance.now()");
      const frames = await call<(number | null)[]>(page, `__bimSpeed.firstFrames(${JSON.stringify(windows)}, 0, ${at + 600000})`);
      return { frames, fixture: null };
    }
    const picker = page.locator('[id="playground.navbar.fixture"]').first();
    const option = (id: string) => page.locator(`[role="option"][data-value="${id}"]`).locator("visible=true").first();
    const sequence = async () => Number(await picker.getAttribute("data-commit-sequence")) || 0;
    return selectSpeedFixtureV1(options.model, {
      open: () => picker.click({ timeout: 60000 }),
      close: () => page.keyboard.press("Escape"),
      selected: async (id) => (await option(id).getAttribute("aria-selected", { timeout: 30000 })) === "true",
      sequence,
      arm: (before) => call(page, `__bimSpeed.watchFixture(${JSON.stringify(windows)}, ${before}, 180000)`),
      pick: (id) => option(id).click({ timeout: 30000 }),
      committed: async (before) => {
        await page.waitForFunction(value => Number(document.getElementById("playground.navbar.fixture")?.getAttribute("data-commit-sequence")) > value, before, { timeout: 180000 });
        return sequence();
      },
      frames: () => call<(number | null)[] | null>(page, "__bimSpeed.pending"),
    });
  };
  const verifyNativeFixture = async (page: Page) => {
    const spec = bimSpeedModelsV1[options.model]!;
    if (spec.asset) {
      const expected = JSON.parse((await readFile(resolve(process.env.BIM_SOURCE_ROOT ?? workspace, spec.asset))).toString("utf8"));
      if (bimSpeedModelFingerprintV1(expected, options.model) !== spec.fingerprint) throw Error("Pinned benchmark fixture differs from the held candidate");
    }
    const { createDriver } = await import("./bim-editor-driver.ts");
    const directory = dirname(options.out);
    await mkdir(directory, { recursive: true });
    const scratch = await mkdtemp(join(directory, ".fixture-"));
    try {
      const driver = createDriver(page, options.url, scratch);
      const exported = await driver.download("model.json", () => driver.action("plan", "exportModel", { format: "json" }));
      const fingerprint = bimSpeedModelFingerprintV1(JSON.parse(exported.toString("utf8")), options.model);
      if (fingerprint !== spec.fingerprint) throw Error("Native BIM export does not match the selected speed fixture");
      return fingerprint;
    } finally { await rm(scratch, { recursive: true, force: true }); }
  };
  const box = async (page: Page, windowId: string) => {
    const found = await page.locator(pagesWindowSurface(windowId)).first().boundingBox({ timeout: 60000 });
    if (!found) throw new Error(`${windowId} has no visible surface`);
    return { at: (x: number, y: number): [number, number] => [found.x + found.width * x, found.y + found.height * y] };
  };
  const act = async (page: Page, type: string, windows: string[], input: () => Promise<unknown>, waitMs: number): Promise<Sample> => {
    await call(page, `__bimSpeed.arm(${JSON.stringify(type)}, ${JSON.stringify(windows)}, ${waitMs}, ${type !== "pointermove" && waitMs > 10000})`);
    await input();
    const sample = await call<Sample | null>(page, "__bimSpeed.pending");
    if (!sample) throw new Error(`Browser did not deliver ${type}`);
    return sample;
  };
  const record = (name: string, sample: Sample, revised: boolean) => {
    samplingMs = Math.max(samplingMs, sample.samplingMs);
    for (const surfaceId of sample.surfaces) surfaces.add(surfaceId);
    for (const row of sample.rows) {
      const view = row.windowId.replace("bim-edit-", "");
      const value = revised ? row.revisedMs : row.changeMs;
      latency[`${name}.${view}`] ??= [];
      if (value !== null) latency[`${name}.${view}`]!.push(value);
      else {
        const action = `${name}.${view}`;
        unseen[action] = (unseen[action] ?? 0) + 1;
        if (!speedCanMissV1(options.model, action)) failures.push(`${action}: no visible result`);
      }
      blank[`${name}.${view}`] = (blank[`${name}.${view}`] ?? 0) + row.blankFrames;
    }
    const entry = (traffic[name] ??= { bytes: [], messages: [], stages: [] });
    entry.bytes.push(sample.bytes);
    entry.messages.push(sample.messages);
    entry.stages.push(sample.stages);
  };
  const committed = (name: string, sample: Sample) => {
    record(name, sample, true);
    const plan = sample.rows.find((row) => row.windowId === WINDOWS.plan);
    if (plan && plan.changeMs === null) failures.push(`${name}: the plan never changed`);
  };
  const gesture = async (page: Page, name: string, windowId: string, kind: "canvas" | "camera", run: () => Promise<void>) => {
    const read = async () => {
      if (kind === "camera") {
        const value = await page.locator(pagesWindowSurface(windowId)).first().getAttribute("data-viewport-camera-json");
        return value ? JSON.parse(value) : null;
      }
      const value = await call<{hash:number;blank:boolean}>(page, `__bimSpeed.read(${JSON.stringify(windowId)})`);
      return value.blank ? null : value.hash;
    };
    let observationsMs: number[] = [];
    const witness = await witnessSpeedGestureV1(kind, read, async () => {
      await call(page, "__bimSpeed.frames()");
      try { await run(); }
      finally { observationsMs = await call<number[]>(page, "__bimSpeed.stopFrames()"); }
    });
    (navigation[name] ??= []).push({ ...witness, observationsMs });
  };
  const step = async (name: string, run: () => Promise<void>) => {
    try { await run(); } catch (error) { failures.push(`${name}: ${error instanceof Error ? error.message.split("\n")[0] : String(error)}`); }
  };
  const drawWall = async (page: Page, row: number, measure: boolean) => {
    const plan = await box(page, WINDOWS.plan);
    const y = 0.08 + 0.035 * row;
    await page.mouse.click(...plan.at(0.2, 0.5));
    await page.keyboard.press("w");
    await page.mouse.click(...plan.at(0.2, y));
    if (measure) for (let index = 1; index <= options.samples; index += 1) record("wallPreview", await act(page, "pointermove", [WINDOWS.plan], () => page.mouse.move(...plan.at(0.2 + (0.3 * index) / options.samples, y)), 600), false);
    await page.mouse.move(...plan.at(0.5, y));
    await page.waitForTimeout(500);
    committed("commitWall", await act(page, "pointerup", [WINDOWS.plan, WINDOWS.world], () => page.mouse.click(...plan.at(0.5, y)), 30000));
    await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    return y;
  };

  try {
    const page = await boot(false);
    const prepared = await prepare(page);
    for (const [index, view] of ["plan", "world"].entries()) {
      open[view] = prepared.frames?.[index] ?? null;
      if (open[view] === null) failures.push(`open: ${view} never became complete`);
    }
    if (prepared.fixture) fixture = { ...prepared.fixture, fingerprint: await verifyNativeFixture(page) };
    renderer = await page.evaluate(() => { const gl = document.createElement("canvas").getContext("webgl2"); const info = gl?.getExtension("WEBGL_debug_renderer_info"); return gl && info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : "unknown"; });

    await step("hover", async () => {
      for (const windowId of [WINDOWS.plan, WINDOWS.world]) {
        const view = await box(page, windowId);
        for (let index = 0; index < options.samples * 3; index += 1) record("hover", await act(page, "pointermove", [windowId], () => page.mouse.move(...view.at(0.25 + 0.5 * ((index * 0.37) % 1), 0.25 + 0.5 * ((index * 0.61) % 1))), 500), false);
      }
    });
    for (let index = 0; index < Math.min(options.samples, 8); index += 1) await step("wall", async () => { await drawWall(page, index, index === 0); });
    await step("drag", async () => {
      const y = await drawWall(page, 9, false);
      const plan = await box(page, WINDOWS.plan);
      await measureDragCommitsV1(page, plan, y, { act: (type, windows, input, waitMs) => act(page, type, windows, input, waitMs), record, committed });
    });
    await step("property", async () => {
      const y = await drawWall(page, 11, false);
      const plan = await box(page, WINDOWS.plan);
      await page.mouse.click(...plan.at(0.35, y));
      const axis = () => page.locator('[id$="/bim-properties.axis.input"], [data-ui-node-key="bim-properties.axis.input"]').first();
      if (!(await axis().isVisible())) {
        const tab = (name: string) => page.getByRole("tab", { name, exact: true }).or(page.locator('[data-slot="panel-tab-button"]').filter({ hasText: new RegExp(`^${name}$`, "u") })).locator("visible=true").first();
        if (!(await tab("Properties").isVisible())) await tab("Inspection").click();
        if (!(await axis().isVisible())) await tab("Properties").click();
      }
      await axis().waitFor({ state: "visible", timeout: 30000 });
      const value: string = await axis().inputValue();
      const [start, end] = value.split("→").map(part => part.trim().split(",").map(Number));
      for (let index = 1; index <= Math.min(options.samples, 8); index += 1) {
        await axis().click();
        await page.keyboard.press("ControlOrMeta+a");
        await page.keyboard.type(`${start![0]}, ${start![1]} → ${end![0]! + (index % 2 ? 1 : 0.5)}, ${end![1]}`);
        committed("changeProperty", await act(page, "keydown", [WINDOWS.plan, WINDOWS.world], () => page.keyboard.press("Enter"), 30000));
        await page.waitForTimeout(500);
      }
    });
    await step("undo", async () => {
      for (let index = 0; index < Math.min(options.samples, 4); index += 1) committed("undo", await act(page, "keydown", [WINDOWS.plan, WINDOWS.world], () => page.keyboard.press("ControlOrMeta+z"), 30000));
    });
    await step("storey", async () => {
      const plan = await box(page, WINDOWS.plan);
      await page.mouse.click(...plan.at(0.05, 0.05));
      for (let index = 0; index < options.samples; index += 1) {
        const sample = await act(page, "keydown", [WINDOWS.plan, WINDOWS.world, WINDOWS.section], () => page.keyboard.press(index % 2 ? "PageDown" : "PageUp"), 10000);
        record("switchStorey", sample, true);
        if (sample.rows[0]!.changeMs === null) (options.model === "empty" ? skipped : failures).push("switchStorey: the plan never changed");
      }
    });
    await step("schedule", async () => {
      const table = page.locator(pagesWindowSurface(WINDOWS.schedule)).first();
      const tab = page.locator(`[data-slot="mode-dock-tab"][data-window-id="${WINDOWS.schedule}"] [role="tab"]`).first();
      if (!(await table.isVisible()) && (await tab.count()) > 0) await tab.click();
      const show = table.locator('button[title="Show"]').or(table.getByRole("button", { name: "Show", exact: true }));
      if ((await show.count()) === 0) { (options.model === "empty" ? skipped : failures).push("schedule: no schedule offers Show"); return; }
      await call(page, `__bimSpeed.watchSchedule(${JSON.stringify(WINDOWS.schedule)}, 30000)`);
      await show.first().click();
      const report = await call<{ changeMs: number | null } | null>(page, "__bimSpeed.pending");
      const changeMs = report?.changeMs ?? null;
      if (changeMs === null) failures.push("schedule: the table never became visible");
      else latency["openSchedule.schedule"] = [changeMs];
    });
    await step("navigation", async () => {
      const plan = await box(page, WINDOWS.plan);
      const world = await box(page, WINDOWS.world);
      await gesture(page, "panPlan", WINDOWS.plan, "canvas", async () => {
        await page.mouse.move(...plan.at(0.5, 0.5));
        await page.mouse.down({ button: "middle" });
        for (let index = 1; index <= 30; index += 1) await page.mouse.move(...plan.at(0.5 + index / 100, 0.5 + index / 200));
        await page.mouse.up({ button: "middle" });
      });
      for (const [name, windowId, kind, view] of [["zoomPlan", WINDOWS.plan, "canvas", plan], ["zoomWorld", WINDOWS.world, "camera", world]] as const) {
        for (const delta of [-120, 120]) await gesture(page, name, windowId, kind, async () => { await page.mouse.move(...view.at(0.5, 0.5)); for (let index = 0; index < 10; index += 1) { await page.mouse.wheel(0, delta); await page.waitForTimeout(16); } });
      }
      await gesture(page, "orbitWorld", WINDOWS.world, "camera", async () => {
        await page.mouse.move(...world.at(0.5, 0.5));
        await page.mouse.down();
        for (let index = 1; index <= 60; index += 1) { await page.mouse.move(...world.at(0.5 + index / 300, 0.5 + Math.sin(index / 10) / 10)); await page.waitForTimeout(8); }
        await page.mouse.up();
      });
    });
    await page.close();

    if (options.memory) await step("memory", async () => {
      const diagnosed = await boot(true);
      await prepare(diagnosed);
      const plan = await box(diagnosed, WINDOWS.plan);
      await diagnosed.mouse.click(...plan.at(0.2, 0.5));
      for (const input of ["w", "PageUp", "PageDown"]) await diagnosed.keyboard.press(input);
      await diagnosed.mouse.click(...plan.at(0.2, 0.08));
      await diagnosed.mouse.click(...plan.at(0.5, 0.08));
      await diagnosed.waitForTimeout(15000);
      await diagnosed.close();
    });
  } catch (error) {
    failures.push(`run: ${error instanceof Error ? error.message : String(error)}`);
  } finally {
    await browser.close();
  }

  const target = (name: string): number | null => (/^(hover|wallPreview|drag)\./u.test(name) ? 16 : /^(commitWall|commitDrag|changeProperty|undo|switchStorey)\./u.test(name) ? 100 : null);
  const method = (name: string): string => (name.startsWith("openSchedule") ? METHOD.dom : /^(hover|wallPreview|drag)\./u.test(name) ? METHOD.change : METHOD.revised);
  const actions = Object.fromEntries(Object.entries(latency).map(([name, values]) => {
    const row = summarize(values, target(name));
    const late = (unseen[name] ?? 0) > 0 && !speedCanMissV1(options.model, name);
    return [name, { ...row, observationsMs: values, met: late ? false : row.met, withoutVisibleChange: unseen[name] ?? 0, blankFrames: blank[name] ?? 0, method: method(name) }];
  }));
  const perAction = Object.fromEntries(Object.entries(traffic).map(([name, entry]) => {
    const stages = [...new Set(entry.stages.flatMap(Object.keys))];
    return [name, { bytes: summarize(entry.bytes, null), messages: summarize(entry.messages, null), spans: Object.fromEntries(stages.map((stage) => [stage, summarize(entry.stages.map((row) => row[stage] ?? 0), null).medianMs])) }];
  }));
  const report = {
    model: options.model, fixture, installedSurfaces: [...surfaces], url: options.url, samples: options.samples, renderer, when: new Date().toISOString(), probeSamplingMaxMs: Math.round(samplingMs * 10) / 10,
    open: { ...open, method: options.model === "default" ? "ms since navigation to the first complete frame observed after shell readiness" : METHOD.open },
    actions,
    frames: Object.fromEntries(Object.entries(navigation).map(([name, witnesses]) => {
      const gaps = witnesses.flatMap(witness => witness.observationsMs);
      return [name, { ...summarize(gaps, 16.7), observationsMs: gaps, witnesses, method: METHOD.frames }];
    })),
    perAction: { actions: perAction, trips: METHOD.trips, bytes: options.bytes ? METHOD.bytes : "not measured" },
    guestMemory: { peakBytes: guestPeakBytes, method: METHOD.memory },
    everBlank: Object.entries(blank).filter(([, count]) => count > 0).map(([name, count]) => ({ name, frames: count })),
    missedTargets: Object.entries(actions).filter(([, row]) => row.met === false).map(([name, row]) => `${name}: p95 ${row.p95Ms} ms, target ${row.targetMs} ms, ${row.withoutVisibleChange} without visible change`),
    noVisibleResult: Object.entries(actions).filter(([, row]) => row.count === 0).map(([name]) => name),
    skipped, failures,
  };
  await mkdir(dirname(options.out), { recursive: true });
  await writeFile(options.out, `${JSON.stringify(report, null, 2)}\n`);
  for (const [name, row] of Object.entries(actions)) console.log(`${name.padEnd(28)} n=${row.count} median=${row.medianMs} p95=${row.p95Ms} max=${row.maxMs}${row.met === false ? ` MISSED ${row.targetMs}` : ""}`);
  for (const failure of failures) console.error(`FAILED ${failure}`);
  console.log(`report: ${options.out}`);
  return failures.length === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(await main(parseOptions(process.argv.slice(2))));
