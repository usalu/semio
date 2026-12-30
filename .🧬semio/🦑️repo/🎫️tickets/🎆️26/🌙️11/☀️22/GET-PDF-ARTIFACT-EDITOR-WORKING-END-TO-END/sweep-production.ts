import type { Browser, Page } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixture, fixtures, isPrefix, runSteps, session, verdicts } from "./journey-kit.ts";

/** 🏭️ Production sweep of the PDF 1.7 pane: many pages, a very large file, typing latency and Unicode text, with measured times and third-party readers.
 * Usage: as `pdf-pane-journey.ts`, after `python -I production-oracle.py fixtures "$PDF_JOURNEY_FIXTURES/production"`.
 * @see ./production-oracle.py */
const BOUNDS = { openMs: 10_000, insertMs: 1_000, blockMs: 100, saveMs: 10_000 };
const oracle = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "production-oracle.py"), ...args]); return { ok: run.exitCode === 0, output: `${run.stdout}${run.stderr}`.slice(-1200) }; };

/** ⏱️ Records frame gaps and long tasks while `work` runs. */
async function measured<T>(page: Page, work: () => Promise<T>) {
  await page.evaluate(() => {
    const state = { gaps: [] as number[], tasks: [] as number[], last: performance.now(), running: true };
    const observer = new PerformanceObserver(list => state.tasks.push(...list.getEntries().map(entry => entry.duration)));
    observer.observe({ entryTypes: ["longtask"] });
    const tick = (now: number) => { state.gaps.push(now - state.last); state.last = now; if (state.running) requestAnimationFrame(tick); else observer.disconnect(); };
    requestAnimationFrame(tick);
    Object.assign(window, { __production: state });
  });
  const started = performance.now(), result = await work(), ms = Math.round(performance.now() - started);
  const frames = await page.evaluate(() => {
    const state = (window as unknown as { __production: { gaps: number[]; tasks: number[]; running: boolean } }).__production;
    state.running = false;
    const sorted = [...state.gaps].sort((left, right) => left - right);
    return { frames: sorted.length, p95GapMs: Math.round(sorted[Math.floor(sorted.length * .95)] ?? 0), longestGapMs: Math.round(sorted.at(-1) ?? 0), longTasks: state.tasks.length, longestTaskMs: Math.round(Math.max(0, ...state.tasks)) };
  });
  return { result, ms, ...frames };
}

/** ✍️ Fills the insert form and measures from Execute until the Text layer tab shows the text. */
async function timedInsert(pane: Awaited<ReturnType<typeof session>>, value: string, y: string) {
  await pane.showTab("pdf.object");
  await pane.press("insert-text");
  for (const [key, entry] of Object.entries({ page: "1", x: "72", y, text: value, height: "14" })) await (await pane.field("insert-text", key)).fill(entry);
  await pane.showTab("pdf.text-layer");
  return measured(pane.page, async () => {
    const submitted = await pane.submit("insert-text");
    const shown = await pane.page.waitForFunction(text => document.body.innerText.includes(text), value, { polling: "raf", timeout: 60_000 }).then(() => true, () => false);
    return { submitted, shown };
  });
}

async function large(browser: Browser, name: string, pages: number) {
  const pane = await session(browser, "en-US", name), path = join(fixtures, "production", `${name}.pdf`);
  try {
    const opened = await measured(pane.page, () => pane.open(path, 300_000));
    const ok = opened.result.notice.startsWith("shell.documentTransfer.file-opened|");
    const listed = ok && await pane.page.waitForFunction(total => new RegExp(`Page 1 / ${total}`, "u").test(document.body.textContent ?? ""), pages, { timeout: 60_000 }).then(() => true, () => false);
    await pane.shot(`${name}-opened`);
    verdicts.push({ step: `${name}: opens and shows page 1 of ${pages} within ${BOUNDS.openMs} ms`, pass: ok && listed && opened.ms <= BOUNDS.openMs, evidence: { opened, listed } });
    if (!ok) return;
    const marker = `Edited ${name}`, inserted = await timedInsert(pane, marker, "760");
    verdicts.push({ step: `${name}: an insert shows within ${BOUNDS.insertMs} ms`, pass: inserted.result.shown && inserted.ms <= BOUNDS.insertMs, evidence: { inserted } });
    const saved = await measured(pane.page, () => pane.save(`${name}-saved.pdf`, 300_000));
    const original = new Uint8Array(await Bun.file(path).arrayBuffer());
    const intact = oracle("intact", path, saved.result.path), read = oracle("text", saved.result.path, "1", marker);
    verdicts.push({ step: `${name}: saves incrementally within ${BOUNDS.saveMs} ms and both readers agree`, pass: isPrefix(original, saved.result.bytes) && intact.ok && read.ok && saved.ms <= BOUNDS.saveMs, evidence: { ms: saved.ms, longestTaskMs: saved.longestTaskMs, longestGapMs: saved.longestGapMs, bytes: saved.result.bytes.byteLength, intact, read } });
    consoleVerdict(name, pane);
  } finally { await pane.context.close(); }
}

async function latency(browser: Browser) {
  const pane = await session(browser, "en-US", "latency");
  try {
    await pane.open(fixture);
    const rows = [];
    for (let index = 0; index < 10; index++) rows.push(await timedInsert(pane, `Latency ${index} ends`, String(700 - index * 20)));
    const times = rows.map(row => row.ms).sort((left, right) => left - right), blocked = Math.max(...rows.map(row => row.longestTaskMs));
    verdicts.push({ step: `latency: ten inserts, median within ${BOUNDS.insertMs} ms, no block above ${BOUNDS.blockMs} ms`, pass: rows.every(row => row.result.shown) && times[5]! <= BOUNDS.insertMs && blocked <= BOUNDS.blockMs, evidence: { median: times[5], worst: times.at(-1), blocked, rows } });
    consoleVerdict("latency", pane);
  } finally { await pane.context.close(); }
}

async function unicode(browser: Browser, code: string, value: string) {
  const pane = await session(browser, "en-US", `unicode-${code}`);
  try {
    await pane.open(fixture);
    const inserted = await timedInsert(pane, value, "700");
    const alerts = await pane.alerts();
    await pane.shot(`unicode-${code}`);
    const saved = await pane.save(`unicode-${code}.pdf`), read = oracle("text", saved.path, "1", value);
    verdicts.push({ step: `unicode-${code}: "${value}" survives Save in both readers`, pass: inserted.result.shown && read.ok, evidence: { inserted, alerts, read } });
    consoleVerdict(`unicode-${code}`, pane);
  } finally { await pane.context.close(); }
}

const scripts = { latin: "Größe 5 € – „Maß“", greek: "Ωμέγα", cyrillic: "Привет", cjk: "漢字", hebrew: "שלום", emoji: "Done ✅" };
await runSteps(["latency", "many-500", ...Object.keys(scripts).map(code => `unicode-${code}`), "heavy-100mb"], {
  latency, "many-500": browser => large(browser, "many-500", 500), "heavy-100mb": browser => large(browser, "heavy-100mb", 25),
  ...Object.fromEntries(Object.entries(scripts).map(([code, value]) => [`unicode-${code}`, (browser: Browser) => unicode(browser, code, value)])),
});
