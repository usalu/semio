import type { Browser, ConsoleMessage, Download } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { workerProfilePort, workerProfiles } from "./worker-phase-profile.ts";
import { clickUncovered, consoleVerdict, isPrefix, out, reload, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";
import { build, folder, oracle, photos } from "./wave3-fixtures.ts";

/** 🌊️ Sweep of the third feature wave, in English and German: remembered page and zoom, full-screen presentation with keys, photographs kept at full quality with a real preview, all images and page groups as ZIP, comparison, alternative text and accessibility, Arabic and Hebrew typing, certification levels, and hostile resource names.
 * Every verdict reads a saved file (pymupdf, pypdf, zipfile, openssl) or visible pixels. The reload checks need a build that stores documents in the browser.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [<flow>-<en|de> ...]` from the repo root.
 * @see ./wave3-oracle.py */
type Language = "en" | "de";
type Pane = Awaited<ReturnType<typeof session>>;
await build();
const at = (name: string) => join(folder, name);
const profilePort = workerProfilePort(process.env);
if (profilePort !== undefined && (process.argv.length < 3 || !process.argv.slice(2).every(name => /^compare-(?:en|de)$/u.test(name)))) throw new Error("Comparison profiling requires explicit compare-en or compare-de steps");
const authority = at("authority.pem");
const openssl = (path: string) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "batch2-oracle.py"), "signatures", path, authority], { stdout: "pipe", stderr: "pipe" }); return `${run.stdout}`.trim(); };
const locale = (language: Language) => language === "en" ? "en-US" as const : "de-DE" as const;
const verdict = (language: Language, step: string, pass: boolean, evidence: Record<string, unknown>) => verdicts.push({ step: `${language}: ${step}`, pass, evidence });
const pause = (pane: Pane, ms = 2000) => pane.page.waitForTimeout(ms);
const pageCanvas = (pane: Pane) => pane.page.locator(".semio-canvas-2d-host canvas").first();

/** 🎨️ Per page-marker colour its pixel count and CSS box on the page canvas (the canvas anywhere in the document, also in full screen). */
const marks = (pane: Pane) => pageCanvas(pane).evaluate(node => {
  const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
  const data = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
  const boxes = [0, 1, 2, 3].map(() => ({ count: 0, x0: 1e9, y0: 1e9, x1: -1 }));
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const i = (y * canvas.width + x) * 4, r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
    const found = r > 240 && g < 20 && b < 20 ? 0 : r < 20 && g > 185 && g < 225 && b < 20 ? 1 : r < 20 && g < 20 && b > 240 ? 2 : r > 240 && g < 20 && b > 240 ? 3 : -1;
    if (found < 0) continue;
    const box = boxes[found]!;
    box.count++; box.x0 = Math.min(box.x0, x); box.y0 = Math.min(box.y0, y); box.x1 = Math.max(box.x1, x + 1);
  }
  const scale = rect.width / canvas.width;
  return boxes.map(box => ({ count: box.count, left: rect.left + box.x0 * scale, top: rect.top + box.y0 * scale, width: (box.x1 - box.x0) * scale }));
});
/** 📄️ Waits until the marker of page `page` (1..4) is the only one on the canvas. */
async function onPage(pane: Pane, page: number, ms = 20_000) {
  let found = await marks(pane);
  const alone = () => found.every((box, index) => index === page - 1 ? box.count > 50 : box.count < 20);
  for (const deadline = Date.now() + ms; !alone() && Date.now() < deadline; found = await marks(pane)) await pause(pane, 300);
  return { ok: alone(), found };
}

const click = async (pane: Pane, key: string) => { await (await uiControl(pane.page, key)).click(); await pause(pane, 1500); };
const fill = async (pane: Pane, key: string, value: string) => { const input = await uiControl(pane.page, key); await input.fill(value); await input.press("Tab"); await pause(pane, 2000); };

async function open(pane: Pane, path: string) {
  const result = await pane.open(path);
  if (!result.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(`open failed: ${result.notice}`);
  await pause(pane, 4000);
}
const fit = async (pane: Pane) => { await click(pane, "pdf-view-fit-page"); await pause(pane, 1500); };

async function saved(pane: Pane, name: string, check: string, ...args: string[]) {
  const file = await pane.save(name, 180_000).catch(error => ({ path: "", bytes: new Uint8Array(), error: String(error).slice(0, 200) }));
  return { ...(file.bytes.byteLength > 0 ? oracle(check, file.path, ...args) : { ok: false, output: "error" in file ? file.error : "empty download" }), path: file.path, bytes: file.bytes };
}

async function downloadOf(pane: Pane, work: () => Promise<unknown>, ms = 90_000): Promise<{ download: Download; path: string } | null> {
  const [download] = await Promise.all([pane.page.waitForEvent("download", { timeout: ms }).catch(() => null), work()]);
  if (!download) return null;
  const path = join(out, download.suggestedFilename());
  await download.saveAs(path);
  return { download, path };
}

/** 🪟️ Shows a window that is not in the default layout: by its tab if it is open, else by dragging its template from the display panel's Windows tab onto the page. */
async function openWindow(pane: Pane, kind: string, name: string) {
  const findInstances = async () => pane.page.locator('[data-slot="mode-dock-tab"][data-window-id]').evaluateAll((nodes, windowKind) => nodes.map(node => node.getAttribute("data-window-id")!).filter(id => id === windowKind || (id.startsWith(windowKind + "-") && /^\d+$/.test(id.slice(windowKind.length + 1)))), kind);
  let instance = (await findInstances())[0];
  if (!instance) {
    const listed = pane.page.getByRole("treeitem", { name, exact: true });
    await pane.page.getByRole("button", { name: /^(Display|Anzeige)$/u }).first().click();
    await pane.page.waitForTimeout(1500);
    if (await listed.count() === 0) await clickUncovered(pane.page, '[id="framework.display.windows"]');
    await pane.page.waitForTimeout(1500);
    await pane.shot(`windows-panel-${kind}`);
    const node = pane.page.getByRole("treeitem", { name, exact: true }).first();
    if (await node.getAttribute("aria-expanded").catch(() => null) === "false") await node.click();
    const template = pane.page.getByRole("treeitem", { name, exact: true }).last();
    if (!await template.waitFor({ state: "visible", timeout: 12_000 }).then(() => true, () => false)) {
      const inventory = await pane.page.evaluate(() => ({
        language: document.documentElement.lang,
        tabs: [...document.querySelectorAll('[role="tab"]')].slice(0, 40).map(tab => ({ id: tab.id, name: tab.textContent?.trim().slice(0, 100) })),
        trees: [...document.querySelectorAll('[role="tree"]')].slice(0, 12).map(tree => ({
          label: tree.getAttribute("aria-label"),
          rows: [...tree.querySelectorAll('[role="treeitem"]')].slice(0, 60).map(row => ({
            id: row.id, name: (row.getAttribute("aria-label") ?? row.textContent)?.trim().slice(0, 100),
            expanded: row.getAttribute("aria-expanded"), mounted: row.getClientRects().length > 0,
          })),
        })),
      }));
      await Bun.write(join(out, `display-${kind}-${inventory.language}.json`), JSON.stringify(inventory, null, 2));
      throw new Error(`Window template did not become visible: ${name}`);
    }
    const capture = async (phase: string) => {
      const state = await pane.page.evaluate(({ kind, name }) => {
        const box = (node: Element) => { const r = node.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; };
        return {
          language: document.documentElement.lang,
          rows: [...document.querySelectorAll('[role="treeitem"]')].filter(row => (row.getAttribute("aria-label") ?? row.textContent)?.trim() === name || row.getAttribute("data-drag-payload")?.includes(kind)).map(row => ({ id: row.id, name: (row.getAttribute("aria-label") ?? row.textContent)?.trim().slice(0, 100), expanded: row.getAttribute("aria-expanded"), draggable: row.getAttribute("draggable"), mime: row.getAttribute("data-drag-mime"), payload: row.getAttribute("data-drag-payload"), box: box(row), handles: [...row.querySelectorAll('[data-slot="drag-handle"]')].map(handle => ({ role: handle.getAttribute("data-drag-role"), box: box(handle) })) })),
          tabs: [...document.querySelectorAll('[role="tab"]')].map(tab => ({ id: tab.id, name: tab.textContent?.trim().slice(0, 100), selected: tab.getAttribute("aria-selected") })),
          modes: [...document.querySelectorAll('[data-slot="mode-body"]')].map(box),
          windows: [...document.querySelectorAll('[id]')].filter(node => (node.id === kind || node.id.startsWith(kind + "-"))).map(node => ({ id: node.id, box: box(node), text: node.textContent?.trim().slice(0, 160) })),
        };
      }, { kind, name });
      await Bun.write(join(out, "window-drag-" + kind + "-" + state.language + "-" + phase + ".json"), JSON.stringify(state, null, 2));
    };
    await capture("before");
    try {
      const candidates = pane.page.locator('[role="treeitem"][data-drag-mime="application/x-compose-window-template"][data-drag-payload]');
      const matches = [];
      for (let index = 0; index < await candidates.count(); index++) {
        const candidate = candidates.nth(index);
        const payload = await candidate.getAttribute("data-drag-payload");
        if (payload && JSON.parse(payload).windowKindId === kind) matches.push(candidate);
      }
      if (matches.length !== 1) throw new Error("Expected exactly one window template payload for " + kind + ", found " + matches.length);
      const handle = matches[0]!.locator('[data-slot="drag-handle"][data-drag-role="transfer"]').first();
      await handle.waitFor({ state: "visible", timeout: 12_000 });
      const source = await handle.boundingBox();
      const target = await pageCanvas(pane).boundingBox();
      if (!source || !target) throw new Error("Window template grip or mode canvas has no geometry");
      await pane.page.mouse.move(source.x + source.width / 2, source.y + source.height / 2);
      await pane.page.mouse.down();
      try { await pane.page.mouse.move(target.x + target.width / 2, target.y + target.height / 2, { steps: 24 }); }
      finally { await pane.page.mouse.up(); }
      await pane.page.waitForFunction(windowKind => [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-window-id]')].some(node => { const id = node.getAttribute("data-window-id") ?? ""; return id === windowKind || (id.startsWith(windowKind + "-") && /^\d+$/.test(id.slice(windowKind.length + 1))); }), kind, { timeout: 15_000 });
      instance = (await findInstances())[0];
    } finally {
      await capture("after");
      await pane.shot("window-drag-" + kind + "-after");
    }
  }
  if (!instance) throw new Error("Window instance not found for " + kind);
  await pane.showTab(instance);
  await pane.page.locator('[id="' + instance + '"]').first().waitFor({ state: "visible", timeout: 15_000 });
  await pause(pane);
  return instance;
}

async function withPane(browser: Browser, language: Language, step: string, work: (pane: Pane) => Promise<void>, allowed?: RegExp) {
  const pane = await session(browser, locale(language), `${step}-${language}`);
  try {
    await work(pane);
    await pane.shot(`${language}-${step}`);
    consoleVerdict(`${language} ${step}`, pane, allowed ?? (step === "typing" ? /no-arabic-font|completion-unconfirmed/u : undefined));
  } finally { await pane.context.close(); }
}

const memory = (browser: Browser, language: Language) => withPane(browser, language, "memory", async pane => {
  const shownView = () => pane.page.evaluate(() => ["pdf-view-page-count", "pdf-view-zoom-level"].map(key => (document.querySelector(`[data-ui-node-key="${key}"]`)?.textContent ?? "").trim()).join(" | "));
  const until = async (wanted: string) => { let now = await shownView(); for (const deadline = Date.now() + 30_000; now !== wanted && Date.now() < deadline; now = await shownView()) await pause(pane, 500); return now; };
  await open(pane, at("pages.pdf"));
  await click(pane, "pdf-view-next");
  await click(pane, "pdf-view-next");
  await click(pane, "pdf-view-zoom-in");
  await pause(pane, 3000);
  const left = await shownView();
  await pause(pane, 5000);
  await open(pane, at("persist-b.pdf"));
  await open(pane, at("pages.pdf"));
  const again = await until(left);
  await pane.shot(`${language}-memory-reopened`);
  verdict(language, "opening a document again returns to its page and zoom", left.startsWith("3 ") && again === left, { left, again });
  await reload(pane.page);
  const reloaded = await until(left);
  verdict(language, "page and zoom survive a reload", reloaded === left, { left, reloaded });
});

const present = (browser: Browser, language: Language) => withPane(browser, language, "fullscreen", async pane => {
  await open(pane, at("pages.pdf"));
  await click(pane, "pdf-view-presentation");
  const full = () => pane.page.evaluate(() => document.fullscreenElement !== null);
  for (const deadline = Date.now() + 10_000; !await full() && Date.now() < deadline;) await pause(pane, 200);
  const entered = await full();
  const covers = await pane.page.evaluate(() => { const element = document.fullscreenElement; return element ? element.getBoundingClientRect().width >= window.innerWidth - 2 && element.getBoundingClientRect().height >= window.innerHeight - 2 : false; });
  const steps: [string, number][] = [["ArrowRight", 2], [" ", 3], ["PageDown", 4], ["ArrowLeft", 3], ["Shift+ ", 2], ["PageUp", 1]];
  const walked: Record<string, boolean> = {};
  for (const [key, page] of steps) {
    await pane.page.keyboard.press(key);
    walked[`${key}->${page}`] = (await onPage(pane, page)).ok;
  }
  await pane.shot(`${language}-fullscreen`);
  await pane.page.keyboard.press("Escape");
  await pause(pane, 3000);
  const after = await full();
  const off = await (await uiControl(pane.page, "pdf-view-presentation")).getAttribute("aria-pressed");
  verdict(language, "presentation fills the screen, arrows, space and page keys step, Escape leaves", entered && covers && Object.values(walked).every(Boolean) && !after && off === "false", { entered, covers, walked, stillFull: after, toggle: off });
});

/** 🔬️ Median colour class of the four quadrants of the box placed 150..450 by 342..642 points from the top left. */
async function quadrants(pane: Pane) {
  const red = (await marks(pane))[0]!;
  if (red.count < 50) return null;
  const zoom = red.width / 80;
  const points = [[225, 417], [375, 417], [225, 567], [375, 567]].map(([x, y]) => ({ x: red.left + (x! - 40) * zoom, y: red.top + (y! - 40) * zoom }));
  return pageCanvas(pane).evaluate((node, points) => {
    const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect(), context = canvas.getContext("2d")!;
    return points.map(point => {
      const data = context.getImageData(Math.round((point.x - rect.left) * canvas.width / rect.width) - 6, Math.round((point.y - rect.top) * canvas.height / rect.height) - 6, 13, 13).data;
      const sum = [0, 0, 0];
      for (let i = 0; i < data.length; i += 4) for (let channel = 0; channel < 3; channel++) sum[channel]! += data[i + channel]!;
      const [r, g, b] = sum.map(value => value / (data.length / 4)) as [number, number, number];
      if (Math.max(r, g, b) - Math.min(r, g, b) < 50) return r > 235 && g > 235 && b > 235 ? "white" : "grey";
      return r > 150 && g > 150 && b < 130 ? "yellow" : r >= g && r >= b ? "red" : g >= b ? "green" : "blue";
    });
  }, points);
}

const upright = ["red", "green", "blue", "yellow"];
const PHOTOS = [
  { name: "jpeg of 7 MB", file: photos.large, seen: upright },
  { name: "CMYK jpeg", file: photos.cmyk, seen: upright },
  { name: "jpeg with EXIF rotation", file: photos.exif, seen: ["blue", "red", "yellow", "green"] },
  { name: "20 megapixel png", file: photos.huge, seen: upright },
  { name: "transparent png", file: photos.alpha, seen: ["red", "white", "blue", "white"] },
];

const photographs = (index: number) => (browser: Browser, language: Language) => withPane(browser, language, `photo-${index}`, async pane => {
  const { name, file, seen } = PHOTOS[index]!;
  await open(pane, at("pages.pdf"));
  await fit(pane);
  const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), pane.act("insert-image", { page: "1", x: "150", y: "150", width: "300", height: "300" })]);
  const started = Date.now();
  await chooser.setFiles(file);
  let shown = await quadrants(pane);
  for (const deadline = Date.now() + 90_000; JSON.stringify(shown) !== JSON.stringify(seen) && Date.now() < deadline; shown = await quadrants(pane)) await pause(pane, 500);
  const previewMs = Date.now() - started;
  await pane.shot(`${language}-photo-${index}`);
  verdict(language, `${name}: the page shows the picture itself, not a grey box`, JSON.stringify(shown) === JSON.stringify(seen), { expected: seen, shown, previewMs, notices: await pane.notices() });
  const inserted = await saved(pane, `${language}-photo-${index}.pdf`, "image", file, "1");
  verdict(language, `${name}: the saved file holds the picture unchanged`, inserted.ok, { reader: inserted.output });
  await pane.press("undo");
  await pause(pane, 5000);
  const undone = await saved(pane, `${language}-photo-${index}-undone.pdf`, "image", file, "0");
  await pane.press("redo");
  await pause(pane, 5000);
  const redone = await saved(pane, `${language}-photo-${index}-redone.pdf`, "image", file, "1");
  verdict(language, `${name}: undo removes it and redo brings it back`, undone.ok && redone.ok, { undone: undone.output, redone: redone.output });
  await pause(pane, 5000);
  await reload(pane.page);
  await fit(pane);
  let again = await quadrants(pane);
  for (const deadline = Date.now() + 60_000; JSON.stringify(again) !== JSON.stringify(seen) && Date.now() < deadline; again = await quadrants(pane)) await pause(pane, 500);
  const kept = await saved(pane, `${language}-photo-${index}-reloaded.pdf`, "image", file, "1");
  verdict(language, `${name}: still there, unchanged, after a reload`, JSON.stringify(again) === JSON.stringify(seen) && kept.ok, { again, reader: kept.output });
});

const extract = (browser: Browser, language: Language) => withPane(browser, language, "extract", async pane => {
  await open(pane, at("pictures.pdf"));
  await pane.showTab("pdf.object");
  if (!await reveal(pane.page, "pdf.object", '[id$="/pdf-export-images"], [data-ui-node-key="pdf-export-images"]')) throw new Error("no button extracts all images");
  const images = await downloadOf(pane, () => click(pane, "pdf-export-images"));
  const imagesRead = images ? oracle("zip-images", images.path, photos.quadrants, photos.second) : { ok: false, output: "no download" };
  verdict(language, "all images arrive as one ZIP with the original bytes", images?.download.suggestedFilename() === (language === "en" ? "images.zip" : "bilder.zip") && imagesRead.ok, { name: images?.download.suggestedFilename(), reader: imagesRead.output });
  const pages = await downloadOf(pane, () => pane.act("extract-pages", { extra: "1;2-3" }));
  const pagesRead = pages ? oracle("zip-pages", pages.path, "1", "2") : { ok: false, output: "no download" };
  verdict(language, "two page groups arrive as one ZIP of two readable PDFs", pages?.download.suggestedFilename() === "pages.zip" && pagesRead.ok, { name: pages?.download.suggestedFilename(), reader: pagesRead.output });
  const one = await downloadOf(pane, () => pane.act("extract-pages", { extra: "2" }));
  const oneRead = one ? oracle("text", one.path, "1", "Picture page 2") : { ok: false, output: "no download" };
  verdict(language, "one page group arrives as a PDF", (one?.download.suggestedFilename().endsWith(".pdf") ?? false) && oneRead.ok, { name: one?.download.suggestedFilename(), reader: oneRead.output });
});

const compared = {
  en: { changed: "Text changed", added: "Page added", same: "The text of both documents is the same.", pending: "Comparing…", window: "Compare" },
  de: { changed: "Text geändert", added: "Seite hinzugefügt", same: "Der Text beider Dokumente ist gleich.", pending: "Vergleich läuft…", window: "Vergleich" },
};

const compare = (browser: Browser, language: Language) => withPane(browser, language, "compare", async pane => {
  const words = compared[language];
  await open(pane, at("later.pdf"));
  const instance = await openWindow(pane, "pdf.compare", words.window);
  const panel = pane.page.locator('[id="' + instance + '"]').first();
  const choose = async (file: string, finished: string) => {
    const watcher = process.env.PDF_EXPECT_COMPARE_STATUS === "1" ? await panel.evaluateHandle(node => {
      const observed: { text: string; live: string | null; role: string | null; count: number; visible: boolean; tree: boolean; idleMessage: boolean }[] = [];
      const selector = '[data-ui-node-key="pdf-compare-status"]';
      const absentAtStart = node.querySelectorAll(selector).length === 0;
      const tree = node.querySelector('[data-ui-node-key="pdf-compare"], [id$="/pdf-compare"]');
      const record = () => {
        const statuses = node.querySelectorAll(selector);
        const status = statuses[0];
        if (status && observed.length < 16) {
          const visible = status.getClientRects().length > 0 && getComputedStyle(status).visibility === "visible" && !status.closest('[aria-hidden="true"]');
          const idleMessage = [...node.querySelectorAll('[data-ui-node-key="pdf-compare-empty"], [data-ui-node-key="pdf-compare-stale"], [id$="/pdf-compare-empty"], [id$="/pdf-compare-stale"]')]
            .some(row => row.getClientRects().length > 0 && getComputedStyle(row).visibility === "visible" && !row.closest('[aria-hidden="true"]'));
          const value = { text: status.textContent?.trim().slice(0, 250) ?? "", live: status.getAttribute("aria-live"), role: status.getAttribute("role"), count: statuses.length, visible, tree: tree !== null && node.contains(tree), idleMessage };
          if (JSON.stringify(value) !== JSON.stringify(observed.at(-1))) observed.push(value);
        }
      };
      const observer = new MutationObserver(record);
      observer.observe(node, { childList: true, subtree: true, attributes: true, characterData: true });
      record();
      return { observer, observed, absentAtStart };
    }) : undefined;
    const before = await panel.evaluate(node => node.textContent ?? "");
    const onset = Date.now();
    const events: { ms: number; event: string }[] = [];
    const observe = (message: ConsoleMessage) => { if (events.length < 500) events.push({ ms: Date.now() - onset, event: message.type() + ": " + message.text().slice(0, 500) }); };
    pane.page.on("console", observe);
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), click(pane, "pdf-compare-pick")]);
    events.push({ ms: Date.now() - onset, event: "chooser callback settled" });
    await chooser.setFiles(at(file));
    events.push({ ms: Date.now() - onset, event: "file selection sent" });
    const samples: { ms: number; text: string; notices: string[] }[] = [];
    const started = Date.now();
    let last = "";
    while (Date.now() - started < (profilePort === undefined ? 60_000 : 90_000)) {
      last = await panel.evaluate(node => node.textContent ?? "");
      const notices = await pane.notices();
      const sample = { ms: Date.now() - started, text: last.slice(0, 1000), notices: notices.slice(-12) };
      const previous = samples.at(-1);
      if (samples.length < 256 && (previous?.text !== sample.text || JSON.stringify(previous.notices) !== JSON.stringify(sample.notices))) samples.push(sample);
      if (last !== before && last.includes(finished)) break;
      await pause(pane, 500);
    }
    pane.page.off("console", observe);
    events.push({ ms: Date.now() - onset, event: "panel observation ended" });
    if (watcher) {
      const { observed, absentAtStart } = await watcher.evaluate(result => { result.observer.disconnect(); return { observed: result.observed, absentAtStart: result.absentAtStart }; });
      await watcher.dispose();
      const retired = await panel.locator('[data-ui-node-key="pdf-compare-status"]').waitFor({ state: "detached", timeout: 10_000 }).then(() => true, () => false);
      verdict(language, "comparison announces bounded work and retires its status", absentAtStart && observed.some(value => value.text === words.pending && value.visible && (value.live === "polite" || value.role === "status")) && observed.every(value => value.count === 1 && !value.idleMessage) && retired, { file, observed, absentAtStart, retired });
    }
    await Bun.write(join(out, language + "-compare-picker-" + file + ".json"), JSON.stringify({ samples, events }, null, 2));
    return last;
  };
  const checkpoint = profilePort === undefined ? undefined : await workerProfiles(profilePort);
  try {
    const report = await choose("earlier.pdf", words.changed);
    if (checkpoint) await checkpoint("changed");
    await pane.shot(`${language}-compare-report`);
    const independent = oracle("compare", at("earlier.pdf"), at("later.pdf"));
    verdict(language, "comparison names the changed word and the added page, as difflib does", report.includes(words.changed) && report.includes("brown") && report.includes("red") && report.includes(words.added) && independent.output.includes("brown"), { report: report.slice(0, 500), difflib: independent.output });
    const before = JSON.stringify(await pane.canvasHash());
    await click(pane, "pdf-compare-change-0");
    await pause(pane, 3000);
    verdict(language, "activating a difference highlights it on the page", JSON.stringify(await pane.canvasHash()) !== before, {});
    const identical = await choose("later.pdf", words.same);
    verdict(language, "comparing a document with itself reports no difference", identical.includes(words.same), { report: identical.slice(0, 300) });
  } finally {
    if (checkpoint) await checkpoint("identical", join(out, `${language}-compare-profiles.json`));
  }
});

const findings = {
  en: { window: "Accessibility", title: "The document has no title.", language: "The document names no language.", figures: "Figures without alternative text: 1", fine: "No problems found by these checks." },
  de: { window: "Barrierefreiheit", title: "Das Dokument hat keinen Titel.", language: "Das Dokument nennt keine Sprache.", figures: "Abbildungen ohne Alternativtext: 1", fine: "Diese Prüfungen haben keine Probleme gefunden." },
};

const accessibility = (browser: Browser, language: Language) => withPane(browser, language, "accessibility", async pane => {
  const words = findings[language];
  await open(pane, at("tagged.pdf"));
  let instance = await openWindow(pane, "pdf.accessibility", words.window);
  let panel = pane.page.locator('[id="' + instance + '"]').first();
  const text = () => panel.evaluate(node => node.textContent ?? "");
  const first = await text();
  verdict(language, "the check names the missing title, language and alternative text", [words.title, words.language, words.figures].every(line => first.includes(line)), { panel: first.slice(0, 500) });
  const alternative = language === "en" ? "A blue square" : "Ein blaues Quadrat";
  await fill(pane, "pdf-accessibility-title", "Accessible");
  await fill(pane, "pdf-accessibility-language", locale(language));
  await reveal(pane.page, instance, '[data-ui-node-key="pdf-accessibility-figure-0-alternative"], [id$="/pdf-accessibility-figure-0-alternative"]');
  await fill(pane, "pdf-accessibility-figure-0-alternative", alternative);
  const fixed = await text();
  const file = await saved(pane, `${language}-accessible.pdf`, "accessible", "Accessible", locale(language), alternative);
  verdict(language, "title, language and alternative text are in the saved file and the findings are gone", file.ok && fixed.includes(words.fine), { reader: file.output, panel: fixed.slice(0, 500) });
  if (!file.path) return;
  await open(pane, file.path);
  instance = await openWindow(pane, "pdf.accessibility", words.window);
  panel = pane.page.locator('[id="' + instance + '"]').first();
  const reopened = await text();
  const value = await (await uiControl(pane.page, "pdf-accessibility-figure-0-alternative")).inputValue().catch(() => "");
  verdict(language, "the alternative text is still there after reopening the saved file", reopened.includes(words.fine) && value === alternative, { value, panel: reopened.slice(0, 300) });
});

const typing = (browser: Browser, language: Language) => withPane(browser, language, "typing", async pane => {
  for (const [script, text] of [["Hebrew", "שלום עולם"], ["Arabic", "مرحبا بالعالم"]] as const) {
    await open(pane, at("pages.pdf"));
    await fit(pane);
    const before = JSON.stringify(await pane.canvasHash());
    await pane.showTab("pdf.object");
    await pane.insertText(text, "1");
    await pause(pane, 3000);
    const painted = JSON.stringify(await pane.canvasHash()) !== before;
    await pane.shot(`${language}-typing-${script}`);
    const file = await saved(pane, `${language}-typed-${script}.pdf`, "typed", text);
    const notices = await pane.notices();
    const refused = script === "Arabic" && notices.some(line => line.startsWith("stdio.pdf.no-arabic-font|"));
    verdict(language, `${script} text is painted and both readers find it in the saved file${script === "Arabic" ? ", or the editor says it has no Arabic font" : ""}`, painted && file.ok || refused, { painted, refused, reader: file.output.slice(-200), notices });
  }
});

/** 🏅️ What a certification level allows: the edit, the level, and whether the signature panel may still read "allowed". */
const EDITS = {
  text: (pane: Pane) => pane.insertText("Certified edit", "1"),
  field: (pane: Pane) => pane.act("fill-form-field", { object: "note", text: "filled" }),
  comment: (pane: Pane) => pane.act("create-annotation", { page: "1", object: "note", text: "A comment", x: "220", y: "120", width: "24", height: "24", red: "1", green: "0.8", blue: "0" }),
};
const CASES = [[1, "field", false], [1, "comment", false], [2, "field", true], [2, "comment", false], [2, "text", false], [3, "field", true], [3, "comment", true], [3, "text", false]] as const;

const certification = (level: number, edit: keyof typeof EDITS, allowed: boolean) => (browser: Browser, language: Language) => withPane(browser, language, `certified-${level}-${edit}`, async pane => {
  const path = at(`certified-${level}.pdf`);
  await open(pane, path);
  await pane.showTab("pdf.object");
  await EDITS[edit](pane);
  await pause(pane, 4000);
  const file = await pane.save(`${language}-certified-${level}-${edit}.pdf`, 60_000).then(saved => saved, () => undefined);
  const original = new Uint8Array(await Bun.file(path).arrayBuffer());
  const appended = file !== undefined && isPrefix(original, file.bytes);
  const signature = file ? openssl(file.path) : "no download";
  const notices = (await pane.notices()).slice(-4);
  if (!allowed) {
    verdict(language, `level ${level}: ${edit} is not saved as an update of the certified file`, !appended, { appended, downloaded: file !== undefined, signature, notices });
    return;
  }
  let panel = "";
  if (file) {
    await open(pane, file.path);
    await pane.showTab("pdf.signatures");
    await pause(pane, 3000);
    panel = await pane.page.locator('[id="pdf.signatures"]').first().evaluate(node => node.textContent ?? "");
  }
  const read = file ? edit === "field" ? oracle("field", file.path, "note", "filled") : oracle("annotations", file.path, "Text", "1") : { ok: false, output: "no download" };
  const permitted = panel.includes(language === "en" ? "(allowed)" : "(zulässig)");
  verdict(language, `level ${level}: ${edit} is appended, the signature still verifies and the panel calls the change allowed`, appended && signature === "[true]" && read.ok && permitted, { appended, signature, reader: read.output, panel: panel.slice(0, 500), notices });
}, /certif|signature|signed|rewrite|file-save-failed/iu);

const hostile = (browser: Browser, language: Language) => withPane(browser, language, "hostile", async pane => {
  await open(pane, at("hostile.pdf"));
  const painted = (await marks(pane))[0]!.count > 50;
  await pane.showTab("pdf.object");
  await pane.insertText("Still alive", "1");
  const file = await saved(pane, `${language}-hostile.pdf`, "text", "1", "Still alive");
  verdict(language, "a file with the image name /#FF and a 200-byte soft mask name opens, paints, edits and saves", painted && file.ok && !pane.faults.some(fault => /pageerror|panicked|unreachable/u.test(fault)), { painted, reader: file.output, faults: pane.faults.slice(0, 6) });
});

const flows: Record<string, (browser: Browser, language: Language) => Promise<void>> = {
  hostile, memory, fullscreen: present, extract, typing,
  ...Object.fromEntries(PHOTOS.map((_, index) => [`photo${index}`, photographs(index)])),
  ...Object.fromEntries(CASES.map(([level, edit, allowed]) => [`certified${level}${edit}`, certification(level, edit, allowed)])),
  compare, accessibility,
};
const steps = Object.fromEntries((["en", "de"] as const).flatMap(language => Object.entries(flows).map(([name, flow]) => [`${name}-${language}`, (browser: Browser) => flow(browser, language)])));
await runSteps(Object.keys(steps), steps, profilePort === undefined ? [] : [`--remote-debugging-port=${profilePort}`]);
