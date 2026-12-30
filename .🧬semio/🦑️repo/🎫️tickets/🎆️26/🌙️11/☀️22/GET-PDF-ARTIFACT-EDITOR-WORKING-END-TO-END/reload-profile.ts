import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { fixtures, out, rawStorage, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 🔬️ Where a reload of one kept PDF goes after 20, 70 and 140 equal edits (one square moved by the arrow keys), reloading the same document in one session: per phase its time, guest receipts and host turns, with the stored bytes and history records.
 * The message tap and the phase split follow `reload-profile.mjs` of ticket NOTE-INFINITE-CANVAS-PRODUCTION-READY (26/12/23): `boot` until the first 4 KiB command page leaves, `ingress` until the last one, `admission` until the load shows progress, `decode` while its completed count equals its total, `replay` from the first time it falls behind until the progress goes away, `scene` until the square is painted. The decode and replay border is read from the progress numbers, an inference about the guest.
 * Usage: `PDF_PANE_URL=<static site> PDF_JOURNEY_OUT=<name> repo <this file>` from the repo root.
 * @see ./history-records.py */
type Pane = Awaited<ReturnType<typeof session>>;
const path = join(fixtures, "many-edits", "square.pdf");
const TAP = () => {
  const tap: [number, "in" | "out", string, number, string][] = [];
  const size = (value: unknown, depth = 0): number => value instanceof ArrayBuffer ? value.byteLength : ArrayBuffer.isView(value) ? value.byteLength : typeof value === "string" ? value.length : value && typeof value === "object" && depth < 4 ? Object.values(value).reduce<number>((sum, entry) => sum + size(entry, depth + 1), 0) : 0;
  const kind = (value: unknown) => { const data = value as { kind?: unknown; type?: unknown } | null; return String(data?.kind ?? data?.type ?? ""); };
  Object.defineProperty(window, "__tap", { value: tap });
  const Native = Worker;
  window.Worker = class extends Native {
    short: string;
    constructor(url: string | URL, options?: WorkerOptions) {
      super(url, options);
      this.short = decodeURIComponent(String(url)).split("/").pop()!.slice(0, 40);
      this.addEventListener("message", event => tap.push([Math.round(performance.now()), "in", this.short, size(event.data), kind(event.data)]));
    }
    override postMessage(data: unknown, transfer?: unknown) {
      tap.push([Math.round(performance.now()), "out", this.short, size(data), kind(data)]);
      super.postMessage(data, transfer as Transferable[]);
    }
  } as typeof Worker;
};

const square = (pane: Pane) => pane.page.evaluate(() => {
  const canvas = document.querySelector<HTMLCanvasElement>(".semio-canvas-2d-host canvas");
  if (!canvas || canvas.width < 200) return null;
  const rect = canvas.getBoundingClientRect(), { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
  let x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1;
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const i = (y * canvas.width + x) * 4;
    if (data[i]! < 20 && data[i + 1]! < 20 && data[i + 2]! > 240) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
  }
  const scale = rect.width / canvas.width;
  return x1 < 0 ? null : { at: `${x0},${y0}`, centre: { x: rect.left + (x0 + x1) / 2 * scale, y: rect.top + (y0 + y1) / 2 * scale } };
}).catch(() => null);

const state = (pane: Pane) => pane.page.evaluate(() => ({ now: Math.round(performance.now()), ready: Boolean(document.querySelector("[data-semio-os-ready]")), bars: [...document.querySelectorAll('[role="progressbar"], progress')].map(node => [node.getAttribute("aria-label") ?? "", node.getAttribute("aria-valuenow") ?? node.getAttribute("value"), node.getAttribute("aria-valuemax") ?? node.getAttribute("max"), node.getAttribute("aria-valuetext") ?? node.textContent ?? ""] as const) })).catch(() => null);

async function reloadPhases(pane: Pane) {
  await pane.page.reload({ waitUntil: "domcontentloaded" });
  const started = Date.now(), samples: NonNullable<Awaited<ReturnType<typeof state>>>[] = [];
  let shown: number | undefined, ready: number | undefined;
  while (shown === undefined && Date.now() - started < 240_000) {
    const now = await state(pane);
    if (now) {
      samples.push(now);
      if (now.ready) ready ??= now.now;
      if (await square(pane)) shown = (await state(pane))?.now ?? now.now;
    }
    await pane.page.waitForTimeout(100);
  }
  const tap = await pane.page.evaluate(() => (window as unknown as { __tap: [number, "in" | "out", string, number, string][] }).__tap);
  const sent = tap.filter(([, way, name, bytes]) => way === "out" && name.includes("shard") && bytes >= 4096).map(([at]) => at);
  const loading = samples.filter(sample => sample.bars.some(([name]) => /document load|dokument/iu.test(name)));
  const behind = loading.find(sample => sample.bars.some(([, value, maximum, text]) => {
    const counted = /(\d[\d.,]*)\s*(?:\/|of|von)\s*(\d[\d.,]*)/u.exec(text);
    const [done, total] = value !== null && maximum !== null ? [Number(value), Number(maximum)] : counted === null ? [0, 0] : [Number(counted[1]!.replace(/\D/g, "")), Number(counted[2]!.replace(/\D/g, ""))];
    return total! > 0 && done! < total!;
  }));
  const borders = ([["boot", 0], ["ingress", sent[0]], ["admission", sent.at(-1)], ["decode", loading[0]?.now], ["replay", behind?.now], ["scene", loading.at(-1)?.now]] as [string, number | undefined][]).flatMap(([phase, from]) => from === undefined ? [] : [[phase, from] as const]);
  const phases = borders.map(([phase, from], index) => {
    const to = borders[index + 1]?.[1] ?? shown ?? tap.at(-1)![0];
    const within = tap.filter(([at]) => at >= from && at < to);
    return { phase, ms: to - from, receipts: within.filter(row => row[4] === "original-turn-receipt").length, hostTurns: within.filter(row => row[1] === "out" && row[4] === "turn").length };
  });
  return { shownMs: shown ?? null, readyMs: ready ?? null, progressSamples: loading.length, sentPages: sent.length, phases };
}

async function stored(pane: Pane, label: string) {
  const dump = join(out, `stored-${label}.json`);
  await Bun.write(dump, JSON.stringify(await rawStorage(pane.page)));
  const done = Bun.spawnSync([...python, join(import.meta.dir, "history-records.py"), dump]);
  const rows = Object.values(JSON.parse(done.stdout.toString() || "{}") as Record<string, { archiveBytes: number; historyBytes: number; records: number }>).sort((a, b) => b.records - a.records);
  return rows[0] ? { bytes: rows[0].archiveBytes, historyBytes: rows[0].historyBytes, records: rows[0].records } : null;
}

async function profile(browser: Browser) {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  await context.addInitScript(TAP);
  const pane = await session(browser, "en-US", "reload-profile", undefined, { context });
  const results: Record<string, unknown>[] = [];
  let done = 0, turn = 0;
  try {
    const opened = await pane.open(path);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(4000);
    for (const target of [0, 20, 70, 140]) {
      await (await uiControl(pane.page, "pdf-view-fit-page")).click();
      await pane.page.waitForTimeout(3000);
      let found = await square(pane);
      if (!found) throw new Error("the square is not painted before editing");
      await pane.page.mouse.click(found.centre.x, found.centre.y);
      await pane.page.waitForTimeout(3000);
      for (; done < target; done++) {
        const before = (await square(pane))?.at;
        await pane.page.keyboard.press(["Shift+ArrowRight", "Shift+ArrowDown", "Shift+ArrowLeft", "Shift+ArrowUp"][Math.floor(turn++ / 5) % 4]!);
        for (const deadline = Date.now() + 20_000; (await square(pane))?.at === before;) { if (Date.now() > deadline) throw new Error(`edit ${done + 1} was not painted`); await pane.page.waitForTimeout(20); }
      }
      await pane.page.waitForTimeout(25_000);
      const record = await stored(pane, String(target));
      const measured = await reloadPhases(pane);
      results.push({ edits: target, ...record, ...measured });
      console.log(`TIMING profile ${JSON.stringify(results.at(-1))}`);
      if (measured.shownMs === null) break;
      await pane.page.waitForTimeout(8000);
    }
  } catch (error) {
    results.push({ error: String(error).slice(0, 300) });
    console.log(`TIMING profile ${JSON.stringify(results.at(-1))}`);
  } finally {
    verdicts.push({ step: "reload of one document after 0, 20, 70 and 140 edits, split into phases", pass: results.length === 4 && results.every(row => row.shownMs !== null && !row.error), evidence: { results } });
    await context.close();
  }
}

await runSteps(["profile"], { profile });
