import type { Browser, CDPSession } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { fixtures, out, rawStorage, reload, rendererMb, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 🔂️ Several hundred edits of one small document: a blue square moved by the arrow keys, with undo and redo in between. Per 100 edits the history frames and size of the stored document and the time per edit; then a reload, the time until the document shows again, and whether every edit is there (on screen and in the saved file).
 * Steps name the undo pattern and the number of edits: `mixed-320` (undo and redo every 50 edits), `none-140` (no undo), `end-140` (one undo after the last edit). A document that a reload does not bring back is then opened from the recent list.
 * Before the reload an automatic check-in is brought about by 30 s of idle time.
 * Usage: `PDF_PANE_URL=<static site> PDF_JOURNEY_OUT=<name> repo <this file> [none-140 end-140 mixed-320]` from the repo root.
 * @see ./history-records.py */
type Pane = Awaited<ReturnType<typeof session>>;
const folder = join(fixtures, "many-edits"), path = join(folder, "square.pdf");
const run = (args: string[]) => { const done = Bun.spawnSync([...python, ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: done.exitCode === 0, output: done.stdout.toString().trim(), error: done.stderr.toString().slice(-500) }; };
if (!await Bun.file(path).exists()) {
  const built = run(["-c", "import sys,pathlib,pymupdf\nf=pathlib.Path(sys.argv[1]);f.parent.mkdir(parents=True,exist_ok=True)\nd=pymupdf.open();p=d.new_page(width=612,height=792)\np.draw_rect(pymupdf.Rect(200,300,260,360),color=None,fill=(0,0,1));p.insert_text((72,100),'Many edits',fontsize=24);d.save(str(f))", path]);
  if (!built.ok) throw new Error(built.error);
}
/** 📍️ Top left of the blue square in the file, in points from the page's top left. */
const inFile = (file: string) => run(["-c", "import sys,json,pymupdf\nr=[d['rect'] for d in pymupdf.open(sys.argv[1])[0].get_drawings() if d.get('fill')==(0.0,0.0,1.0)]\nprint(json.dumps([round(r[0].x0,2),round(r[0].y0,2)] if r else None))", file]);
const mod = process.platform === "darwin" ? "Meta" : "Control";

const square = (pane: Pane) => pane.page.evaluate(() => {
  const node = document.querySelector(".semio-canvas-2d-host canvas");
  if (!node) return null;
  const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
  const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
  let x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1;
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const i = (y * canvas.width + x) * 4;
    if (data[i]! < 20 && data[i + 1]! < 20 && data[i + 2]! > 240) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
  }
  const scale = rect.width / canvas.width;
  return x1 < 0 ? null : { at: `${x0},${y0}`, centre: { x: rect.left + (x0 + x1) / 2 * scale, y: rect.top + (y0 + y1) / 2 * scale } };
});

/** 🧮️ Processor use of the renderer processes (their workers included), in percent of one core. */
async function rendererCpu(cdp: CDPSession) {
  const { processInfo } = await cdp.send("SystemInfo.getProcessInfo");
  return processInfo.filter(info => info.type === "renderer").reduce((sum, { id }) => sum + (Number(Bun.spawnSync(["ps", "-o", "%cpu=", "-p", String(id)]).stdout.toString().trim()) || 0), 0);
}

/** 📡️ Records every message between the page and its workers: time, direction, worker script and a short shape (strings and keys; byte fields as their length and readable words). */
const TRAFFIC = () => {
  const log: [number, string, string, string][] = [];
  Object.assign(window, { __traffic: log });
  const describe = (value: unknown, depth = 0): string => {
    if (value === null || value === undefined) return String(value);
    if (value instanceof ArrayBuffer || ArrayBuffer.isView(value)) {
      const data = value instanceof ArrayBuffer ? new Uint8Array(value) : new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
      const words = String.fromCharCode(...data.subarray(0, 400)).match(/[A-Za-z][A-Za-z_.-]{3,}/g);
      return `bytes[${data.length}]${words ? `(${words.slice(0, 6).join(",")})` : ""}`;
    }
    if (typeof value !== "object") return String(value).slice(0, 80);
    if (depth > 3) return "…";
    return `{${Object.entries(value).slice(0, 10).map(([key, entry]) => `${key}:${describe(entry, depth + 1)}`).join(" ")}}`;
  };
  const Real = Worker;
  window.Worker = class extends Real {
    constructor(url: string | URL, options?: WorkerOptions) {
      super(url, options);
      const name = decodeURIComponent(String(url)).split("/").slice(-1)[0]!.slice(0, 40);
      this.addEventListener("message", event => { log.push([Date.now(), "in", name, describe(event.data).slice(0, 300)]); if (log.length > 4000) log.shift(); });
      const post = this.postMessage.bind(this);
      this.postMessage = ((message: unknown, transfer?: any) => { log.push([Date.now(), "out", name, describe(message).slice(0, 300)]); post(message, transfer); }) as never;
    }
  };
};

/** 🧵️ Samples every worker for four seconds: the share of samples that are not idle and the functions most often running. */
async function workerLoad(cdp: CDPSession) {
  const { targetInfos } = await cdp.send("Target.getTargets", { filter: [{}] } as never) as { targetInfos: { targetId: string; type: string; url: string }[] };
  const rows: Record<string, unknown>[] = [];
  for (const target of targetInfos.filter(info => info.type.includes("worker"))) {
    const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: target.targetId, flatten: false });
    let next = 0;
    const waiting = new Map<number, (value: any) => void>();
    const listen = (event: { sessionId: string; message: string }) => { if (event.sessionId === sessionId) { const reply = JSON.parse(event.message); waiting.get(reply.id)?.(reply.result ?? {}); } };
    cdp.on("Target.receivedMessageFromTarget", listen);
    const send = (method: string) => new Promise<any>(resolve => { const id = ++next, timer = setTimeout(() => resolve(null), 15_000); waiting.set(id, value => { clearTimeout(timer); resolve(value); }); void cdp.send("Target.sendMessageToTarget", { sessionId, message: JSON.stringify({ id, method }) }); });
    await send("Profiler.enable");
    await send("Profiler.start");
    await new Promise(resolve => setTimeout(resolve, 4000));
    const stopped = await send("Profiler.stop");
    const profile = stopped?.profile as { nodes: { id: number; callFrame: { functionName: string; url: string }; hitCount?: number }[] } | undefined;
    const hits = (profile?.nodes ?? []).filter(node => node.hitCount);
    const total = hits.reduce((sum, node) => sum + node.hitCount!, 0), idle = hits.filter(node => /^\((idle|program|root)\)$/u.test(node.callFrame.functionName)).reduce((sum, node) => sum + node.hitCount!, 0);
    rows.push({ script: decodeURIComponent(target.url).split("/").slice(-1)[0]!.slice(0, 40), answered: profile !== undefined, busyPercent: total ? Math.round((total - idle) / total * 100) : null, top: hits.filter(node => !/^\(/u.test(node.callFrame.functionName)).sort((a, b) => b.hitCount! - a.hitCount!).slice(0, 4).map(node => `${node.callFrame.functionName.slice(0, 90) || node.callFrame.url.slice(-40)} ${node.hitCount}`) });
    cdp.off("Target.receivedMessageFromTarget", listen);
    await cdp.send("Target.detachFromTarget", { sessionId }).catch(() => undefined);
  }
  return rows;
}

/** 🔎️ What the pane says about the document it holds: its title, page count, the recent list, open notices and dialogs. */
const state = (pane: Pane) => pane.page.evaluate(() => ({
  title: document.title,
  pages: (document.querySelector('[data-ui-node-key="pdf-view-page-count"]')?.textContent ?? "").trim(),
  recent: [...document.querySelectorAll("[data-semio-recent-documents] option")].map(option => `${option.textContent?.trim()} = ${(option as HTMLOptionElement).value}`),
  bands: [...document.querySelectorAll("[data-semio-reopen-skipped],[data-semio-tab-conflict],[data-semio-save-locked],[data-semio-transient-notice]")].map(band => (band.textContent ?? "").trim().slice(0, 200)),
  busy: document.querySelectorAll('[aria-busy="true"],[data-semio-canvas-skeleton],[role="progressbar"]').length,
}));

/** ⌨️ Presses `key` and waits until the square has moved; `null` when it never does. */
async function step(pane: Pane, key: string) {
  const before = (await square(pane))?.at, started = performance.now();
  await pane.page.keyboard.press(key);
  while (performance.now() - started < 20_000) {
    const now = (await square(pane))?.at;
    if (now && now !== before) return Math.round(performance.now() - started);
    await pane.page.waitForTimeout(20);
  }
  return null;
}

const near = (now: string | undefined, then: string | undefined) => now !== undefined && then !== undefined && now.split(",").every((value, index) => Math.abs(Number(value) - Number(then.split(",")[index])) <= 6);

async function stored(pane: Pane, label: string) {
  await pane.page.waitForTimeout(8000);
  const dump = join(out, `stored-${label}.json`);
  await Bun.write(dump, JSON.stringify(await rawStorage(pane.page)));
  const counted = run([join(import.meta.dir, "history-records.py"), dump]);
  return counted.ok ? JSON.parse(counted.output) as Record<string, { records: number; historyBytes: number; archiveBytes: number }> : { error: counted.error };
}

async function many(browser: Browser, UNDO: "mixed" | "none" | "end", TOTAL: number) {
  const name = `${UNDO}-${TOTAL}`;
  const cdp = await browser.newBrowserCDPSession();
  const pane = await session(browser, "en-US", `many-${name}`);
  const blocks: Record<string, unknown>[] = [], times: number[] = [];
  const evidence: Record<string, unknown> = { wanted: TOTAL, blocks };
  let done = 0, undos = 0, redos = 0, missed = 0;
  const boot: string[] = [];
  pane.page.on("console", message => { if (/BOOTDBG|document-load|read-back|reopen/u.test(message.text())) boot.push(message.text().slice(0, 400)); });
  try {
    await pane.context.addInitScript(TRAFFIC);
    await reload(pane.page);
    const opened = await pane.open(path);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(4000);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pane.page.waitForTimeout(3000);
    const found = await square(pane);
    if (!found) throw new Error("the blue square is not painted");
    await pane.page.mouse.click(found.centre.x, found.centre.y);
    await pane.page.waitForTimeout(3000);
    evidence.storedBefore = await stored(pane, `${name}-0`);
    const press = async (key: string) => { const ms = await step(pane, key); done++; if (ms === null) missed++; else times.push(ms); };
    const measure = async () => {
      const sorted = [...times].sort((a, b) => a - b);
      const block = { edits: done, rendererMb: await rendererMb(cdp), elapsedS: Math.round(performance.now() / 1000), undos, redos, missed, medianMs: sorted[sorted.length >> 1] ?? null, p95Ms: sorted[Math.floor(sorted.length * 0.95)] ?? null, stored: await stored(pane, `${name}-${done}`), faults: pane.faults.filter(fault => !/DEBUGREFUSE/u.test(fault)).slice(-3).map(fault => fault.slice(0, 200)) };
      blocks.push(block);
      console.log(`TIMING edits-${done} ${JSON.stringify(block)}`);
      times.length = 0;
    };
    let next = 25, turn = 0;
    while (done < TOTAL && missed < 5) {
      const key = ["Shift+ArrowRight", "Shift+ArrowDown", "Shift+ArrowLeft", "Shift+ArrowUp"][Math.floor(turn / 5) % 4]!;
      for (let index = 0; index < 5 && done < TOTAL; index++) await press(key);
      turn += 5;
      if (turn % 50 === 0 && UNDO === "mixed") {
        for (let index = 0; index < 4 && done < TOTAL; index++) { await press(`${mod}+z`); undos++; }
        for (let index = 0; index < 2 && done < TOTAL; index++) { await press(`${mod}+Shift+z`); redos++; }
      }
      if (done >= next) { await measure(); next += next < 100 ? 25 : 50; }
    }
    if (UNDO === "end") { await press(`${mod}+z`); undos++; }
    await measure();
    // The shell checks in by itself after 20 s without an edit (AUTO_CHECKIN_IDLE_MS): that names every edit since the last check-in.
    await pane.page.waitForTimeout(30_000);
    const transitionsOf = (rows: unknown) => Object.values(rows as Record<string, { sizes?: Record<string, { all?: number[] }> }>).map(row => row.sizes?.["67"]?.all ?? []).sort((a, b) => b.length - a.length)[0] ?? [];
    let forced: string | undefined;
    if (transitionsOf(await stored(pane, `${name}-idle`)).length <= undos + redos) {
      // Idle time alone has not written one: the explicit check-in of the History panel does the same.
      forced = await pane.press("commitCheckpoint").then(String, error => `failed: ${String(error).slice(0, 150)}`);
      await pane.page.waitForTimeout(8000);
    }
    const settled = await stored(pane, `${name}-checked-in`) as Record<string, { records: number; sizes?: Record<string, { all?: number[] }> }>;
    const transitions = Object.values(settled).map(row => row.sizes?.["67"]?.all ?? []).sort((a, b) => b.length - a.length)[0] ?? [];
    evidence.checkIns = { transitionRecords: transitions.length, ofUndoAndRedo: undos + redos, further: transitions.length - undos - redos, largestBytes: Math.max(0, ...transitions), forced };
    console.log(`TIMING check-in-${name} ${JSON.stringify(evidence.checkIns)}`);
    const onScreen = (await square(pane))?.at;
    const first = await pane.save(`${name}-before-reload.pdf`, 240_000).then(file => inFile(file.path).output, error => `save failed: ${String(error).slice(0, 200)}`);
    await pane.page.waitForTimeout(15_000);
    const bootBefore = boot.length, cpu: number[] = [];
    const started = performance.now();
    // Timed from the reload itself: the first moment the square is painted where it was, without any settling wait.
    await pane.page.reload();
    let shownMs: number | null = null;
    while (shownMs === null && performance.now() - started < 120_000) {
      const now = await square(pane).catch(() => null);
      if (near(now?.at, onScreen)) shownMs = Math.round(performance.now() - started);
      else await pane.page.waitForTimeout(100);
    }
    evidence.shownAfterReloadMs = shownMs;
    console.log(`TIMING shown-${name} ${shownMs}`);
    await pane.page.waitForTimeout(5000);
    let sampled = 0, profiled = false;
    let again = await square(pane);
    const lost = async () => (await pane.notices()).some(line => line.startsWith("browser-documents.reopen-failed|") || line.startsWith("shell.documentTransfer.folder-detached|"));
    let paintedMs: number | undefined;
    while (!near(again?.at, onScreen) && !await lost() && performance.now() - started < 180_000) { await pane.page.waitForTimeout(250); again = await square(pane); if (again && paintedMs === undefined) paintedMs = Math.round(performance.now() - started); if (performance.now() - sampled > 10_000) { sampled = performance.now(); cpu.push(Math.round(await rendererCpu(cdp))); }
      if (!profiled && performance.now() - started > 45_000) { profiled = true; evidence.workersDuringWait = await workerLoad(cdp).catch(error => String(error).slice(0, 200)); } }
    evidence.reopened = near(again?.at, onScreen);
    evidence.squarePaintedMs = paintedMs ?? null;
    evidence.cpuPercentEvery10s = cpu;
    // The stored records across the reopen, one edit on whatever page is shown, and Save: none may shrink or vanish.
    type Records = Record<string, { archiveBytes: number; sha256: string; records: number }>;
    const snapshot = async (label: string) => {
      const dump = join(out, `stored-${name}-${label}.json`);
      await Bun.write(dump, JSON.stringify(await rawStorage(pane.page)));
      const counted = run([join(import.meta.dir, "history-records.py"), dump]);
      return Object.fromEntries(Object.entries((counted.ok ? JSON.parse(counted.output) : {}) as Records).map(([key, row]) => [key, { bytes: row.archiveBytes, sha: row.sha256, records: row.records }]));
    };
    const early = settled as unknown as Records;
    const before = Object.fromEntries(Object.entries(early).map(([key, row]) => [key, { bytes: row.archiveBytes, sha: row.sha256, records: row.records }]));
    await pane.page.waitForTimeout(Math.max(0, started + 30_000 - performance.now()));
    const at30 = await snapshot("after-30s");
    await pane.showTab("pdf.object");
    const typed = await pane.insertText("Typed after reload", "1").then(result => result.visible, error => `refused: ${String(error).slice(0, 150)}`);
    await pane.page.waitForTimeout(10_000);
    const afterEdit = await snapshot("after-edit");
    const savedNow = await pane.save(`${name}-typed.pdf`, 120_000).then(file => run(["-c", "import sys,pymupdf\nd=pymupdf.open(sys.argv[1]);print(repr(d[0].get_text()[:120]), 'drawings', len(d[0].get_drawings()))", file.path]).output, error => `save failed: ${String(error).slice(0, 150)}`);
    await pane.page.waitForTimeout(8000);
    const afterSave = await snapshot("after-save");
    const shrunk = [["30 s after the reload", at30], ["after one edit", afterEdit], ["after Save", afterSave]].flatMap(([label, rows]) => Object.entries(before).flatMap(([key, row]) => {
      const now = (rows as typeof before)[key];
      return !now ? [`${label}: ${key} is gone`] : now.bytes < row.bytes || now.records < row.records ? [`${label}: ${key} shrank from ${row.bytes} B / ${row.records} records to ${now.bytes} B / ${now.records}`] : [];
    }));
    evidence.storedAcrossReopen = { before, at30, typed, afterEdit, savedNow, afterSave, shrunk };
    console.log(`TIMING stored-across-${name} ${JSON.stringify(evidence.storedAcrossReopen)}`);
    evidence.afterReload = await state(pane);
    evidence.documentWords = { textLayer: (await pane.pageText().catch(() => "")).includes("Many edits"), accessibilityTree: (await pane.page.locator("body").ariaSnapshot().catch(() => "")).includes("Many edits") };
    const traffic = await pane.page.evaluate(() => (window as unknown as { __traffic?: [number, string, string, string][] }).__traffic ?? []);
    await Bun.write(join(out, `${name}-traffic.json`), JSON.stringify(traffic));
    evidence.traffic = { messages: traffic.length, loadOrDone: traffic.filter(row => /load|archive|done/iu.test(row[3])).slice(-12).map(row => `+${((row[0] - (traffic[0]?.[0] ?? 0)) / 1000).toFixed(1)}s ${row[1]} ${row[2]} ${row[3].slice(0, 160)}`), last: traffic.slice(-6).map(row => `+${((row[0] - (traffic[0]?.[0] ?? 0)) / 1000).toFixed(1)}s ${row[1]} ${row[2]} ${row[3].slice(0, 160)}`) };
    evidence.bootLines = boot.slice(bootBefore).slice(0, 8);
    evidence.editedRecords = Object.keys((settled as Record<string, unknown>));
    evidence.openAfterReloadMs = Math.round(performance.now() - started);
    const second = await pane.save(`${name}-after-reload.pdf`, 240_000).then(file => inFile(file.path).output, error => `save failed: ${String(error).slice(0, 200)}`);
    Object.assign(evidence, { done, undos, redos, missed, onScreen, onScreenAfterReload: again?.at, inFileBeforeReload: first, inFileAfterReload: second, notices: (await pane.notices()).slice(-4) });
    await pane.shot(`${name}-after-reload`);
    if (!evidence.reopened) {
      const band = pane.page.locator("[data-semio-recent-documents]");
      const listed = await band.locator("select option").allTextContents().catch(() => [] as string[]);
      const wanted = listed.find(option => option.includes("square"));
      let fromList: unknown = { listed, opened: false };
      if (wanted) {
        const seen = (await pane.notices()).length, chosenAt = performance.now();
        await band.locator("select").selectOption({ label: wanted });
        await band.getByRole("button", { name: "Open", exact: true }).click();
        let opened = await square(pane);
        for (const deadline = Date.now() + 240_000; !near(opened?.at, onScreen) && Date.now() < deadline; opened = await square(pane)) await pane.page.waitForTimeout(500);
        fromList = { listed, opened: near(opened?.at, onScreen), ms: Math.round(performance.now() - chosenAt), state: await state(pane), notices: (await pane.notices()).slice(seen).slice(-3) };
        await pane.shot(`${name}-from-list`);
      }
      evidence.fromRecentList = fromList;
    }
  } catch (error) {
    evidence.error = String(error).slice(0, 400);
  } finally {
    const pass = missed === 0 && done >= TOTAL && (evidence.checkIns as { further?: number } | undefined)?.further! > 0 && evidence.reopened === true && near(evidence.onScreenAfterReload as string | undefined, evidence.onScreen as string | undefined) && evidence.inFileBeforeReload === evidence.inFileAfterReload && String(evidence.inFileAfterReload).startsWith("[");
    verdicts.push({ step: `${name}: all edits are there after a reload`, pass, evidence });
    console.log(`TIMING edits-result-${name} ${JSON.stringify({ ...evidence, blocks: undefined })}`);
    await pane.context.close();
  }
}

await runSteps(["none-140", "end-140", "mixed-320"], Object.fromEntries((["none-140", "end-140", "mixed-320"] as const).map(step => [step, (browser: Browser) => many(browser, step.split("-")[0] as "mixed", Number(step.split("-")[1]))])));
