/** 🔬️ Where opening a workbook spends its time: a CPU trace of every thread from the choice of the file to the drawn grid (top functions by self time per
 * thread), the messages between page and worker with their sizes, the marks of the console and of the written files, and the guest's memory after opening
 * and after saving. Usage: `bun probe-profile.ts rows` (10 columns). */
import { mkdirSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const rows = Number(process.argv[2]);
const out = join(import.meta.dir, `../🗑️generated/pane/probe-profile-${rows * 10}`);
mkdirSync(out, { recursive: true });

/** 📨️ Logs every worker message with its time and how many bytes and plain numbers it carries. */
function count(): void {
  const log: { at: number; way: string; kind: string; bytes: number; numbers: number }[] = [];
  (window as unknown as { __messages: typeof log }).__messages = log;
  const size = (value: unknown, seen: { bytes: number; numbers: number }, depth: number): void => {
    if (value instanceof ArrayBuffer) seen.bytes += value.byteLength;
    else if (ArrayBuffer.isView(value)) seen.bytes += value.byteLength;
    else if (Array.isArray(value)) {
      if (value.length > 0 && typeof value[0] === "number") seen.numbers += value.length;
      else if (depth < 6) for (const item of value) size(item, seen, depth + 1);
    } else if (typeof value === "string") seen.bytes += value.length;
    else if (typeof value === "object" && value !== null && depth < 6) for (const item of Object.values(value)) size(item, seen, depth + 1);
  };
  const note = (way: string, data: unknown) => {
    const seen = { bytes: 0, numbers: 0 };
    size(data, seen, 0);
    const held = data as { kind?: unknown; type?: unknown } | null;
    log.push({ at: performance.now(), way, kind: String(held?.kind ?? held?.type ?? (held && typeof held === "object" ? Object.keys(held)[0] : typeof held)), ...seen });
  };
  const Native = window.Worker;
  window.Worker = class extends Native {
    constructor(url: string | URL, options?: WorkerOptions) {
      super(url, options);
      this.addEventListener("message", (event) => note("from", event.data));
    }
    postMessage(...args: unknown[]): void {
      note("to", args[0]);
      (Native.prototype.postMessage as (...values: unknown[]) => void).apply(this, args);
    }
  } as typeof Worker;
}

type Trace = { traceEvents: { name: string; ph: string; pid: number; tid: number; id?: string; ts: number; args?: { name?: string; data?: { cpuProfile?: { nodes?: { id: number; callFrame: { functionName: string; url?: string; lineNumber?: number } }[]; samples?: number[] }; timeDeltas?: number[] } } }[] };

/** 🧮️ Self time per function and thread from the sampled profiles of a trace. */
function selfTimes(trace: Trace) {
  const threads = new Map<string, string>();
  for (const event of trace.traceEvents) if (event.name === "thread_name") threads.set(`${event.pid}:${event.tid}`, event.args?.name ?? "");
  const profiles = new Map<string, { thread: string; nodes: Map<number, string>; self: Map<string, number> }>();
  for (const event of trace.traceEvents) {
    if (event.name === "Profile") profiles.set(`${event.pid}:${event.id}`, { thread: threads.get(`${event.pid}:${event.tid}`) ?? `${event.pid}:${event.tid}`, nodes: new Map(), self: new Map() });
    if (event.name !== "ProfileChunk") continue;
    const profile = profiles.get(`${event.pid}:${event.id}`);
    if (!profile) continue;
    for (const node of event.args?.data?.cpuProfile?.nodes ?? []) profile.nodes.set(node.id, `${node.callFrame.functionName || "(anonymous)"} ${(node.callFrame.url ?? "").split("/").at(-1)?.slice(0, 60) ?? ""}:${node.callFrame.lineNumber ?? ""}`);
    const deltas = event.args?.data?.timeDeltas ?? [];
    (event.args?.data?.cpuProfile?.samples ?? []).forEach((sample, index) => {
      const name = profile.nodes.get(sample) ?? "?";
      profile.self.set(name, (profile.self.get(name) ?? 0) + (deltas[index] ?? 0) / 1000);
    });
  }
  return [...profiles.values()].map((profile) => {
    const busy = [...profile.self].filter(([name]) => !/^\((idle|program|root)\)/u.test(name)).sort((a, b) => b[1] - a[1]);
    return { thread: profile.thread, busyMs: Math.round(busy.reduce((sum, [, ms]) => sum + ms, 0)), top: busy.slice(0, 10).map(([name, ms]) => `${Math.round(ms)} ms ${name}`) };
  }).filter((profile) => profile.busyMs > 50).sort((a, b) => b.busyMs - a.busyMs);
}

const data = join(import.meta.dir, "../🗑️generated/d");
await inBrowser(async (j) => {
  const marks: string[] = [];
  let chosen = 0;
  j.page.on("console", (message) => { const text = message.text(); if (chosen && /guest linear memory|allocation|document|archive|load-workbook|read-back|\[TRACE\] typed/u.test(text) && !text.startsWith("[stallprobe]") && marks.length < 60) marks.push(`${Math.round(performance.now() - chosen)} ms ${text.slice(0, 200)}`); });
  await j.page.route(/semio_hub_stdio_office_xlsx_prototype_component\.js/u, async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, body: (await response.text()).replace("memory0 = exports1.memory;", "memory0 = exports1.memory; globalThis.__guestMemory = memory0;") });
  });
  await j.page.addInitScript(count);
  await j.s.boot();
  const memory = async (label: string) => {
    for (const worker of j.page.workers()) {
      const held = await worker.evaluate(() => (globalThis as unknown as { __guestMemory?: WebAssembly.Memory }).__guestMemory?.buffer.byteLength ?? null).catch(() => null);
      if (held !== null) console.log(`[probe] guest memory ${label}: ${Math.round(held / 1_048_576)} MiB`);
    }
  };
  const bytes = workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
  await j.s.browser.startTracing(j.page, { categories: ["-*", "toplevel", "blink.user_timing", "disabled-by-default-v8.cpu_profiler"] });
  const wall = Date.now();
  const from = await j.page.evaluate(() => performance.now());
  chosen = performance.now();
  const opened = await j.s.openViaPicker(bytes, "Profile.xlsx", 1, editorId);
  marks.push(`${Math.round(performance.now() - opened.chosenAt)} ms open answered`);
  await j.grid("Data").waitFor({ timeout: 240_000 });
  console.log(`[probe] ${rows * 10} cells: chosen to grid ${Math.round(performance.now() - opened.chosenAt)} ms (file ${bytes.length} bytes)`);
  const to = await j.page.evaluate(() => performance.now());
  const trace = JSON.parse((await j.s.browser.stopTracing()).toString()) as Trace;
  for (const profile of selfTimes(trace)) console.log(`[probe] thread ${profile.thread}: busy ${profile.busyMs} ms\n  ${profile.top.join("\n  ")}`);
  const messages = await j.page.evaluate(([a, b]) => (window as unknown as { __messages: { at: number; way: string; kind: string; bytes: number; numbers: number }[] }).__messages.filter((entry) => entry.at >= a! && entry.at <= b!), [from, to] as const);
  const big = messages.filter((entry) => entry.bytes + entry.numbers * 2 > 50_000);
  console.log(`[probe] messages ${messages.length}; large: ${JSON.stringify(big.map((entry) => `${Math.round(entry.at - from)} ms ${entry.way} ${entry.kind} bytes=${entry.bytes} numbers=${entry.numbers}`).slice(0, 30))}`);
  const gaps = messages.map((entry, index) => ({ gap: entry.at - (messages[index - 1]?.at ?? from), entry })).sort((a, b) => b.gap - a.gap).slice(0, 8);
  console.log(`[probe] longest silences: ${JSON.stringify(gaps.map(({ gap, entry }) => `${Math.round(gap)} ms until ${entry.way} ${entry.kind} at ${Math.round(entry.at - from)} ms`))}`);
  for (const name of readdirSync(data, { recursive: true, encoding: "utf8" })) {
    const held = statSync(join(data, name), { throwIfNoEntry: false });
    if (held?.isFile() && held.mtimeMs >= wall) marks.push(`${Math.round(held.mtimeMs - wall)} ms written ${name.slice(-40)} ${held.size} bytes`);
  }
  console.log(`[probe] marks: ${marks.sort((a, b) => Number.parseInt(a) - Number.parseInt(b)).join("\n  ")}`);
  await memory("after opening");
  await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, join(out, "saved.xlsx"), 90_000);
  await memory("after saving");
  writeFileSync(join(out, "trace.json"), JSON.stringify(trace));
})("en", `probe-profile-${rows * 10}`, out).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 400)}`));
