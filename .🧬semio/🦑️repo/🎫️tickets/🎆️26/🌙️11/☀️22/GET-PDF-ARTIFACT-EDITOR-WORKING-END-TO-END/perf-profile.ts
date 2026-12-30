import { join } from "node:path";
import type { Browser } from "playwright";
import { clickUncovered, fixtures, out, runSteps, session } from "./journey-kit.ts";

/** 🔬️ A CPU and timer trace of every renderer thread (window, guest shard workers, store worker) over boot, open, page turn, zoom, edit and save of the small PDF, with the message traffic the window sees and the memory of the renderer processes.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file>` from the repo root; then `python3 perf-read.py 🗑️generated/<name>`.
 * @see ./sweep-timings.ts */
const small = join(fixtures, "timing", "small.pdf");
const mod = process.platform === "darwin" ? "Meta" : "Control";
const categories = ["-*", "devtools.timeline", "disabled-by-default-devtools.timeline", "disabled-by-default-v8.cpu_profiler", "v8.execute", "toplevel", "blink.user_timing", "__metadata"];

async function measure(browser: Browser) {
  const marks: Record<string, number> = {};
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  await context.addInitScript(() => {
    const traffic = { sent: 0, sentBytes: 0, received: 0, receivedBytes: 0, byKind: {} as Record<string, number> };
    Object.defineProperty(window, "__traffic", { value: traffic });
    const size = (value: unknown, depth = 0): number => value instanceof ArrayBuffer ? value.byteLength : ArrayBuffer.isView(value) ? value.byteLength : typeof value === "string" ? value.length : value && typeof value === "object" && depth < 4 ? Object.values(value).reduce<number>((sum, item) => sum + size(item, depth + 1), 0) : 8;
    const kind = (value: unknown) => { const data = value as { kind?: unknown; type?: unknown } | null; return String(data?.kind ?? data?.type ?? typeof value); };
    const note = (way: "sent" | "received", value: unknown) => { traffic[way]++; traffic[`${way}Bytes`] += size(value); const name = `${way}:${kind(value)}`; traffic.byKind[name] = (traffic.byKind[name] ?? 0) + 1; };
    const Native = Worker;
    window.Worker = class extends Native {
      constructor(url: string | URL, options?: WorkerOptions) { super(url, options); this.addEventListener("message", event => note("received", event.data)); }
      override postMessage(message: unknown, transfer?: unknown) { note("sent", message); super.postMessage(message, transfer as Transferable[]); }
    } as typeof Worker;
    const post = MessagePort.prototype.postMessage;
    MessagePort.prototype.postMessage = function (this: MessagePort, message: unknown, transfer?: unknown) { note("sent", message); (post as (this: MessagePort, ...args: unknown[]) => void).call(this, message, transfer); } as typeof MessagePort.prototype.postMessage;
  });
  const system = await browser.newBrowserCDPSession();
  const memory = async () => {
    const { processInfo } = await system.send("SystemInfo.getProcessInfo") as { processInfo: { type: string; id: number; cpuTime: number }[] };
    let kilobytes = 0;
    for (const { id, type } of processInfo) if (type === "renderer") kilobytes += Number(Bun.spawnSync(["ps", "-o", "rss=", "-p", String(id)]).stdout.toString().trim()) || 0;
    return Math.round(kilobytes / 1024);
  };
  const evidence: Record<string, unknown> = {};
  await browser.startTracing(undefined, { categories, path: join(out, "trace.json") });
  let pane: Awaited<ReturnType<typeof session>> | undefined;
  try {
    let started = performance.now();
    const boot = started;
    pane = await session(browser, "en-US", "perf", undefined, { context });
    const page = pane.page;
    const stamp = (name: string) => page.evaluate(label => console.timeStamp(label), name);
    const traffic = () => page.evaluate(() => JSON.parse(JSON.stringify((window as unknown as { __traffic: unknown }).__traffic)) as Record<string, unknown>);
    marks.boot = performance.now() - boot;
    evidence.bootMb = await memory();
    evidence.bootTraffic = await traffic();
    const phase = async (name: string, act: () => Promise<unknown>) => {
      await page.waitForTimeout(1500);
      const before = await traffic();
      await stamp(`begin:${name}`);
      started = performance.now();
      await act();
      marks[name] = performance.now() - started;
      await stamp(`end:${name}`);
      const after = await traffic();
      const kinds = Object.fromEntries(Object.entries(after.byKind as Record<string, number>).map(([key, value]) => [key, value - ((before.byKind as Record<string, number>)[key] ?? 0)]).filter(([, value]) => value));
      evidence[`${name}Traffic`] = { sent: (after.sent as number) - (before.sent as number), sentBytes: (after.sentBytes as number) - (before.sentBytes as number), received: (after.received as number) - (before.received as number), receivedBytes: (after.receivedBytes as number) - (before.receivedBytes as number), kinds };
    };
    const painted = async (hash: string) => { for (const deadline = Date.now() + 90_000; Date.now() < deadline; await page.waitForTimeout(16)) if (JSON.stringify(await pane!.canvasHash()) !== hash) return; };
    const change = async (name: string, act: () => Promise<unknown>) => { await page.waitForTimeout(1500); const hash = JSON.stringify(await pane!.canvasHash()); await phase(name, async () => { await act(); await painted(hash); }); };
    await change("open", () => pane!.open(small, 300_000));
    await page.waitForTimeout(4000);
    evidence.openedMb = await memory();
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await change("pageTurn", () => page.keyboard.press("PageDown"));
    await change("pageTurnAgain", () => page.keyboard.press("PageDown"));
    await change("zoom", () => page.keyboard.press(`${mod}+=`));
    await pane.press("insert-text");
    if (await page.locator('[id$="action.insertText.arg.page.input"], [id^="command."][id$=".insert-text.arg.page"]').count() === 0) await pane.press("insert-text");
    for (const [key, entry] of Object.entries({ page: "1", x: "200", y: "700", text: "TIMED EDIT", height: "36" })) await (await pane.field("insert-text", key)).fill(entry);
    await change("edit", () => pane!.submit("insert-text"));
    await page.waitForTimeout(3000);
    const row = '[id^="command."][id$=".saveArtifactFile"]:not([id^="command.category."])';
    const tabs = '[id^="command.category."]:not([id$=".form"]):not([id$=".list"])';
    if (await page.locator(row).count() === 0) {
      if (await page.locator(tabs).count() === 0) await clickUncovered(page, '[id="framework.category.command"]');
      await page.waitForTimeout(500);
      for (const id of await page.locator(tabs).evaluateAll(nodes => nodes.map(node => node.id))) {
        if (await page.locator(row).count() > 0) break;
        await page.locator(`[id="${id}"]`).click();
        await page.waitForTimeout(300);
      }
    }
    await phase("save", async () => {
      const at = performance.now();
      const [download] = await Promise.all([page.waitForEvent("download", { timeout: 300_000 }), page.locator(row).first().click()]);
      evidence.saveDownloadEventMs = Math.round(performance.now() - at);
      await download.saveAs(join(out, "saved.pdf"));
      evidence.saveFileWrittenMs = Math.round(performance.now() - at);
      evidence.measures = await page.evaluate(() => performance.getEntriesByType("measure").filter(entry => entry.name.startsWith("semio.")).map(entry => ({ name: entry.name, at: Math.round(entry.startTime), ms: Math.round(entry.duration), detail: (entry as PerformanceMeasure).detail })));
    });
  } finally {
    await browser.stopTracing();
    evidence.marksMs = Object.fromEntries(Object.entries(marks).map(([key, value]) => [key, Math.round(value)]));
    await Bun.write(join(out, "perf.json"), JSON.stringify(evidence, null, 1));
    console.log(`PERF ${JSON.stringify(evidence.marksMs)} ${JSON.stringify({ bootMb: evidence.bootMb, openedMb: evidence.openedMb, saveDownloadEventMs: evidence.saveDownloadEventMs, saveFileWrittenMs: evidence.saveFileWrittenMs })}`);
    await context.close();
  }
}

await runSteps(["perf"], { perf: measure });
