/** 🎯️ Measures the four speed targets of the BIM editor on a server that is already running, and refuses any build but the one asked for. Usage, assumptions and limits: `targets-README.md`.
 *
 * From the repository root: `repo tools exec --light bun -- <this file> --url <origin> [--repeats 10] [--build production|development] [--only open,tool,wall,material] [--out <file.json>] [--component <declared name>] [--open-timeout-ms 600000]`. */
import { createHash } from "node:crypto";
import { gunzipSync } from "node:zlib";
import { mkdir, writeFile } from "node:fs/promises";
import { cpus, freemem, hostname, loadavg, platform, totalmem } from "node:os";
import { dirname, join, resolve } from "node:path";
import { launchEditorPage, WINDOWS, type Page } from "../bim-editor-driver.ts";
import { reactBuild, spread, type ReactSeen } from "./targets-statistics.ts";

const TARGETS = { "open.cold.usable": 3000, "open.cold.complete": 10000, "open.warm.usable": null, "open.warm.complete": null, "tool.key": 100, "wall.delete": 200, "wall.draw": 200, "material.add": 200 } as const;
type Name = keyof typeof TARGETS;
type Load = { at: string; loadAverage: number[] | null; cpuBusy: number | null; freeBytes: number };
type Sample = { name: Name; index: number; ms: number | null; valid: boolean; detail: Record<string, unknown>; before: Load; after: Load };
type Component = { path: string; bytes: number; sha256: string; debugInfo: boolean | null };

const PLAN = WINDOWS.plan;
const options = (() => {
  const values: Record<string, string> = { url: "", repeats: "10", build: "production", only: "open,tool,wall,material", out: "", component: "", "open-timeout-ms": "600000", walls: "", diagnostics: "0" };
  const argv = process.argv.slice(2);
  for (let index = 0; index < argv.length; index += 2) {
    const flag = argv[index]!.replace(/^--/u, "");
    if (!argv[index]!.startsWith("--") || !(flag in values) || argv[index + 1] === undefined) throw new Error(`unknown or unfinished option ${argv[index]}`);
    values[flag] = argv[index + 1]!;
  }
  const repeats = Number(values.repeats), openTimeout = Number(values["open-timeout-ms"]);
  if (!values.url) throw new Error("--url is required");
  if (!Number.isInteger(repeats) || repeats < 10) throw new Error("--repeats is an integer of at least 10");
  if (values.build !== "production" && values.build !== "development") throw new Error("--build is production or development");
  if (!(openTimeout > 0)) throw new Error("--open-timeout-ms is a positive number");
  const walls = values.walls ? Number(values.walls) : null;
  if (walls !== null && !(Number.isInteger(walls) && walls > 0)) throw new Error("--walls is a positive integer");
  const only = new Set(values.only!.split(","));
  for (const part of only) if (!["open", "tool", "wall", "material"].includes(part)) throw new Error(`--only takes open, tool, wall, material, not ${part}`);
  const stamp = new Date().toISOString().replace(/[:.]/gu, "-");
  return { url: new URL(values.url!).origin, repeats, build: values.build, only, openTimeout, component: values.component!, walls, diagnostics: values.diagnostics === "1", out: resolve(values.out || join(import.meta.dir, "..", "🗑️generated", "targets", `${stamp}-${values.build}.json`)) };
})();

const ticks = () => cpus().reduce((sum, cpu) => { const all = Object.values(cpu.times).reduce((left, right) => left + right, 0); return { idle: sum.idle + cpu.times.idle, all: sum.all + all }; }, { idle: 0, all: 0 });
let last = ticks();
const load = (): Load => {
  const now = ticks(), all = now.all - last.all, busy = all > 0 ? 1 - (now.idle - last.idle) / all : null;
  last = now;
  return { at: new Date().toISOString(), loadAverage: platform() === "win32" ? null : loadavg(), cpuBusy: busy === null ? null : Math.round(busy * 1000) / 1000, freeBytes: freemem() };
};

const samples: Sample[] = [];
const trace: string[] = [];
const notes: string[] = [];
const measured: { react?: ReactSeen & { build: string }; served?: string; components?: Component[]; browser?: string; renderer?: string; documentName?: string } = {};
let cancelled = false;
let current: { close(): Promise<void> } | null = null;
const cancel = () => { cancelled = true; void current?.close(); };
process.on("SIGINT", cancel);
process.on("SIGTERM", cancel);

const summaries = () => Object.fromEntries((Object.keys(TARGETS) as Name[]).flatMap((name) => {
  const all = samples.filter((sample) => sample.name === name);
  if (!all.length) return [];
  const valid = all.filter((sample) => sample.valid && sample.ms !== null);
  const loads = valid.flatMap((sample) => [sample.before, sample.after]);
  const target = TARGETS[name];
  const timing = spread(valid.map((sample) => sample.ms!));
  const unanswered = all.filter((sample) => sample.ms === null).length;
  const worst = spread([...valid.map((sample) => sample.ms!), ...Array<number>(unanswered).fill(Number.MAX_SAFE_INTEGER)]).median;
  return [[name, { ...timing, invalid: all.length - valid.length, unanswered, targetMs: target, medianWithinTarget: target === null || worst === null ? null : worst <= target, loadAverage1: spread(loads.flatMap((row) => row.loadAverage?.[0] ?? [])), cpuBusy: spread(valid.flatMap((sample) => sample.after.cpuBusy ?? [])) }]];
}));

const save = async () => {
  await mkdir(dirname(options.out), { recursive: true });
  const machine = { host: createHash("sha256").update(hostname()).digest("hex").slice(0, 8), platform: platform(), cpus: cpus().length, memoryBytes: totalmem() };
  await writeFile(options.out, `${JSON.stringify({ url: options.url, repeats: options.repeats, askedBuild: options.build, declaredComponent: options.component || null, measured, machine, cancelled, notes, summaries: summaries(), samples }, null, 2)}\n`);
};

const keep = async (sample: Sample) => {
  samples.push(sample);
  console.log(`${sample.name} #${sample.index} ${sample.ms === null ? "no result" : `${Math.round(sample.ms)} ms`}${sample.valid ? "" : " INVALID"} | React ${measured.react?.build} | load ${sample.after.loadAverage?.[0]?.toFixed(1) ?? "n/a"} cpu ${sample.after.cpuBusy === null ? "n/a" : `${Math.round(sample.after.cpuBusy * 100)}%`}`);
  await save();
};

/** 🩺️ In the page before React: the hook React registers its renderer with, a watch for the finished and checked plan, and the timers of one input. */
function installTargets(planId: string) {
  const renderers: unknown[] = [];
  Object.assign(globalThis, { __REACT_DEVTOOLS_GLOBAL_HOOK__: { supportsFiber: true, renderers: new Map(), inject(internals: { bundleType: number; version: string; rendererPackageName: string }) { renderers.push({ bundleType: internals.bundleType, version: internals.version, rendererPackageName: internals.rendererPackageName }); return renderers.length; }, checkDCE() {}, onCommitFiberRoot() {}, onPostCommitFiberRoot() {}, onCommitFiberUnmount() {}, onScheduleFiberRoot() {} } });
  const surface = () => document.querySelector<HTMLElement>(`[data-surface-id^="window:"][data-surface-id$='"${planId}"]']`);
  const frame = () => surface()?.closest<HTMLElement>('[data-slot="window"]') ?? null;
  const text = (slot: string) => frame()?.querySelector(`[data-slot="${slot}"]`)?.textContent?.trim() ?? "";
  const nextFrame = () => new Promise<number>((done) => requestAnimationFrame(() => { const channel = new MessageChannel(); channel.port1.onmessage = () => done(performance.now()); channel.port2.postMessage(0); }));
  const shown = (slot: string) => (frame()?.querySelector(`[data-slot="${slot}"]`)?.checkVisibility({ opacityProperty: true, visibilityProperty: true }) ? text(slot) : "");
  const picture = () => (globalThis as unknown as { __bimSpeed: { read(id: string): { hash: number; blank: boolean } } }).__bimSpeed.read(planId);
  const opening = { paintedMs: null as number | null, readyMs: null as number | null, resultMs: null as number | null, usableMs: null as number | null, completeMs: null as number | null, result: "" };
  const watch = async () => {
    let hash: number | null = null, since = 0;
    while (opening.completeMs === null) {
      const at = await nextFrame();
      if (opening.readyMs === null && document.querySelector("[data-semio-os-ready]")) opening.readyMs = at;
      const found = surface();
      const now = found && "__bimSpeed" in globalThis && !found.querySelector("progress") ? picture() : null;
      if (!now || now.blank) hash = null;
      else if (now.hash !== hash) { hash = now.hash; since = at; }
      if (hash !== null) opening.paintedMs ??= at;
      if (opening.resultMs === null && shown("window-tool-result")) { opening.resultMs = at; opening.result = shown("window-tool-result"); }
      if (hash !== null && at - since >= 1500 && opening.readyMs !== null && opening.resultMs !== null) {
        opening.usableMs = Math.max(since, opening.readyMs);
        opening.completeMs = Math.max(opening.usableMs, opening.resultMs);
      }
    }
  };
  void watch();
  const materials = () => Math.max(0, ...[...document.querySelectorAll<HTMLElement>("[role=treeitem]")].filter((row) => { const box = row.getBoundingClientRect(); const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2); return box.height > 0 && hit !== null && row.contains(hit); }).map((row) => Number(/^Material (\d+)/u.exec(row.innerText.trim())?.[1] ?? 0)));
  const toolLine = () => shown("window-tool-step");
  const state: { pending: Promise<unknown> | null } = { pending: null };
  const arm = (what: "tool" | "material", event: "keydown" | "pointerdown", waitMs: number) => {
    const read = what === "tool" ? toolLine : materials;
    const before = read();
    state.pending = new Promise((done) => {
      addEventListener(event, (input) => {
        const t0 = input.timeStamp;
        const observer = new MutationObserver(async () => {
          const now = read();
          if (what === "tool" ? now === before || now === "" : (now as number) <= (before as number)) return;
          observer.disconnect();
          const domMs = performance.now() - t0;
          done({ ms: (await nextFrame()) - t0, domMs, before, after: now, source: what === "tool" ? "window-tool-step" : "treeitem" });
        });
        observer.observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
        setTimeout(() => { observer.disconnect(); done({ ms: null, before, after: read() }); }, waitMs);
      }, { capture: true, once: true });
    });
  };
  const film = (event: "keydown" | "pointerdown", goal: number | null, waitMs: number) => {
    const before = picture().hash;
    state.pending = new Promise((done) => {
      addEventListener(event, async (input) => {
        const t0 = input.timeStamp, changes: { ms: number; hash: number }[] = [];
        let at = t0, hash = before, since = t0, readMs = 0;
        while (at - t0 < waitMs && !(changes.length > 0 && at - since >= 1500 && (goal === null || changes.some((change) => change.hash === goal)))) {
          at = await nextFrame();
          const started = performance.now(), now = picture().hash;
          readMs = Math.max(readMs, performance.now() - started);
          if (now === hash) continue;
          hash = now;
          since = at;
          changes.push({ ms: at - t0, hash });
        }
        done({ before, changes, readMs });
      }, { capture: true, once: true });
    });
  };
  Object.assign(globalThis, { __targets: { renderers, opening, arm, film, state, materials, checked: () => text("window-result-announcement"), picture: () => picture().hash } });
}

/** 📦️ A wasm module as served: plain, or packed with gzip as the static site ships the component (`.wasm.gz.bin`). */
const WASM = /\.wasm(\.gz\.bin)?(\?|$)/u;

/** 🚀️ A browser of its own, so nothing of an earlier sample is kept, with what it loads remembered. */
const start = async () => {
  const launched = await launchEditorPage("en");
  current = launched.browser;
  const loaded = new Map<string, Promise<string> | null>();
  launched.page.context().on("response", (response: any) => {
    const url: string = response.url();
    if (WASM.test(url)) loaded.set(url, null);
    else if (/\/deps\/|\/assets\/|\/@vite\/|\.tsx?(\?|$)/u.test(url)) loaded.set(url, /\/deps\/[^/]*(react|scheduler|chunk-)/u.test(url) ? response.text().catch(() => "") : null);
  });
  launched.page.on("console", (message: any) => { const text: string = message.text(); if (/\[TRACE\] (bim-run|bim-render|count ui\.render) /u.test(text)) trace.push(text); });
  if (options.diagnostics) await launched.page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  await launched.page.addInitScript(`(${installTargets})(${JSON.stringify(PLAN)})`);
  return { ...launched, loaded };
};
type Session = Awaited<ReturnType<typeof start>>;

/** 🗺️ The wasm sections of one module; `.debug_*` sections mean the build carries debug information. */
const debugInfo = (bytes: Buffer): boolean | null => {
  if (bytes.length < 8 || bytes.readUInt32LE(0) !== 0x6d736100) return null;
  let at = 8;
  const number = () => { let value = 0, shift = 0, byte = 0; do { byte = bytes[at++]!; value += (byte & 127) * 2 ** shift; shift += 7; } while (byte & 128); return value; };
  if (bytes.readUInt16LE(4) !== 1) return null;
  while (at < bytes.length) {
    const id = bytes[at++]!, size = number(), end = at + size;
    if (id === 0) { const length = number(); if (bytes.subarray(at, at + length).toString("utf8").startsWith(".debug")) return true; }
    at = end;
  }
  return false;
};

/** 🕵️ Which React build, which way of serving and which wasm modules this page really loaded; the run stops on the wrong build or on a change during the run. */
const identify = async (session: Session) => {
  const renderers = await session.page.evaluate(() => (globalThis as any).__targets.renderers);
  const developmentModules: string[] = [];
  for (const [url, body] of session.loaded) if (body && /\b(react|react-dom|react-dom-client|react-jsx-runtime|react-jsx-dev-runtime|scheduler)\.development\.js/u.test(await body)) developmentModules.push(new URL(url).pathname.split("/").pop()!);
  const seen: ReactSeen = { renderers, developmentModules: developmentModules.sort() };
  const build = reactBuild(seen);
  if (build !== options.build) throw new Error(`REFUSED: asked for React ${options.build}, this page runs React ${build} (renderers ${JSON.stringify(renderers)}, development modules ${developmentModules.join(", ") || "none"})`);
  const served = [...session.loaded.keys()].some((url) => /\/@vite\/|\/\.vite|\/deps\/|\.tsx?(\?|$)/u.test(url)) ? "Vite module server, not a finished bundle" : "no Vite module server seen";
  const components: Component[] = [];
  for (const url of [...session.loaded.keys()].filter((found) => WASM.test(found)).sort()) {
    const response = await session.page.context().request.get(url);
    if (!response.ok()) throw new Error(`the component module ${new URL(url).pathname} cannot be read back: ${response.status()}`);
    const bytes: Buffer = url.includes(".gz.bin") ? gunzipSync(await response.body()) : await response.body();
    components.push({ path: decodeURIComponent(new URL(url).pathname), bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"), debugInfo: debugInfo(bytes) });
  }
  if (!components.length) throw new Error("REFUSED: no wasm module was seen loading, the measured component cannot be named");
  const identity = JSON.stringify([build, renderers[0]?.version, components.map((row) => row.sha256)]);
  if (measured.components) {
    if (identity !== JSON.stringify([measured.react!.build, measured.react!.renderers[0]?.version, measured.components.map((row) => row.sha256)])) throw new Error("REFUSED: React or the component changed during the run");
    return;
  }
  Object.assign(measured, { react: { ...seen, build }, served, components });
  measured.browser = session.page.context().browser()?.version();
  measured.renderer = await session.page.evaluate(() => { const gl = document.createElement("canvas").getContext("webgl2"); const info = gl?.getExtension("WEBGL_debug_renderer_info"); return gl && info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : "unknown"; });
  console.log(`MEASURING React ${renderers[0].version} ${build.toUpperCase()} build; ${served}; browser ${measured.browser}; GL ${measured.renderer}`);
  for (const row of components) console.log(`COMPONENT ${row.path} ${row.bytes} bytes sha256 ${row.sha256}${row.debugInfo ? " (carries debug sections)" : ""}`);
  console.log(`DOCUMENT ${(await session.page.locator("[data-semio-document-name]").first().textContent({ timeout: 1000 }).catch(() => null)) ?? "name not shown"}`);
  console.log(`COMPONENT declared by the caller: ${options.component || "nothing"}; optimisation level and debug assertions cannot be read from the module`);
};

type Opening = { paintedMs: number | null; readyMs: number | null; resultMs: number | null; usableMs: number | null; completeMs: number | null; result: string };
const open = async (session: Session, waitMs: number): Promise<Opening> => {
  await session.page.goto(`${options.url}/?example=house`, { waitUntil: "domcontentloaded", timeout: waitMs });
  await session.page.waitForFunction(() => (globalThis as any).__targets?.opening.completeMs != null, null, { timeout: waitMs, polling: 250 }).catch((error: Error) => { if (cancelled) throw error; });
  return session.page.evaluate(() => ({ ...(globalThis as any).__targets.opening }));
};

const opens = async () => {
  const prime = await start();
  console.log("priming the server with one load that is not counted");
  await open(prime, options.openTimeout);
  await identify(prime);
  await prime.browser.close();
  for (let index = 0, good = 0; index < options.repeats * 2 && good < options.repeats && !cancelled; index += 1) {
    const session = await start();
    let whole = true;
    for (const temperature of ["cold", "warm"] as const) {
      const before = load();
      const found = await open(session, options.openTimeout);
      const after = load();
      await identify(session);
      measured.documentName = await session.page.locator("[data-semio-document-name]").first().textContent({ timeout: 1000 }).catch(() => undefined);
      for (const stage of ["usable", "complete"] as const) {
        const ms = found[`${stage}Ms`];
        const valid = ms !== null && !session.errors.length;
        whole &&= valid;
        await keep({ name: `open.${temperature}.${stage}`, index, ms, valid, detail: { ...found, pageErrors: [...session.errors] }, before, after });
      }
      session.errors.length = 0;
    }
    if (whole) good += 1;
    await session.browser.close();
  }
};

const checked = (page: Page) => page.waitForFunction(() => (globalThis as any).__targets.checked() !== "", null, { timeout: options.openTimeout, polling: 100 });
const plan = async (page: Page) => {
  const box = await page.locator(`[data-surface-id^="window:"][data-surface-id$='"${PLAN}"]']`).first().boundingBox();
  if (!box) throw new Error("the plan has no visible surface");
  return (x: number, y: number): [number, number] => [box.x + box.width * x, box.y + box.height * y];
};
const escape = async (page: Page) => { await page.keyboard.press("Escape"); await page.keyboard.press("Escape"); };
const pending = <T>(page: Page) => page.evaluate(() => (globalThis as any).__targets.state.pending) as Promise<T>;
type Reacted = { ms: number | null; domMs?: number; before: unknown; after: unknown; source?: string };

/** 🔁️ Repeats one input until `repeats` samples are valid, at most twice as often. */
const repeat = async (name: Name, one: (index: number) => Promise<{ ms: number | null; valid: boolean; detail: Record<string, unknown>; before: Load; after: Load }>) => {
  let good = 0;
  for (let index = 0; index < options.repeats * 2 && good < options.repeats && !cancelled; index += 1) {
    const got = await one(index);
    if (got.valid) good += 1;
    await keep({ name, index, ...got });
  }
};

const toolKeys = async (session: Session) => {
  const { page } = session;
  const at = await plan(page);
  await page.mouse.click(...at(0.05, 0.75));
  await escape(page);
  await page.keyboard.press("m");
  await page.waitForTimeout(1000);
  await repeat("tool.key", async (index) => {
    const key = ["c", "w", "s", "d"][index % 4]!;
    await checked(page);
    await page.evaluate(() => (globalThis as any).__targets.arm("tool", "keydown", 5000));
    const before = load();
    await page.keyboard.press(key);
    const got = await pending<Reacted>(page);
    const after = load();
    await page.waitForTimeout(500);
    return { ms: got.ms, valid: got.ms !== null, detail: { key, ...got }, before, after };
  });
  await escape(page);
};

/** 🧱️ One wall drawn into the free strip above the house, picked and deleted again, so the model is the same before every sample. */
const walls = async (session: Session) => {
  const { page } = session;
  type Film = { before: number; changes: { ms: number; hash: number }[]; readMs: number };
  const film = (event: "keydown" | "pointerdown", goal: number | null) => page.evaluate(([type, wanted]) => (globalThis as any).__targets.film(type, wanted, 8000), [event, goal] as const);
  const picture = () => page.evaluate(() => (globalThis as any).__targets.picture()) as Promise<number>;
  for (let index = 0, good = 0; index < (options.walls ?? options.repeats * 2) && (options.walls !== null || good < options.repeats) && !cancelled; index += 1) {
    const at = await plan(page);
    await page.mouse.click(...at(0.05, 0.75));
    await escape(page);
    await checked(page);
    await page.mouse.move(...at(0.98, 0.98));
    await page.waitForTimeout(1200);
    const empty = await picture();
    await page.keyboard.press("w");
    await page.mouse.click(...at(0.2, 0.08));
    await page.mouse.move(...at(0.5, 0.08));
    await page.waitForTimeout(800);
    await film("pointerdown", null);
    const heard = trace.length;
    const drawBefore = load();
    await page.mouse.click(...at(0.5, 0.08));
    const drawn = await pending<Film>(page);
    const drawAfter = load();
    const committed = drawn.changes.at(-1)?.hash;
    const drawMs = drawn.changes.find((change) => change.hash === committed)?.ms ?? null;
    const kept = (await picture()) === committed;
    if (options.diagnostics) {
      await checked(page);
      await page.waitForTimeout(3000);
    }
    const lines = trace.slice(heard);
    await escape(page);
    await checked(page);
    await page.mouse.click(...at(0.35, 0.08));
    await page.mouse.move(...at(0.98, 0.98));
    await page.waitForTimeout(1200);
    const selected = await picture();
    await film("keydown", empty);
    const before = load();
    await page.keyboard.press("Delete");
    const deleted = await pending<Film>(page);
    const after = load();
    await checked(page);
    await page.waitForTimeout(1200);
    const restored = (await picture()) === empty;
    const deleteMs = deleted.changes.find((change) => change.hash === empty)?.ms ?? null;
    const valid = deleteMs !== null && restored && selected !== empty;
    if (valid) good += 1;
    await keep({ name: "wall.draw", index, ms: drawMs, valid: valid && kept && drawMs !== null && committed !== empty, detail: { ...drawn, kept, drawn: kept && drawMs !== null && committed !== empty, trace: lines, firstChangeMs: drawn.changes[0]?.ms ?? null }, before: drawBefore, after: drawAfter });
    await keep({ name: "wall.delete", index, ms: deleteMs, valid, detail: { ...deleted, firstChangeMs: deleted.changes[0]?.ms ?? null, restored, wallWasShown: selected !== empty }, before, after });
  }
};

const addMaterials = async (session: Session) => {
  const { page } = session;
  const button = () => page.getByText("Add Material", { exact: true }).first();
  const shown = () => button().isVisible().catch(() => false);
  for (const id of ["framework.panel.catalogue", "bim.panel.library"]) if (!(await shown())) { await page.locator(`[id="${id}"]`).first().click(); await page.waitForTimeout(900); }
  await button().waitFor({ state: "visible", timeout: 10000 });
  const newest = () => page.evaluate(() => (globalThis as any).__targets.materials()) as Promise<number>;
  await repeat("material.add", async () => {
    await checked(page);
    await page.waitForTimeout(500);
    const highest = await newest();
    await page.evaluate(() => (globalThis as any).__targets.arm("material", "pointerdown", 5000));
    const before = load();
    await button().click();
    const got = await pending<Reacted>(page);
    const after = load();
    await checked(page);
    await page.mouse.click(...(await plan(page))(0.05, 0.05));
    await page.keyboard.press("ControlOrMeta+z");
    await page.waitForTimeout(1500);
    const undone = (await newest()) <= highest;
    if (!undone) notes.push("an added material was not undone; later samples run on a longer list");
    return { ms: got.ms, valid: got.ms !== null, detail: { ...got, undone }, before, after };
  });
};

let failed = false;
try {
  if (options.only.has("open")) await opens();
  if ([...options.only].some((part) => part !== "open") && !cancelled) {
    const session = await start();
    const first = await open(session, options.openTimeout);
    if (first.completeMs === null) throw new Error(`Family House did not finish opening: ${JSON.stringify(first)}`);
    await identify(session);
    for (const [part, run] of [["tool", toolKeys], ["wall", walls], ["material", addMaterials]] as const) if (options.only.has(part) && !cancelled) await run(session);
    if (session.errors.length) notes.push(...session.errors.map((error) => `page error during the edits: ${error.slice(0, 300)}`));
    await session.browser.close();
  }
} catch (error) {
  failed = true;
  notes.push(cancelled ? "cancelled" : error instanceof Error ? error.message.slice(0, 1000) : String(error));
  await current?.close().catch(() => undefined);
}
await save();
const report = summaries();
console.log(`\nReact ${measured.react?.renderers[0]?.version ?? "?"} ${measured.react?.build ?? "not identified"}; component ${measured.components?.map((row) => `${row.path.split("/").pop()} ${row.sha256.slice(0, 12)}`).join(", ") ?? "not identified"}${cancelled ? "; CANCELLED, partial" : ""}`);
const rounded = (value: number | null) => (value === null ? "n/a" : Math.round(value));
for (const [name, row] of Object.entries(report)) console.log(`${name.padEnd(20)} n=${row.n} median=${rounded(row.median)} ms quartiles=${rounded(row.q1)}..${rounded(row.q3)} invalid=${row.invalid} unanswered=${row.unanswered} target=${row.targetMs ?? "none"} within=${row.medianWithinTarget ?? "n/a"} load1=${row.loadAverage1.min?.toFixed(1) ?? "n/a"}..${row.loadAverage1.max?.toFixed(1) ?? "n/a"} (median ${row.loadAverage1.median?.toFixed(1) ?? "n/a"}) cpu=${row.cpuBusy.median === null ? "n/a" : `${Math.round(row.cpuBusy.median * 100)}%`}`);
for (const note of notes) console.log(`note: ${note}`);
console.log(`raw samples: ${options.out}`);
const short = Object.entries(report).filter(([, row]) => row.n < options.repeats).map(([name]) => name);
if (short.length) console.log(`fewer than ${options.repeats} valid samples: ${short.join(", ")}`);
process.exit(failed || cancelled || short.length || !Object.keys(report).length ? 1 : 0);
