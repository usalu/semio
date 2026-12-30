import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { fixtures, out, rendererMb, root, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 🐘️ Where dense documents end: one page with 10,000, 25,000 and 50,000 separate paths, 5,000 bookmarks, 2,000 comments and a page of 200,000 characters. For each: does it open; is the page what pdf.js draws; can one still zoom, turn the page, edit and save; times and renderer memory; and, where something is left out, does the editor say so.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [paths-10000 paths-25000 paths-50000 bookmarks-5000 comments-2000 text-200000]` from the repo root.
 * @see ./dense-fixtures.py
 * @see ./dense-reference.mjs */
type Pane = Awaited<ReturnType<typeof session>>;
const folder = join(fixtures, "dense");
const run = (command: string[]) => { const done = Bun.spawnSync(command, { stdout: "pipe", stderr: "pipe", cwd: root }); return { ok: done.exitCode === 0, output: done.stdout.toString(), error: done.stderr.toString().slice(-600) }; };
if (!await Bun.file(join(folder, "text-200000.pdf")).exists()) {
  const built = run([...python, join(import.meta.dir, "dense-fixtures.py"), folder]);
  if (!built.ok) throw new Error(`fixtures failed: ${built.error}`);
}
const mod = process.platform === "darwin" ? "Meta" : "Control";
const DEAD = /actor-poll\.terminal|panicked|unreachable|pageerror/u;
const SAYS = /not (?:all )?(?:shown|displayed|listed|drawn)|left out|omitted|too (?:large|many|complex)|only the first|truncated|further [a-z ]*not listed|more not shown|nicht (?:alle )?(?:angezeigt|dargestellt|aufgeführt)|ausgelassen|zu (?:groß|viele|komplex)|nur die ersten|weitere [^.]*nicht/iu;

/** 📄️ Page 1 on the pane canvas in the cells of the reference: which of them hold ink; `null` while the red page marker is not there. */
const cells = (pane: Pane) => pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
  const canvas = node as HTMLCanvasElement;
  const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
  let x0 = 1e9, y0 = 1e9, x1 = -1;
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const at = (y * canvas.width + x) * 4;
    if (data[at]! > 240 && data[at + 1]! < 20 && data[at + 2]! < 20) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + 1); }
  }
  if (x1 - x0 < 20) return null;
  const zoom = (x1 - x0) / 80;
  let found = "";
  for (let top = 150; top < 768; top += 6) for (let left = 36; left < 576; left += 6) {
    let ink = 0;
    for (let y = Math.floor(y0 + (top - 40) * zoom); y < Math.ceil(y0 + (top - 34) * zoom) && !ink; y++) for (let x = Math.floor(x0 + (left - 40) * zoom); x < Math.ceil(x0 + (left - 34) * zoom); x++) {
      if (x < 0 || y < 0 || x >= canvas.width || y >= canvas.height) continue;
      const at = (y * canvas.width + x) * 4;
      if (data[at + 3] === 255 && (data[at]! < 245 || data[at + 1]! < 245 || data[at + 2]! < 245)) { ink = 1; break; }
    }
    found += ink;
  }
  return found;
});

/** 📏️ Of the reference's inked cells the share the pane inks too, and of the pane's inked cells the share the reference inks. */
function agreement(wanted: string, found: string | null) {
  if (found === null) return { recall: 0, precision: 0 };
  let both = 0, reference = 0, shown = 0;
  for (let index = 0; index < wanted.length; index++) {
    reference += Number(wanted[index]);
    shown += Number(found[index]);
    both += Number(wanted[index] === "1" && found[index] === "1");
  }
  return { recall: reference ? Math.round(both / reference * 1000) / 1000 : 1, precision: shown ? Math.round(both / shown * 1000) / 1000 : 1 };
}

/** 🔚️ Scrolls every scrolling box of `window` to its end until the rows stop changing; returns the highest number a row named `word` carries. */
async function lastListed(pane: Pane, window: string, word: string) {
  await pane.showTab(window);
  let last = 0;
  for (let turn = 0, still = 0; turn < 200 && still < 5; turn++) {
    const found = await pane.page.locator(`[id="${window}"]`).first().evaluate((node, word) => {
      for (const element of [node, ...node.querySelectorAll("*"), node.parentElement]) if (element && element.scrollHeight > element.clientHeight + 4) element.scrollTop = element.scrollHeight;
      return Math.max(0, ...[...(node.textContent ?? "").matchAll(new RegExp(`${word} (\\d+)`, "gu"))].map(match => Number(match[1])));
    }, word);
    still = found === last ? still + 1 : 0;
    last = Math.max(last, found);
    await pane.page.waitForTimeout(500);
  }
  return last;
}

async function hashChanged(pane: Pane, before: string, ms = 60_000) {
  const started = performance.now();
  while (performance.now() - started < ms) {
    if (JSON.stringify(await pane.canvasHash()) !== before) return { ok: true, ms: Math.round(performance.now() - started) };
    await pane.page.waitForTimeout(50);
  }
  return { ok: false, ms: Math.round(performance.now() - started) };
}

async function dense(browser: Browser, name: string) {
  const path = join(folder, `${name}.pdf`), evidence: Record<string, unknown> = { bytes: Bun.file(path).size }, times: Record<string, number> = {}, memory: Record<string, number> = {};
  const reference = run(["node", join(import.meta.dir, "dense-reference.mjs"), path, join(out, `${name}-pdfjs.png`)]);
  const pane = await session(browser, "en-US", name);
  const dead = () => pane.faults.filter(fault => DEAD.test(fault)).slice(0, 4).map(fault => fault.slice(0, 250));
  const step = async (label: string, work: () => Promise<{ ok: boolean; [key: string]: unknown }>) => {
    const result = await work().catch(error => ({ ok: false, error: String(error).slice(0, 250) }));
    verdicts.push({ step: `${name}: ${label}`, pass: result.ok && dead().length === 0, evidence: { ...result, dead: dead() } });
    return result;
  };
  try {
    const cdp = await browser.newBrowserCDPSession();
    memory.emptyMb = await rendererMb(cdp);
    const started = performance.now();
    const opened = await step("opens", async () => {
      const result = await pane.open(path, 300_000);
      times.openMs = Math.round(performance.now() - started);
      return { ok: result.notice.startsWith("shell.documentTransfer.file-opened|"), notice: result.notice };
    });
    if (!opened.ok) return;
    let found: string | null = null;
    for (const deadline = Date.now() + 120_000; found === null && Date.now() < deadline; found = await cells(pane)) await pane.page.waitForTimeout(250);
    times.firstPageMs = Math.round(performance.now() - started);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pane.page.waitForTimeout(8000);
    memory.openedMb = await rendererMb(cdp);
    await pane.shot(`${name}-page`);
    await step("the page shows what pdf.js draws, or says what it leaves out", async () => {
      const shown = agreement(reference.output.trim(), await cells(pane));
      const said = (await pane.page.evaluate(() => document.body.innerText)).split("\n").filter(line => SAYS.test(line)).slice(0, 5);
      const notices = (await pane.notices()).filter(line => SAYS.test(line));
      const complete = shown.recall >= 0.97;
      return { ok: reference.ok && (complete || said.length + notices.length > 0), complete, ...shown, said, notices, referenceError: reference.ok ? undefined : reference.error };
    });
    if (name.startsWith("bookmarks")) await step("the outline reaches the last of 5000 bookmarks, or says it stops", async () => {
      const last = await lastListed(pane, "pdf.outline", "Bookmark");
      const said = (await pane.page.locator('[id="pdf.outline"]').first().innerText()).split("\n").filter(line => SAYS.test(line));
      return { ok: last === 5000 || said.length > 0, lastListed: last, said };
    });
    if (name.startsWith("comments")) await step("the comments window reaches the last of 2000 comments, or says it stops", async () => {
      const last = await lastListed(pane, "pdf.comments", "Comment");
      const said = (await pane.page.locator('[id="pdf.comments"]').first().innerText()).split("\n").filter(line => SAYS.test(line));
      return { ok: last === 2000 || said.length > 0, lastListed: last, said };
    });
    if (name.startsWith("text")) await step("the text layer reaches the last word, or says it stops", async () => {
      const tail = await pane.shows("TAILWORD", 30_000);
      await pane.showTab("pdf.text-layer");
      const said = (await pane.page.locator('[id="pdf.text-layer"]').first().innerText()).split("\n").filter(line => SAYS.test(line)).slice(0, 5);
      return { ok: tail || said.length > 0, tail, said };
    });
    await step("still zooms", async () => {
      const before = JSON.stringify(await pane.canvasHash());
      await pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
      await pane.page.keyboard.press(`${mod}+=`);
      const result = await hashChanged(pane, before);
      times.zoomMs = result.ms;
      await pane.page.keyboard.press(`${mod}+0`);
      await pane.page.waitForTimeout(3000);
      return result;
    });
    await step("still turns the page", async () => {
      const before = JSON.stringify(await pane.canvasHash());
      await pane.page.keyboard.press("PageDown");
      const result = await hashChanged(pane, before);
      times.pageTurnMs = result.ms;
      await pane.page.waitForTimeout(3000);
      await pane.page.keyboard.press("PageUp");
      await pane.page.waitForTimeout(3000);
      return result;
    });
    await step("still edits", async () => {
      await pane.showTab("pdf.object");
      await pane.press("insert-text");
      for (const [key, entry] of Object.entries({ page: "1", x: "300", y: "700", text: "AFTER EDIT", height: "24" })) await (await pane.field("insert-text", key)).fill(entry);
      const before = JSON.stringify(await pane.canvasHash());
      await pane.submit("insert-text");
      const result = await hashChanged(pane, before);
      times.editToPaintMs = result.ms;
      return result;
    });
    await step("still saves a file that keeps everything", async () => {
      const savedAt = performance.now();
      const file = await pane.save(`${name}-saved.pdf`, 300_000);
      times.saveMs = Math.round(performance.now() - savedAt);
      const read = run([...python, join(import.meta.dir, "dense-facts.py"), path, file.path]);
      return { ok: read.ok, reader: read.ok ? read.output.trim() : read.error, savedBytes: file.bytes.byteLength };
    });
    memory.afterMb = await rendererMb(cdp);
  } finally {
    verdicts.push({ step: `${name}: measured`, pass: true, evidence: { ...evidence, times, rendererMemory: memory, notices: (await pane.notices().catch(() => [] as string[])).slice(-6) } });
    console.log(`TIMING ${name} ${JSON.stringify({ times, memory })}`);
    await pane.context.close();
  }
}

const names = ["paths-10000", "paths-25000", "paths-50000", "bookmarks-5000", "comments-2000", "text-200000"];
await runSteps(names, Object.fromEntries(names.map(name => [name, (browser: Browser) => dense(browser, name)])));
