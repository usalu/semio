import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { clickUncovered, consoleVerdict, fixtures, out, rendererMb, runSteps, session, verdicts } from "./journey-kit.ts";

/** ⏱️ Times of a small, a 120-page and an image-heavy PDF (open, first page, page turn, zoom, edit to paint, save) and the renderer's resident memory after opening, after paging and after the document was replaced by the small one.
 * A verdict passes when every operation had its visible or saved effect; the numbers are evidence, not bounds. The pane has no command that closes a document, so "replaced" stands for close.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [small long images]` from the repo root.
 * @see ./batch2-oracle.py */
type Pane = Awaited<ReturnType<typeof session>>;
const folder = join(fixtures, "timing");
const oracle = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "batch2-oracle.py"), ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: run.exitCode === 0, output: `${run.stdout}${run.stderr}`.slice(-1200) }; };
if (!await Bun.file(join(folder, "images.pdf")).exists()) {
  const built = oracle("timing-fixtures", folder);
  if (!built.ok) throw new Error(`fixtures failed: ${built.output}`);
}
const mod = process.platform === "darwin" ? "Meta" : "Control";

/** 🎨️ Waits, frame by frame, until the page number reads `page` and the page canvas shows that page's marker colour above every other marker; returns the elapsed time from `started`. The four marker colours repeat every four pages, so the colour alone also passes on an intermediate page of a queue of page turns. */
async function shown(pane: Pane, page: number, pages: number, started: number) {
  const ok = await pane.page.waitForFunction(({ wanted, label }) => {
    if (!new RegExp(`(^|[^0-9])${label}(?![0-9])`).test(document.body.innerText)) return false;
    const canvas = document.querySelector<HTMLCanvasElement>(".semio-canvas-2d-host canvas");
    const context = canvas?.getContext("2d");
    if (!canvas || !context || canvas.width < 200) return false;
    const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
    for (let i = 0, row = canvas.width * 4; i < data.length; i += 4) {
      const r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
      const found = r > 240 && g < 20 && b < 20 ? 0 : r < 20 && g > 185 && g < 225 && b < 20 ? 1 : r < 20 && g < 20 && b > 240 ? 2 : r > 240 && g < 20 && b > 240 ? 3 : -1;
      if (found >= 0 && data[i + 4] === r && data[i + row] === r) return found === wanted;
    }
    return false;
  }, { wanted: (page - 1) % 4, label: `${page} of ${pages}` }, { polling: "raf", timeout: 120_000 }).then(() => true, () => false);
  return { ok, ms: Math.round(performance.now() - started) };
}

async function changed(pane: Pane, before: string, started: number) {
  for (const deadline = Date.now() + 60_000; Date.now() < deadline; await pane.page.waitForTimeout(16)) if (JSON.stringify(await pane.canvasHash()) !== before) return { ok: true, ms: Math.round(performance.now() - started) };
  return { ok: false, ms: Math.round(performance.now() - started) };
}

/** 💾️ Lists the Save File row first, so the measured time holds only the click and the save. */
async function timedSave(pane: Pane, name: string) {
  const row = '[id^="command."][id$=".saveArtifactFile"]:not([id^="command.category."])';
  const tabs = '[id^="command.category."]:not([id$=".form"]):not([id$=".list"])';
  if (await pane.page.locator(row).count() === 0) {
    if (await pane.page.locator(tabs).count() === 0) await clickUncovered(pane.page, '[id="framework.category.command"]');
    await pane.page.waitForTimeout(500);
    for (const id of await pane.page.locator(tabs).evaluateAll(nodes => nodes.map(node => node.id))) {
      if (await pane.page.locator(row).count() > 0) break;
      await pane.page.locator(`[id="${id}"]`).click();
      await pane.page.waitForTimeout(300);
    }
  }
  const started = performance.now();
  const [download] = await Promise.all([pane.page.waitForEvent("download", { timeout: 300_000 }), pane.page.locator(row).first().click()]);
  const path = join(out, name);
  await download.saveAs(path);
  return { path, ms: Math.round(performance.now() - started) };
}

async function measure(browser: Browser, name: "small" | "long" | "images") {
  const pane = await session(browser, "en-US", `timing-${name}`);
  const path = join(folder, `${name}.pdf`);
  const times: Record<string, number> = {}, memory: Record<string, number> = {}, effects: Record<string, boolean> = {};
  const note = (key: string, result: { ok: boolean; ms: number }) => { times[key] = result.ms; effects[key] = result.ok; };
  const pages = name === "small" ? 3 : name === "long" ? 120 : 30;
  try {
    const cdp = await browser.newBrowserCDPSession();
    memory.emptyMb = await rendererMb(cdp);
    let started = 0;
    const opened = await pane.open(path, 300_000, { beforeChoose: async () => { started = performance.now(); } });
    note("openMs", { ok: opened.notice.startsWith("shell.documentTransfer.file-opened|"), ms: Math.round(performance.now() - started) });
    if (!effects.openMs) {
      effects.refused = false;
      verdicts.push({ step: `timing ${name}: the file opens`, pass: false, evidence: { notice: opened.notice, afterMs: times.openMs, faults: pane.faults.filter(fault => !/DEBUGREFUSE/u.test(fault)).slice(0, 4).map(fault => fault.slice(0, 300)) } });
      return;
    }
    note("firstPageMs", await shown(pane, 1, pages, started));
    await pane.page.waitForTimeout(3000);
    memory.openedMb = await rendererMb(cdp);
    await pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    started = performance.now();
    await pane.page.keyboard.press("PageDown");
    note("pageTurnMs", await shown(pane, 2, pages, started));
    for (let page = 3; page <= pages; page++) {
      await pane.page.keyboard.press("PageDown");
      await pane.page.waitForTimeout(120);
    }
    effects.lastPage = (await shown(pane, pages, pages, performance.now())).ok;
    await pane.page.waitForTimeout(3000);
    memory.pagedMb = await rendererMb(cdp);
    for (let page = pages - 1; page >= 1; page--) await pane.page.keyboard.press("PageUp");
    effects.backToFirst = (await shown(pane, 1, pages, performance.now())).ok;
    await pane.page.waitForTimeout(2000);
    let before = JSON.stringify(await pane.canvasHash());
    started = performance.now();
    await pane.page.keyboard.press(`${mod}+=`);
    note("zoomMs", await changed(pane, before, started));
    await pane.page.keyboard.press(`${mod}+0`);
    await pane.page.waitForTimeout(3000);
    await pane.press("insert-text");
    if (await pane.page.locator('[id$="action.insertText.arg.page.input"], [id^="command."][id$=".insert-text.arg.page"]').count() === 0) await pane.press("insert-text");
    for (const [key, entry] of Object.entries({ page: "1", x: "200", y: "700", text: "TIMED EDIT", height: "36" })) await (await pane.field("insert-text", key)).fill(entry);
    before = JSON.stringify(await pane.canvasHash());
    started = performance.now();
    await pane.submit("insert-text");
    note("editToPaintMs", await changed(pane, before, started));
    await pane.page.waitForTimeout(2000);
    const saved = await timedSave(pane, `${name}-saved.pdf`);
    const read = oracle("text", saved.path, "1", "TIMED EDIT");
    note("saveMs", { ok: read.ok, ms: saved.ms });
    const replaced = await pane.open(join(folder, "small.pdf"), 300_000);
    effects.replaced = replaced.notice.startsWith("shell.documentTransfer.file-opened|") && (await shown(pane, 1, 3, performance.now())).ok;
    await pane.page.waitForTimeout(10_000);
    memory.replacedMb = await rendererMb(cdp);
    await pane.shot(`timing-${name}`);
    consoleVerdict(`timing ${name}`, pane);
  } finally {
    verdicts.push({ step: `timing ${name}: every measured operation had its effect`, pass: Object.keys(effects).length === 9 && Object.values(effects).every(Boolean), evidence: { bytes: Bun.file(path).size, times, rendererMemory: memory, effects } });
    console.log(`TIMING ${name} ${JSON.stringify({ times, memory, effects })}`);
    await pane.context.close();
  }
}

await runSteps(["small", "long", "images"], { small: browser => measure(browser, "small"), long: browser => measure(browser, "long"), images: browser => measure(browser, "images") });
