/** 🔬️ Opening a workbook as the page and its workers see it: every activation with its actor, module, component and asset sizes and the stack that asked for
 * it, the turns of request actors with their events, the guest memory before and after, and who calls `getBoundingClientRect` and `performance.measure`.
 * Usage: `bun probe-activate.ts rows [url]` (10 columns; 0 rows is an empty workbook). */
import { join } from "node:path";
import { editorId, inBrowser, target } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const rows = Number(process.argv[2]);
target.url = process.argv[3] ?? target.url;

function spy(): void {
  const native = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
    const data = args[0] as { kind?: string; actorId?: unknown; moduleUrl?: unknown; component?: unknown; assets?: readonly { name?: unknown; bytes?: ArrayBufferView | ArrayBuffer; byteLength?: number; data?: ArrayBufferView }[]; events?: readonly Record<string, unknown>[] } | undefined;
    if (data?.kind === "activate") {
      const assets = (data.assets ?? []).map((asset) => Array.isArray(asset) ? `${String(asset[0])}:${(asset[1] as ArrayBufferView)?.byteLength}` : `${String(asset.name)}:${asset.byteLength ?? asset.bytes?.byteLength}`);
      const core = (data as { coreModules?: unknown }).coreModules;
      console.log(`[probe] ${Math.round(performance.now())} activate actor=${String(data.actorId)} component=${String(data.component)} module=${String(data.moduleUrl).split("/").at(-1)} assets=[${assets.join(", ")}] coreModules=${Array.isArray(core) ? core.length : Object.keys((core ?? {}) as object).length} stack=${(Error.stackTraceLimit = 60, new Error().stack!).split("\n").slice(5, 30).map((line) => line.trim().replace(/http:\S*%F0%9F%A7%B0%EF%B8%8Fframework\//u, "").replace(/\?.*?:/u, ":")).join(" <- ")}`);
    }
    if (typeof data?.actorId === "string" && data.actorId.includes("#request")) {
      const events = (data.events ?? []).map((event) => `${String(event.kind)} ${String((event.request as { capability?: unknown } | undefined)?.capability ?? event.capability ?? "")} ${(event.payload as ArrayBufferView | undefined)?.byteLength ?? ((event.request as { payload?: ArrayBufferView } | undefined)?.payload?.byteLength ?? "")}`);
      console.log(`[probe] ${Math.round(performance.now())} to request actor kind=${data.kind} events=[${events.join("; ")}]`);
    }
    (native as (...values: unknown[]) => void).apply(this, args);
  };
}

await inBrowser(async (j) => {
  j.page.on("console", (message) => { const text = message.text(); if (text.startsWith("[probe]") || /guest linear memory|allocation of/u.test(text)) console.log(text.slice(0, 2400)); });
  await j.page.route(/semio_hub_stdio_office_xlsx_prototype_component\.js/u, async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, body: (await response.text()).replace("memory0 = exports1.memory;", "memory0 = exports1.memory; globalThis.__guestMemory = memory0;") });
  });
  await j.page.addInitScript(spy);
  await j.s.boot();
  const memory = async (label: string) => {
    const held: string[] = [];
    for (const worker of j.page.workers()) {
      const bytes = await worker.evaluate(() => (globalThis as unknown as { __guestMemory?: WebAssembly.Memory }).__guestMemory?.buffer.byteLength ?? null).catch(() => null);
      if (bytes !== null) held.push(`${(bytes / 1_048_576).toFixed(1)} MiB`);
    }
    console.log(`[probe] guest memory ${label}: ${held.join(", ") || "no guest yet"}`);
  };
  await memory("after boot, before opening");
  const bytes = workbook([{ name: "Data", cells: rows === 0 ? [] : rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
  const profiler = await j.page.context().newCDPSession(j.page);
  await profiler.send("Profiler.enable");
  await profiler.send("Profiler.start");
  const chosen = await j.page.evaluate(() => Math.round(performance.now()));
  console.log(`[probe] ${chosen} file chosen (${rows * 10} cells)`);
  const opened = await j.s.openViaPicker(bytes, "Open.xlsx", 1, editorId);
  await j.grid("Data").waitFor({ timeout: 200_000 });
  console.log(`[probe] grid after ${Math.round(performance.now() - opened.chosenAt)} ms`);
  await j.page.waitForTimeout(12_000);
  const { profile } = await profiler.send("Profiler.stop");
  const nodes = new Map(profile.nodes.map((node) => [node.id, node]));
  const parents = new Map<number, number>();
  for (const node of profile.nodes) for (const child of node.children ?? []) parents.set(child, node.id);
  const self = new Map<number, number>();
  (profile.samples ?? []).forEach((sample, index) => self.set(sample, (self.get(sample) ?? 0) + (profile.timeDeltas?.[index] ?? 0) / 1000));
  const where = (id: number | undefined) => {
    const frame = id === undefined ? undefined : nodes.get(id)?.callFrame;
    return frame ? `${frame.functionName || "(anonymous)"} ${decodeURIComponent(frame.url).split("/").slice(-4).join("/").split("?")[0]}:${frame.lineNumber + 1}` : "";
  };
  for (const name of ["getBoundingClientRect", "measure"]) {
    const callers = new Map<string, number>();
    let total = 0;
    for (const [id, ms] of self) {
      if (nodes.get(id)?.callFrame.functionName !== name) continue;
      total += ms;
      const chain = [parents.get(id), parents.get(parents.get(id) ?? -1)].map(where).join(" <- ");
      callers.set(chain, (callers.get(chain) ?? 0) + ms);
    }
    console.log(`[probe] ${name} self ${Math.round(total)} ms; callers: ${[...callers].sort((a, b) => b[1] - a[1]).slice(0, 5).map(([chain, ms]) => `${Math.round(ms)} ms ${chain}`).join(" | ")}`);
  }
  console.log(`[probe] jsxDEV in profile: ${profile.nodes.some((node) => node.callFrame.functionName === "exports.jsxDEV" || node.callFrame.url.includes("jsx-dev"))}`);
  await memory("12 s after the grid");
})("en", `probe-activate-${rows * 10}`, join(import.meta.dir, `../🗑️generated/pane/probe-activate-${rows * 10}`)).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));
