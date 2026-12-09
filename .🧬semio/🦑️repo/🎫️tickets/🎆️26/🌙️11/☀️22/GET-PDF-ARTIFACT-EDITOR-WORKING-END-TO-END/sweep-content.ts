import { python } from "./command-python.ts";
import { fixtures, out, runSteps, session, verdicts, oracle, unfoldActionsRail, clickUncovered } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { join } from "node:path";

/** 🧪️ Sweep of the content and page actions of the PDF 1.7 editor through the real Actions rail, the Object pane and the canvas (port 6260); each action runs apply, undo, redo, then Save and the third-party oracle (`oracle-content.py`) and Open again.
 * usage: `PDF_JOURNEY_OUT=sweep-content bun sweep-content.ts [content-en content-de pages-en ...]` */

type Pane = Awaited<ReturnType<typeof session>>;
const content = join(fixtures, "content.pdf");
const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
const oracleContent = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "oracle-content.py"), ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: run.exitCode === 0, output: `${run.stdout.toString()}${run.stderr.toString()}`.slice(-3000) }; };

const hashOf = async (pane: Pane) => (await pane.canvasHash()).join(",");
async function until(pane: Pane, predicate: (body: string) => boolean, ms = 12_000) {
  for (const deadline = Date.now() + ms; Date.now() < deadline; await sleep(400)) if (predicate(await pane.text())) return true;
  return predicate(await pane.text());
}
async function untilHash(pane: Pane, predicate: (hash: string) => boolean, ms = 12_000) {
  let hash = await hashOf(pane);
  for (const deadline = Date.now() + ms; Date.now() < deadline && !predicate(hash); await sleep(500)) hash = await hashOf(pane);
  return { ok: predicate(hash), hash };
}
async function stableHash(pane: Pane) {
  let last = "";
  for (let attempt = 0; attempt < 12; attempt++) { const hash = await hashOf(pane); if (hash === last) return hash; last = hash; await sleep(700); }
  return last;
}
const textRows = (body: string) => body.split("\n").map(line => line.trim()).filter(line => /^(Text:|Image:|Bild:|Vector graphic$|Vektorgrafik$|Form:?|Formular:?|Annotation:?|Anmerkung:?)/u.test(line) && !line.endsWith("…"));
const fieldValues = (pane: Pane) => pane.page.evaluate(() => Object.fromEntries([...document.querySelectorAll('[id^="window:pdf.object/pdf-object"]')].filter(e => e.tagName === "INPUT").map(e => [e.id.replace("window:pdf.object/pdf-object-", ""), (e as HTMLInputElement).value])));
const pageCanvas = (pane: Pane) => pane.page.locator(".semio-canvas-2d-host canvas").first();

/** 📐️ Measures the first fixture page from the rendered white paper and maps its 612 by 792 PDF points to CSS pixels. */
function firstPaperBounds(node: Element) {
  const canvas = node as HTMLCanvasElement;
  const context = canvas.getContext("2d");
  const rect = canvas.getBoundingClientRect();
  if (!context || !canvas.width || !canvas.height || !rect.width || !rect.height) return null;
  const white = (data: Uint8ClampedArray, index: number) => data[index * 4]! >= 248 && data[index * 4 + 1]! >= 248 && data[index * 4 + 2]! >= 248 && data[index * 4 + 3]! === 255;
  const center = Math.floor(canvas.width / 2);
  const column = context.getImageData(center, 0, 1, canvas.height).data;
  const borderRun = Math.ceil(6 * canvas.height / rect.height);
  let start = -1, end = -1, run = 0;
  for (let y = 0; y < canvas.height; y++) {
    if (white(column, y) === (start < 0)) {
      if (++run < borderRun) continue;
      if (start >= 0) { end = y - run + 1; break; }
      start = y - run + 1;
    }
    run = 0;
  }
  if (start < 0 || end <= start) return null;
  const yRatio = rect.height / canvas.height;
  const xRatio = rect.width / canvas.width;
  const zoom = (end - start) * yRatio / 792;
  const row = context.getImageData(0, start + borderRun, canvas.width, 1).data;
  let leftPixel = center, rightPixel = center + 1;
  while (leftPixel > 0 && white(row, leftPixel - 1)) leftPixel--;
  while (rightPixel < canvas.width && white(row, rightPixel)) rightPixel++;
  const width = 612 * zoom;
  const left = leftPixel > 0 ? leftPixel * xRatio : rightPixel < canvas.width ? rightPixel * xRatio - width : (rect.width - width) / 2;
  return { left: rect.left + left, top: rect.top + start * yRatio, zoom };
}

/** 🖱️ Clicks the canvas at a PDF point on the first page (bottom-left origin points) and returns the object pane field values once an object is selected. */
async function selectAt(pane: Pane, x: number, y: number, accept: (fields: Record<string, string>) => boolean) {
  const canvas = pageCanvas(pane);
  const hit = async () => {
    const paper = await canvas.evaluate(firstPaperBounds);
    if (!paper) throw new Error("the first rendered PDF page has no measurable paper bounds");
    const point = { x: paper.left + x * paper.zoom, y: paper.top + (792 - y) * paper.zoom };
    return canvas.evaluate((canvas, point) => {
      const top = document.elementFromPoint(point.x, point.y);
      const rail = top?.closest('[data-slot="window-engagement-overlay"]:not([data-folded])');
      return { ...point, onCanvas: top === canvas, fold: rail?.querySelector('[id$=".engagement.toggle"]')?.id, obstruction: top?.closest("[id]")?.id ?? top?.tagName };
    }, point);
  };
  let target = await hit();
  if (!target.onCanvas && target.fold) {
    const toggle = pane.page.locator(`[id="${target.fold}"]`);
    await toggle.click();
    await pane.page.locator('[data-folded="true"]').filter({ has: toggle }).waitFor({ state: "visible", timeout: 5000 });
    target = await hit();
  }
  if (!target.onCanvas) throw new Error(`PDF point ${x},${y} is covered by ${target.obstruction ?? "the viewport edge"}`);
  await pane.page.evaluate(label => console.log(`[DEBUG] STEP ${label}`), `select ${x},${y} on canvas at ${target.x.toFixed(1)},${target.y.toFixed(1)}`);
  await pane.page.mouse.click(target.x, target.y);
  let fields = await fieldValues(pane);
  for (const deadline = Date.now() + 12_000; !accept(fields) && Date.now() < deadline; await sleep(400)) fields = await fieldValues(pane);
  await sleep(1500);
  await stableHash(pane);
  return fields;
}

/** 🔁️ One action with its undo/redo cycle: apply, observe (row predicate and canvas change), undo, observe, redo, observe. */
async function cycle(pane: Pane, name: string, id: string, args: Record<string, string>, expect: { applied?: (body: string) => boolean; reverted?: (body: string) => boolean; noCanvas?: boolean } = {}) {
  const evidence: Record<string, unknown> = { id, args };
  const before = (await untilHash(pane, () => false, 2500), await stableHash(pane));
  const run = await pane.act(id, args);
  evidence.notices = run.notices.filter(line => !/history|unsaved/iu.test(line)).slice(-2);
  const rowOk = expect.applied ? await until(pane, expect.applied) : true;
  const changed = expect.noCanvas === true ? { ok: true, hash: before } : await untilHash(pane, hash => hash !== before);
  evidence.rowOk = rowOk;
  evidence.canvasChanged = changed.ok;
  await pane.shot(`${name}-applied`);
  await pane.press("undo");
  const undoRows = await until(pane, expect.reverted ?? (() => true));
  const undone = expect.noCanvas === true ? { ok: true } : await untilHash(pane, hash => hash === before);
  evidence.undone = undoRows && undone.ok;
  await pane.shot(`${name}-undone`);
  evidence.undoRows = undoRows;
  evidence.undoCanvas = undone.ok;
  evidence.rowsAfterUndo = textRows(await pane.text());
  await pane.press("redo");
  const redoRows = expect.applied ? await until(pane, expect.applied) : true;
  const redone = expect.noCanvas === true ? { ok: true } : await untilHash(pane, hash => hash === changed.hash);
  evidence.redone = redoRows && redone.ok;
  const pass = rowOk && changed.ok && evidence.undone === true && evidence.redone === true;
  verdicts.push({ step: `${name}: apply, undo, redo`, pass, evidence });
  return pass;
}

/** 🚫️ An invalid input shows an announced, localized refusal notice and no console fault beyond the intended refusal. */
async function refusal(pane: Pane, name: string, id: string, args: Record<string, string>, pattern: RegExp) {
  const before = (await pane.notices()).length;
  const faultsBefore = pane.faults.length;
  const run = await pane.act(id, args);
  await sleep(1500);
  const fresh = (await pane.notices()).slice(before);
  const announced = await pane.page.evaluate(() => ((window as unknown as { __journeyAnnounced: { code: string; role: string | null; text: string }[] }).__journeyAnnounced).map(entry => `${entry.code}|${entry.role}|${entry.text}`));
  const hit = announced.find(line => pattern.test(line.split("|").slice(2).join("|")));
  verdicts.push({ step: `${name}: invalid input is refused with a localized alert`, pass: hit !== undefined && hit.split("|")[1] === "alert", evidence: { id, args, fresh, hit, newFaults: pane.faults.slice(faultsBefore), alerts: run.alerts.slice(0, 3) } });
}

/** 🧾️ Oracle verdict for a saved file, then Open again and compare the text-layer rows. */
async function saveAndReopen(pane: Pane, name: string, file: string, oracleArgs: string[], rowChecks: (rows: string[]) => boolean) {
  const rowsBefore = textRows(await pane.text());
  const saved = await pane.save(file).catch(error => ({ pressed: "failed", path: "", suggested: String(error).slice(0, 160), bytes: new Uint8Array() }));
  const checked = saved.bytes.byteLength > 0 ? oracleContent(...oracleArgs.map(arg => arg === "{pdf}" ? saved.path : arg)) : { ok: false, output: "no download" };
  verdicts.push({ step: `${name}: Save File output passes the third-party oracle`, pass: checked.ok, evidence: { bytes: saved.bytes.byteLength, suggested: saved.suggested, oracle: checked.output } });
  if (saved.bytes.byteLength === 0) return;
  const hashBefore = await hashOf(pane);
  const again = await pane.open(saved.path);
  await sleep(3000);
  const rowsAfter = textRows(await pane.text());
  const hashAfter = (await untilHash(pane, hash => hash.length > 0 && !hash.endsWith(":0"), 6000)).hash;
  await pane.shot(`${name}-reopened`);
  verdicts.push({ step: `${name}: reopen shows the saved changes`, pass: again.notice.startsWith("shell.documentTransfer.file-opened|") && rowChecks(rowsAfter) && JSON.stringify(rowsAfter) === JSON.stringify(rowsBefore), evidence: { notice: again.notice, rowsBefore, rowsAfter, canvasEqual: hashBefore === hashAfter } });
}

const faultsOutside = (pane: Pane) => pane.faults.filter(fault => !/^warning: input #\d+ [\w-]+ refused/u.test(fault));

async function contentRail(browser: Browser, language: "en" | "de") {
  const tag = language === "de" ? "de " : "";
  const rail = `${tag}content-rail`;
  const vector = language === "de" ? "Vektorgrafik" : "Vector graphic";
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", `content-${language}`);
  try {
    const opened = await pane.open(content);
    verdicts.push({ step: `${tag}content: open content.pdf`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: opened.notice } });
    await unfoldActionsRail(pane.page);
    await sleep(2500);
    const has = (needle: string) => (body: string) => textRows(body).some(row => row.includes(needle));
    const hasNot = (needle: string) => (body: string) => !textRows(body).some(row => row.includes(needle));
    await cycle(pane, `${tag}insert-text`, "insert-text", { page: "1", x: "300", y: "600", text: "Alpha Marker", height: "14" }, { applied: has("Alpha Marker"), reverted: hasNot("Alpha Marker") });
    await cycle(pane, `${tag}insert-rectangle`, "insert-rectangle", { page: "1", x: "300", y: "100", width: "100", height: "50", red: "0", green: "1", blue: "0" }, { applied: body => textRows(body).filter(row => row === vector).length === 3, reverted: body => textRows(body).filter(row => row === vector).length === 2 });
    await cycle(pane, `${tag}insert-line`, "insert-line", { page: "1", x: "50", y: "50", width: "200", height: "0", red: "1", green: "0", blue: "1" }, { applied: body => textRows(body).filter(row => row === vector).length === 4, reverted: body => textRows(body).filter(row => row === vector).length === 3 });
    await cycle(pane, `${tag}set-text`, "set-text", { page: "1", object: "p0:t0", text: "Rich Edited" }, { applied: has("Rich Edited"), reverted: has("Rich Fixture Helvetica") });
    await cycle(pane, `${tag}move`, "move", { page: "1", object: "p0:t1", x: "200", y: "400" });
    await cycle(pane, `${tag}resize`, "resize", { page: "1", object: "p0:v0", x: "72", y: "500", width: "300", height: "50" });
    await cycle(pane, `${tag}set-fill`, "set-fill", { page: "1", object: "p0:v0", red: "0", green: "1", blue: "1" });
    await cycle(pane, `${tag}set-stroke`, "set-stroke", { page: "1", object: "p0:v1", width: "5", red: "0", green: "0.5", blue: "0" });
    await cycle(pane, `${tag}set-font`, "set-font", { page: "1", object: "p0:t1", text: "Courier" });
    await cycle(pane, `${tag}set-font-size`, "set-font-size", { page: "1", object: "p0:t0", size: "30" });
    await cycle(pane, `${tag}set-image`, "set-image", { page: "1", object: "p0:i0", text: "255,0,0,0,255,0,0,0,255,255,255,0", width: "2", height: "2" });
    await cycle(pane, `${tag}delete`, "delete", { page: "1", object: "p0:v3" }, { applied: body => textRows(body).filter(row => row === vector).length === 3, reverted: body => textRows(body).filter(row => row === vector).length === 4 });
    await pane.shot(`${rail}-edited`);
    await saveAndReopen(pane, rail, language === "en" ? "content-rail.pdf" : "content-rail-de.pdf", ["rail", "{pdf}"], rows => rows.some(row => row.includes("Rich Edited")) && rows.some(row => row.includes("Alpha Marker")));
    verdicts.push({ step: `${rail}: no console faults`, pass: faultsOutside(pane).length === 0, evidence: { faults: faultsOutside(pane).slice(0, 8) } });
  } finally { await pane.context.close(); }
}

/** ⌨️ Keyboard history shortcut with focus released from any field. */
async function shortcut(pane: Pane, keys: string) {
  await pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await pane.page.keyboard.press(keys);
  await sleep(1500);
}

/** 🎛️ Commits one Object pane field (fill, Enter), then observes apply, undo (mod+z), redo (mod+shift+z) through the field value, text rows and canvas. */
async function inlineCycle(pane: Pane, name: string, key: string, value: string, observe: (fields: Record<string, string>, body: string) => boolean, observeBefore: (fields: Record<string, string>, body: string) => boolean) {
  const evidence: Record<string, unknown> = { key, value };
  await pane.page.evaluate(label => console.log(`[DEBUG] STEP ${label}`), `inline ${name}`);
  const before = await stableHash(pane);
  const input = pane.page.locator(`[id="window:pdf.object/pdf-object-${key}"]`).first();
  await input.fill(value);
  await input.press("Enter");
  const wait = async (predicate: (fields: Record<string, string>, body: string) => boolean) => { for (const deadline = Date.now() + 12_000; Date.now() < deadline; await sleep(400)) if (predicate(await fieldValues(pane), await pane.text())) return true; return false; };
  evidence.applied = await wait(observe);
  const changed = await untilHash(pane, hash => hash !== before);
  evidence.canvasChanged = changed.ok;
  await pane.page.evaluate(() => console.log("[DEBUG] STEP undo"));
  await shortcut(pane, "ControlOrMeta+z");
  evidence.undone = await wait(observeBefore);
  evidence.canvasReverted = (await untilHash(pane, hash => hash === before)).ok;
  await shortcut(pane, "ControlOrMeta+Shift+z");
  evidence.redone = await wait(observe);
  evidence.canvasRedone = (await untilHash(pane, hash => hash === changed.hash)).ok;
  const pass = evidence.applied === true && evidence.canvasChanged === true && evidence.undone === true && evidence.canvasReverted === true && evidence.redone === true && evidence.canvasRedone === true;
  verdicts.push({ step: `${name}: Object pane field, undo (mod+z), redo (mod+shift+z)`, pass, evidence });
}

async function contentInline(browser: Browser, language: "en" | "de") {
  const tag = language === "de" ? "de inline" : "inline";
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", `inline-${language}`);
  try {
    const opened = await pane.open(content);
    verdicts.push({ step: `${tag}: open content.pdf`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: opened.notice } });
    await sleep(3000);
    const num = (value: string | undefined) => Math.abs(Number(value ?? "NaN"));
    const kinds = { text: (f: Record<string, string>) => "text" in f && "font" in f, vector: (f: Record<string, string>) => "width" in f && "fill-red" in f && !("text" in f), image: (f: Record<string, string>) => "width" in f && !("fill-red" in f) };
    const select = async (name: string, id: string, kind: keyof typeof kinds) => {
      await pane.page.locator(`[id="window:pdf.text-layer/pdf-text-layer-${id}"]`).click();
      let fields = await fieldValues(pane);
      for (const deadline = Date.now() + 12_000; !kinds[kind](fields) && Date.now() < deadline; await sleep(200)) fields = await fieldValues(pane);
      verdicts.push({ step: `${tag}: text layer selects ${name}`, pass: kinds[kind](fields), evidence: { id, fields } });
      return fields;
    };
    await select("the Helvetica text", "p0-t0", "text");
    await inlineCycle(pane, `${tag} text`, "text", "Inline Title", (f, body) => f.text === "Inline Title" && body.includes("Text: Inline Title"), (f, body) => f.text === "Rich Fixture Helvetica" && body.includes("Text: Rich Fixture Helvetica"));
    await inlineCycle(pane, `${tag} font`, "font", "Times-Roman", f => f.font === "Times-Roman", f => f.font === "Helvetica");
    await inlineCycle(pane, `${tag} font size`, "size", "26", f => f.size === "26", f => f.size === "18");
    await inlineCycle(pane, `${tag} fill red`, "fill-red", "1", f => f["fill-red"] === "1", f => f["fill-red"] === "0");
    await inlineCycle(pane, `${tag} x`, "x", "150", f => f.x === "150", f => f.x === "72");
    await inlineCycle(pane, `${tag} y`, "y", "680", f => f.y === "680", f => f.y === "720");
    const vector = await select("the red rectangle", "p0-v0", "vector");
    verdicts.push({ step: `${tag}: vector fields listed`, pass: ["x", "y", "width", "height"].every(key => key in vector), evidence: { vector } });
    await inlineCycle(pane, `${tag} vector width`, "width", "150", f => num(f.width) === 150, f => num(f.width) === 200);
    await inlineCycle(pane, `${tag} vector height`, "height", "80", f => num(f.height) === 80, f => num(f.height) === 100);
    await inlineCycle(pane, `${tag} vector x`, "x", "90", f => num(f.x) === 90, f => num(f.x) === 72);
    await inlineCycle(pane, `${tag} vector y`, "y", "520", f => num(f.y) === 520, f => num(f.y) === 542);
    const fillKey = Object.keys(vector).find(key => /fill.*green/u.test(key)) ?? "fill-green";
    await inlineCycle(pane, `${tag} vector fill green`, fillKey, "1", f => f[fillKey] === "1", f => f[fillKey] === "0");
    const image = await select("the image", "p0-i0", "image");
    verdicts.push({ step: `${tag}: image fields listed`, pass: ["x", "y", "width", "height"].every(key => key in image), evidence: { image } });
    await inlineCycle(pane, `${tag} image width`, "width", "100", f => num(f.width) === 100, f => num(f.width) === 80);
    await inlineCycle(pane, `${tag} image height`, "height", "60", f => num(f.height) === 60, f => num(f.height) === 80);
    await select("the blue line", "p0-v1", "vector");
    const lineCount = (body: string) => textRows(body).filter(row => row === (language === "de" ? "Vektorgrafik" : "Vector graphic")).length;
    const before = await stableHash(pane);
    await pane.page.locator('[id="window:pdf.object/pdf-object-delete"]').click();
    const gone = await until(pane, body => lineCount(body) === 1);
    const deletedHash = await untilHash(pane, hash => hash !== before);
    await shortcut(pane, "ControlOrMeta+z");
    const back = await until(pane, body => lineCount(body) === 2);
    await shortcut(pane, "ControlOrMeta+Shift+z");
    const again = await until(pane, body => lineCount(body) === 1);
    verdicts.push({ step: `${tag} delete: Object pane Delete button, undo, redo`, pass: gone && deletedHash.ok && back && again, evidence: { gone, canvasChanged: deletedHash.ok, back, again } });
    await saveAndReopen(pane, tag, language === "de" ? "inline-de.pdf" : "inline.pdf", ["inline", "{pdf}"], rows => rows.some(row => row.includes("Inline Title")));
    verdicts.push({ step: `${tag}: no console faults`, pass: faultsOutside(pane).length === 0, evidence: { faults: faultsOutside(pane).slice(0, 8) } });
  } finally { await pane.context.close(); }
}

const twoPages = join(import.meta.dir, "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
type Ctx = { body: string; fields: Record<string, string> };
const pageFields = (pane: Pane) => pane.page.evaluate(() => Object.fromEntries([...document.querySelectorAll('[id^="window:pdf.object/pdf-page-"]')].filter(e => e.tagName === "INPUT").map(e => [e.id.replace("window:pdf.object/pdf-page-", ""), (e as HTMLInputElement).value])));
const ctxOf = async (pane: Pane): Promise<Ctx> => ({ body: await pane.text(), fields: await pageFields(pane) });
async function untilCtx(pane: Pane, predicate: (ctx: Ctx) => boolean, ms = 12_000) {
  for (const deadline = Date.now() + ms; Date.now() < deadline; await sleep(400)) if (predicate(await ctxOf(pane))) return true;
  return predicate(await ctxOf(pane));
}
const pagesLabel = (language: string, number: number, total: number) => `${language === "de" ? "Seite" : "Page"} ${number} / ${total}`;

/** 🔁️ One action with its undo and redo (rail), observed through the page fields, the text-layer rows and, when asked, the canvas hash. */
async function pcycle(pane: Pane, name: string, id: string, args: Record<string, string>, applied: (ctx: Ctx) => boolean, reverted: (ctx: Ctx) => boolean, canvas = true, wait = 12_000) {
  const evidence: Record<string, unknown> = { id, args };
  const before = canvas ? await stableHash(pane) : "";
  const run = await pane.act(id, args);
  evidence.alerts = run.alerts.filter(line => /could not|existiert nicht|does not exist/iu.test(line)).slice(0, 2);
  evidence.applied = await untilCtx(pane, applied, wait);
  const changed = canvas ? await untilHash(pane, hash => hash !== before) : undefined;
  if (changed) evidence.canvasChanged = changed.ok;
  await pane.press("undo");
  evidence.undone = await untilCtx(pane, reverted, wait);
  if (canvas) evidence.canvasReverted = (await untilHash(pane, hash => hash === before)).ok;
  await pane.press("redo");
  evidence.redone = await untilCtx(pane, applied, wait);
  if (changed) evidence.canvasRedone = (await untilHash(pane, hash => hash === changed.hash)).ok;
  evidence.fields = (await ctxOf(pane)).fields;
  const required = canvas ? ["applied", "undone", "redone", "canvasChanged", "canvasReverted", "canvasRedone"] : ["applied", "undone", "redone"];
  const pass = required.every(key => evidence[key] === true);
  verdicts.push({ step: `${name}: apply, undo, redo`, pass, evidence });
  await sleep(800);
  return pass;
}

/** 📑️ Checks each retained page order through both readers while preserving the UI and canvas observations. */
async function structureCycle(pane: Pane, name: string, lang: "en" | "de", id: string, args: Record<string, string>, applied: string, reverted: string, canvas: boolean, wait = 12_000) {
  const before = canvas ? await stableHash(pane) : "";
  const evidence: Record<string, unknown> = { id, args };
  const observe = async (label: string, expected: string) => {
    const kinds = expected.split(","), first = kinds[0] === "rich" ? "Rich Fixture Helvetica" : "Page two body";
    const visible = await untilCtx(pane, ctx => ctx.body.includes(pagesLabel(lang, kinds.length, kinds.length)) && textRows(ctx.body).some(row => row.includes(first)), wait);
    const saved = await pane.save(`${name}-${label}.pdf`);
    const reader = oracleContent("structure-stage", saved.path, expected);
    evidence[label] = { visible, reader: reader.output, ok: visible && reader.ok };
    return visible && reader.ok;
  };
  const run = await pane.act(id, args);
  evidence.alerts = run.alerts.filter(line => /could not|existiert nicht|does not exist/iu.test(line)).slice(0, 2);
  const changed = canvas ? await untilHash(pane, hash => hash !== before) : undefined;
  if (changed) evidence.canvasChanged = changed.ok;
  const appliedOk = await observe("applied", applied);
  await pane.press("undo");
  if (canvas) evidence.canvasReverted = (await untilHash(pane, hash => hash === before)).ok;
  const undoneOk = await observe("undone", reverted);
  await pane.press("redo");
  if (changed) evidence.canvasRedone = (await untilHash(pane, hash => hash === changed.hash)).ok;
  const redoneOk = await observe("redone", applied);
  const pass = appliedOk && undoneOk && redoneOk && (!canvas || evidence.canvasChanged === true && evidence.canvasReverted === true && evidence.canvasRedone === true);
  verdicts.push({ step: `${name}: apply, undo, redo`, pass, evidence });
  await sleep(800);
  return pass;
}

async function pagesStructure(browser: Browser, lang: "en" | "de") {
  const pane = await session(browser, lang === "de" ? "de-DE" : "en-US", `structure-${lang}`);
  const tag = `structure-${lang}`;
  try {
    const opened = await pane.open(content);
    verdicts.push({ step: `${tag}: open content.pdf`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: opened.notice } });
    await unfoldActionsRail(pane.page);
    await sleep(2500);
    const rows = (n: number) => (ctx: Ctx) => ctx.body.includes(pagesLabel(lang, n, n));
    const two = rows(2), three = rows(3);
    await pcycle(pane, `${tag} insert-page`, "insert-page", { page: "2", width: "300", height: "400" }, ctx => three(ctx) && !two(ctx), ctx => two(ctx) && !three(ctx), true);
    await pcycle(pane, `${tag} remove-page`, "remove-page", { page: "2" }, ctx => two(ctx) && !three(ctx), ctx => three(ctx), true);
    await structureCycle(pane, `${tag} move-page`, lang, "move-page", { page: "2", x: "1" }, "two,rich", "rich,two", true);
    await structureCycle(pane, `${tag} replace-page blank`, lang, "replace-page", { page: "2", payload: "", extra: "", width: "300", height: "300" }, "two,blank", "two,rich", true);
    await pane.shot(`${tag}-edited`);
    await saveAndReopen(pane, tag, `${tag}.pdf`, ["structure", "{pdf}"], rows => rows.some(row => row.includes("Page two body")) && !rows.some(row => row.includes("Rich Fixture Helvetica")));
    const payload = `data:application/pdf;base64,${Buffer.from(await Bun.file(content).arrayBuffer()).toString("base64")}`;
    await structureCycle(pane, `${tag} merge-document payload`, lang, "merge-document", { page: "3", payload, extra: "2" }, "two,blank,two", "two,blank", false, 120_000);
    const merged = await pane.save(`${tag}-merged.pdf`);
    const mergedCheck = oracleContent("merged-pages", merged.path, content);
    verdicts.push({ step: `${tag}: merged page matches the source text and pixels`, pass: mergedCheck.ok, evidence: { bytes: merged.bytes.byteLength, oracle: mergedCheck.output } });
    await pcycle(pane, `${tag} replace-page from payload`, "replace-page", { page: "1", payload, extra: "1", width: "0", height: "0" }, ctx => textRows(ctx.body).some(row => row.includes("Rich Fixture Helvetica")), ctx => !textRows(ctx.body).some(row => row.includes("Rich Fixture Helvetica")), true, 120_000);
    await saveAndReopen(pane, `${tag} payload`, `${tag}-payload.pdf`, ["page-transfer", "{pdf}", "payload"], rows => rows.some(row => row.includes("Rich Fixture Helvetica")) && !rows.some(row => row.includes("Page two body")));
    const pageThree = await pane.act("go-to-page", { page: "3" });
    const pageThreeVisible = await until(pane, body => body.split("\n").some(line => line.trim() === pagesLabel(lang, 3, 3)) && textRows(body).some(row => row.includes("Page two body")) && !textRows(body).some(row => row.includes("Rich Fixture Helvetica")));
    verdicts.push({ step: `${tag} payload: reopened third page shows its source text`, pass: pageThreeVisible && !pageThree.covered, evidence: { pageThree, pageThreeVisible } });
    verdicts.push({ step: `${tag}: no console faults`, pass: faultsOutside(pane).length === 0, evidence: { faults: faultsOutside(pane).slice(0, 6) } });
  } finally { await pane.context.close(); }
}

async function pagesProps(browser: Browser, lang: "en" | "de") {
  const pane = await session(browser, lang === "de" ? "de-DE" : "en-US", `props-${lang}`);
  const tag = `props-${lang}`;
  try {
    const opened = await pane.open(content);
    verdicts.push({ step: `${tag}: open content.pdf`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: opened.notice } });
    await unfoldActionsRail(pane.page);
    await sleep(2500);
    const field = (key: string, value: string) => (ctx: Ctx) => ctx.fields[key] === value;
    await pcycle(pane, `${tag} set-page-rotation`, "set-page-rotation", { page: "1", x: "90" }, field("rotation", "90"), field("rotation", "0"), true);
    if (lang === "de") {
      await refusal(pane, `${tag} set-page-rotation 45`, "set-page-rotation", { page: "1", x: "45" }, /^(?:Die Änderung konnte nicht auf das Dokument angewendet werden|.*Dokument.*)/u);
      await refusal(pane, `${tag} insert-text page 99`, "insert-text", { page: "99", x: "72", y: "600", text: "X", height: "14" }, /^Seite 99 existiert nicht\. Geben Sie eine Seitenzahl von 1 bis \d+ ein\.$/u);
      await pcycle(pane, `${tag} insert-text`, "insert-text", { page: "1", x: "300", y: "600", text: "Grüße Äöü", height: "14" }, ctx => textRows(ctx.body).some(row => row.includes("Grüße Äöü")), ctx => !textRows(ctx.body).some(row => row.includes("Grüße Äöü")), false, 60_000);
      await structureCycle(pane, `${tag} move-page`, lang, "move-page", { page: "2", x: "1" }, "two,rich", "rich,two", true);
      await saveAndReopen(pane, tag, `${tag}.pdf`, ["props-de", "{pdf}"], () => true);
      verdicts.push({ step: `${tag}: no console faults`, pass: faultsOutside(pane).length === 0, evidence: { faults: faultsOutside(pane).slice(0, 6) } });
      const restored = await pane.open(content);
      if (!restored.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(`Failed to reopen page properties fixture: ${restored.notice}`);
      await unfoldActionsRail(pane.page);
      await pcycle(pane, `${tag} rotate fixture for page properties`, "set-page-rotation", { page: "1", x: "90" }, field("rotation", "90"), field("rotation", "0"), true);
    }
    await pcycle(pane, `${tag} set-page-size`, "set-page-size", { page: "1", width: "595", height: "842" }, ctx => ctx.fields.width === "595" && ctx.fields.height === "842", ctx => ctx.fields.width === "612" && ctx.fields.height === "792", true);
    await pcycle(pane, `${tag} set-page-box crop`, "set-page-box", { page: "1", text: "crop", x: "36", y: "36", width: "500", height: "700" }, ctx => /^36 36 536 736$/u.test(ctx.fields["crop-box"] ?? ""), ctx => (ctx.fields["crop-box"] ?? "") === "", true);
    await pcycle(pane, `${tag} set-page-user-unit`, "set-page-user-unit", { page: "1", x: "2" }, field("user-unit", "2"), field("user-unit", "1"), false);
    await pcycle(pane, `${tag} set-page-label`, "set-page-label", { page: "1", text: "decimal", extra: "pg-", x: "5" }, field("label-prefix", "pg-"), field("label-prefix", ""), false);
    await pcycle(pane, `${tag} set-page-extra box.trim`, "set-page-extra", { page: "1", object: "box.trim", text: "10 10 500 700", extra: "-", x: "0", y: "0" }, ctx => /^10 10 500 700$/u.test(ctx.fields["trim-box"] ?? ""), ctx => (ctx.fields["trim-box"] ?? "") === "", false);
    const hidden = [["set-page-transition", { page: "1", text: "Fly", extra: "90", x: "3" }], ["set-page-extra", { page: "1", object: "group", text: "deviceRgb", extra: "-", x: "1", y: "0" }], ["set-page-extra", { page: "1", object: "entry", text: "Hello", extra: "MyKey", x: "0", y: "0" }]] as const;
    await saveAndReopen(pane, `${tag} visible`, `${tag}-visible.pdf`, ["props", "{pdf}", "visible"], () => true);
    for (const [id, args] of hidden) await pane.act(id, { ...args });
    await sleep(2000);
    const fullSave = await pane.save(`${tag}-full.pdf`);
    const fullCheck = oracleContent("props", fullSave.path, "full");
    verdicts.push({ step: `${tag}: Save File output with Trans, Group and MyKey passes the third-party oracle`, pass: fullCheck.ok, evidence: { oracle: fullCheck.output } });
    for (let index = 0; index < hidden.length; index++) { await pane.press("undo"); await sleep(1500); }
    await sleep(5000);
    const undoSave = await pane.save(`${tag}-undone.pdf`);
    const undoCheck = oracleContent("props", undoSave.path, "visible");
    verdicts.push({ step: `${tag}: undo of transition, group and entry removes them from the saved file`, pass: undoCheck.ok, evidence: { oracle: undoCheck.output } });
    for (let index = 0; index < hidden.length; index++) { await pane.press("redo"); await sleep(1500); }
    const redoSave = await pane.save(`${tag}-redone.pdf`);
    const redoCheck = oracleContent("props", redoSave.path, "full");
    verdicts.push({ step: `${tag}: redo of transition, group and entry restores them in the saved file`, pass: redoCheck.ok, evidence: { oracle: redoCheck.output } });
    const again = await pane.open(redoSave.path);
    verdicts.push({ step: `${tag}: reopen of a saved file with a page transition`, pass: again.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: again.notice } });
    if (again.notice.startsWith("shell.documentTransfer.file-opened|")) {
      await pane.act("set-page-transition", { page: "1", text: "Fly", extra: "270", x: "5" });
      const revised = oracleContent("props", (await pane.save(`${tag}-reopened-transition.pdf`)).path, "revised");
      await pane.press("undo");
      const restored = oracleContent("props", (await pane.save(`${tag}-original-transition.pdf`)).path, "full");
      verdicts.push({ step: `${tag}: editing the reopened transition and undoing restores its original direction and duration`, pass: revised.ok && restored.ok, evidence: { revised: revised.output, restored: restored.output } });
    }
    verdicts.push({ step: `${tag}: no console faults`, pass: faultsOutside(pane).length === 0, evidence: { faults: faultsOutside(pane).slice(0, 6) } });
  } finally { await pane.context.close(); }
}

const picA = join(fixtures, "pic-a.png");
const picB = join(fixtures, "pic-b.png");

/** 🖼️ Execute a rail action that opens the real file chooser, answer it with `file`. */
async function withChooser(pane: Pane, id: string, args: Record<string, string>, file: string) {
  const [chooser, run] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 25_000 }).catch(() => null), pane.act(id, args)]);
  if (chooser !== null) await chooser.setFiles(file);
  return { chooser: chooser !== null, run };
}

async function images(browser: Browser, language: "en" | "de" = "en") {
  const tag = `images-${language}`;
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", tag);
  try {
    const opened = await pane.open(content);
    verdicts.push({ step: `${tag}: open content.pdf`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: opened.notice } });
    await unfoldActionsRail(pane.page);
    await sleep(2500);
    const imageRows = (body: string) => textRows(body).filter(row => row.startsWith(language === "en" ? "Image:" : "Bild:")).length;
    const before = await stableHash(pane);
    const inserted = await withChooser(pane, "insert-image", { page: "1", x: "300", y: "300", width: "120", height: "80" }, picA);
    const shown = await until(pane, body => imageRows(body) === 2, 25_000);
    const changed = await untilHash(pane, hash => hash !== before);
    verdicts.push({ step: `${tag} insert-image (PNG picker): chooser opens, PNG lands as a second image`, pass: inserted.chooser && shown && changed.ok, evidence: { chooser: inserted.chooser, shown, canvasChanged: changed.ok } });
    await pane.press("undo");
    const gone = await until(pane, body => imageRows(body) === 1);
    await pane.press("redo");
    const back = await until(pane, body => imageRows(body) === 2);
    verdicts.push({ step: `${tag} insert-image: undo and redo`, pass: gone && back, evidence: { gone, back } });
    const rails = await pane.page.locator(`[data-slot="window-engagement-overlay"]:not([data-folded="true"]) [id$=".engagement.toggle"]`).evaluateAll(toggles => toggles.map(toggle => toggle.id));
    for (const id of rails) {
      const toggle = pane.page.locator(`[id="${id}"]`);
      await clickUncovered(pane.page, `[id="${id}"]`);
      await pane.page.locator(`[data-folded="true"]`).filter({ has: toggle }).waitFor({ state: "visible", timeout: 5_000 });
    }
    const imageLabel = language === "en" ? "Image" : "Bild";
    const originalRow = `${imageLabel}: fzImg0`;
    const insertedRow = `${imageLabel}: SemioImage1`;
    const replacedRow = `${imageLabel}: SemioImage2`;
    await pane.page.getByRole("button", { name: originalRow, exact: true }).click({ timeout: 20_000 });
    const button = pane.page.locator(`[id="window:pdf.object/pdf-replace-image"]`);
    const hasButton = await button.waitFor({ state: "visible", timeout: 20_000 }).then(() => true, () => false);
    const fields = await fieldValues(pane);
    const selected = Number(fields.x) === 400 && Number(fields.y) === 562 && Number(fields.width) === 80 && Number(fields.height) === 80;
    verdicts.push({ step: `${tag}: image object selected for the replace button`, pass: selected, evidence: { row: originalRow, fields } });
    verdicts.push({ step: `${tag} replace-image: Object pane shows the replace button`, pass: hasButton, evidence: { hasButton } });
    if (hasButton) {
      const imageState = async (name: string, expected: "original" | "replaced") => {
        const projected = await until(pane, body => {
          const rows = textRows(body);
          return rows.includes(insertedRow) && rows.includes(expected === "replaced" ? replacedRow : originalRow)
            && !rows.includes(expected === "replaced" ? originalRow : replacedRow);
        }, 25_000);
        const saved = await pane.save(`${tag}-${name}.pdf`);
        const result = oracleContent("images", saved.path, expected);
        return { ...result, projected, ok: projected && result.ok };
      };
      const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 25_000 }).catch(() => null), button.click()]);
      if (chooser !== null) await chooser.setFiles(picB);
      const replacement = chooser === null ? undefined : await imageState("replaced", "replaced");
      verdicts.push({ step: `${tag} replace-image: file chooser opens from the button`, pass: replacement?.ok === true, evidence: { chooser: chooser !== null, replacement } });
      await pane.press("undo");
      const undone = await imageState("undone", "original");
      await pane.press("redo");
      const redone = await imageState("redone", "replaced");
      verdicts.push({ step: `${tag} replace-image: undo and redo restore the expected image dimensions`, pass: undone.ok && redone.ok, evidence: { undone, redone } });
    }
    await pane.shot(`${tag}-edited`);
    await saveAndReopen(pane, tag, `${tag}.pdf`, ["images", "{pdf}"], rows => rows.includes(insertedRow) && rows.includes(replacedRow) && !rows.includes(originalRow));
    verdicts.push({ step: `${tag}: no console faults`, pass: faultsOutside(pane).length === 0, evidence: { faults: faultsOutside(pane).slice(0, 6) } });
  } finally { await pane.context.close(); }
}

async function picks(browser: Browser, language: "en" | "de" = "en") {
  const tag = `picks-${language}`;
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", tag);
  try {
    const opened = await pane.open(content);
    verdicts.push({ step: `${tag}: open content.pdf`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: opened.notice } });
    await unfoldActionsRail(pane.page);
    await sleep(2500);
    const merged = await withChooser(pane, "merge-pick", { page: "3", extra: "1" }, twoPages);
    const three = await until(pane, body => body.includes(pagesLabel(language, 3, 3)), 40_000);
    verdicts.push({ step: `${tag} merge-pick: picker opens and the chosen page is inserted`, pass: merged.chooser && three, evidence: { chooser: merged.chooser, three } });
    const replaced = await withChooser(pane, "replace-page-pick", { page: "1", extra: "1" }, twoPages);
    const gone = await until(pane, body => !body.includes("Rich Fixture Helvetica"), 40_000);
    verdicts.push({ step: `${tag} replace-page-pick: picker opens and page 1 is replaced`, pass: replaced.chooser && gone, evidence: { chooser: replaced.chooser, gone } });
    await saveAndReopen(pane, tag, `${tag}.pdf`, ["page-transfer", "{pdf}", "picker"], rows => rows.length === 0);
    const currentPage = (body: string, page: number) => body.split("\n").some(line => line.trim() === pagesLabel(language, page, 3));
    const blankFirst = await until(pane, body => currentPage(body, 1) && textRows(body).length === 0);
    const goSecond = await pane.act("go-to-page", { page: "2" });
    const bodySecond = await until(pane, body => currentPage(body, 2) && textRows(body).some(row => row.includes("Page two body")) && !textRows(body).some(row => row.includes("Rich Fixture Helvetica")));
    const goFirst = await pane.act("go-to-page", { page: "1" });
    const returnedFirst = await until(pane, body => currentPage(body, 1) && textRows(body).length === 0);
    verdicts.push({ step: `${tag}: reopened pages show the blank first page and second-page body`, pass: blankFirst && !goSecond.covered && bodySecond && !goFirst.covered && returnedFirst, evidence: { blankFirst, goSecond, bodySecond, goFirst, returnedFirst } });
    const [download] = await Promise.all([pane.page.waitForEvent("download", { timeout: 40_000 }).catch(() => null), pane.act("extract-pages", { extra: "1" })]);
    let oracleOk = false;
    let output = "no download within 40 s";
    if (download !== null) {
      const path = join(out, language === "en" ? "extract.pdf" : "extract-de.pdf");
      await download.saveAs(path);
      const checked = oracleContent("extract", path);
      oracleOk = checked.ok;
      output = checked.output;
      const again = await pane.open(path);
      const dimensions = await pane.page.locator('[id$="/pdf-page-width"]').first().inputValue();
      verdicts.push({ step: `${tag} extract-pages: reopened extracted page has the selected dimensions`, pass: again.notice.includes("file-opened") && dimensions === "595", evidence: { notice: again.notice, dimensions } });
    }
    verdicts.push({ step: `${tag} extract-pages: download is a PDF the oracle opens`, pass: oracleOk, evidence: { downloaded: download !== null, suggested: download?.suggestedFilename(), oracle: output } });
    verdicts.push({ step: `${tag}: no console faults`, pass: faultsOutside(pane).length === 0, evidence: { faults: faultsOutside(pane).slice(0, 6) } });
  } finally { await pane.context.close(); }
}

async function selection(browser: Browser, language: "en" | "de") {
  const tag = `selection-${language}`;
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", tag, { width: 2400, height: 1000 });
  try {
    const opened = await pane.open(content);
    const available = opened.notice.startsWith("shell.documentTransfer.file-opened|");
    verdicts.push({ step: `${tag}: open content.pdf`, pass: available, evidence: { notice: opened.notice, ...(available ? {} : { faults: pane.faults }) } });
    if (!available) return;
    await sleep(3000);
    const textKind = (f: Record<string, string>) => "text" in f && "font" in f;
    const base = await stableHash(pane);
    const firstRow = pane.page.locator('[id="window:pdf.text-layer/pdf-text-layer-p0-t0"]');
    const secondRow = pane.page.locator('[id="window:pdf.text-layer/pdf-text-layer-p0-t1"]');
    await secondRow.hover();
    const highlighted = await pane.page.locator('[id="window:pdf.text-layer/pdf-text-layer-p0-t1"][data-highlighted="true"]').waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false);
    const hoverFields = await fieldValues(pane);
    const firstHighlighted = await firstRow.getAttribute("data-highlighted");
    await pane.page.mouse.move(0, 0);
    const dismissed = await pane.page.locator('[id="window:pdf.text-layer/pdf-text-layer-p0-t1"][data-highlighted="true"]').waitFor({ state: "hidden", timeout: 8000 }).then(() => true, () => false);
    verdicts.push({ step: `${tag}: pointer hover identifies the text-layer object and clears when the pointer leaves`, pass: highlighted && firstHighlighted === null && !textKind(hoverFields) && dismissed, evidence: { highlighted, firstHighlighted, hoverFields, dismissed } });
    const rowSelect = async (id: string) => { await pane.page.locator(`[id="window:pdf.text-layer/pdf-text-layer-${id}"]`).click(); await sleep(2500); };
    await rowSelect("p0-t0");
    const outlined = await untilHash(pane, hash => hash !== base, 8000);
    verdicts.push({ step: `${tag}: Text layer row selects the text and outlines it on the canvas`, pass: outlined.ok, evidence: { canvasChanged: outlined.ok } });
    await unfoldActionsRail(pane.page);
    await pane.press("clearSelection");
    const cleared = await untilHash(pane, hash => hash === base, 8000);
    verdicts.push({ step: `${tag} clearSelection: removes the outline`, pass: cleared.ok, evidence: { restored: cleared.ok } });
    const fields = await selectAt(pane, 120, 726, textKind);
    const selectedHash = await stableHash(pane);
    verdicts.push({ step: `${tag}: canvas click selects the text and outlines it on the canvas`, pass: textKind(fields) && selectedHash !== base, evidence: { mode: process.env.CLICK_MODE ?? "world", fields, canvasChanged: selectedHash !== base } });
    await pane.press("clearSelection");
    await pane.press("selectAll");
    const all = await untilHash(pane, hash => hash !== base, 8000);
    const outlinePixels = async () => {
      const canvas = pageCanvas(pane);
      const paper = await canvas.evaluate(firstPaperBounds);
      if (!paper) throw new Error("the first rendered PDF page has no measurable paper bounds");
      return canvas.evaluate((node, paper) => {
        const canvas = node as HTMLCanvasElement;
        const rgba = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
        const rect = canvas.getBoundingClientRect();
        const sx = canvas.width / rect.width, sy = canvas.height / rect.height;
        const left = paper.left - rect.left, top = paper.top - rect.top;
        const regions = [[60, 42, 315, 83], [60, 85, 200, 120], [65, 143, 279, 257], [64, 288, 408, 313], [391, 141, 489, 239]];
        return regions.map(([x0, y0, x1, y1]) => {
          let count = 0;
          for (let y = Math.max(0, Math.floor((top + y0! * paper.zoom) * sy)); y < Math.min(canvas.height, (top + y1! * paper.zoom) * sy); y++) {
            for (let x = Math.max(0, Math.floor((left + x0! * paper.zoom) * sx)); x < Math.min(canvas.width, (left + x1! * paper.zoom) * sx); x++) {
              const i = (y * canvas.width + x) * 4;
              if (Math.abs(rgba[i]! - 26) < 14 && Math.abs(rgba[i + 1]! - 115) < 14 && Math.abs(rgba[i + 2]! - 242) < 14) count++;
            }
          }
          return count;
        });
      }, paper);
    };
    let outlines = await outlinePixels();
    for (const deadline = Date.now() + 8000; outlines.some(count => count <= 5) && Date.now() < deadline; await sleep(400)) outlines = await outlinePixels();
    const canvas = pageCanvas(pane);
    await canvas.screenshot({ path: join(out, `${tag}-select-all.png`) });
    verdicts.push({ step: `${tag} selectAll: outlines every object`, pass: all.ok && outlines.every(count => count > 5), evidence: { canvasChanged: all.ok, firstPageObjectOutlinePixels: outlines, paper: await canvas.evaluate(firstPaperBounds) } });
    await pane.press("clearSelection");
    await untilHash(pane, hash => hash === base, 8000);
    for (const mode of ["single", "multiple"] as const) {
      const configured = await pane.act("setSelectionMode", { domainId: "objects", mode });
      await selectAt(pane, 120, 726, textKind);
      await pane.page.keyboard.down("Shift");
      try { await selectAt(pane, 110, 686, () => true); } finally { await pane.page.keyboard.up("Shift"); }
      const selected = await outlinePixels();
      verdicts.push({
        step: `${tag} setSelectionMode: shift-click in ${mode} mode outlines the expected text objects`,
        pass: configured.submitted === "ok" && (mode === "single" ? selected[0]! === 0 : selected[0]! > 5) && selected[1]! > 5,
        evidence: { submitted: configured.submitted, firstTextPixels: selected[0], secondTextPixels: selected[1] },
      });
      await pane.press("clearSelection");
      await untilHash(pane, hash => hash === base, 8000);
    }
    const before = (await pane.notices()).length;
    const granular = await pane.act("setInteractionGranularity", { domainId: "objects", granularityId: "object" });
    const picked = await selectAt(pane, 120, 726, textKind);
    const granularOutlines = await outlinePixels();
    verdicts.push({ step: `${tag} setInteractionGranularity: object granularity picks only the clicked text`, pass: granular.submitted === "ok" && picked.text === "Rich Fixture Helvetica" && granularOutlines[0]! > 5 && granularOutlines.slice(1).every(count => count === 0), evidence: { picked, granularOutlines, notices: (await pane.notices()).slice(before) } });
    const bad = await pane.act("setInteractionGranularity", { domainId: "objects", granularityId: "bogus" });
    const badGranularity = language === "de" ? /^Die Auswahldomäne bietet die Granularität "bogus" nicht an\.$/u : /^The selection domain does not offer the granularity "bogus"\.$/u;
    const announced = await pane.noticeWithCode("interaction.granularity-undeclared", badGranularity);
    verdicts.push({ step: `${tag} setInteractionGranularity: an unknown granularity is refused with an alert`, pass: announced?.role === "alert", evidence: { announced, alerts: bad.alerts.slice(0, 3) } });
    const faults = pane.faults.filter(fault => !/^warning: input #\d+ setInteractionGranularity refused: dispatch-failed \(user[^)]*\) — interaction\.granularity-undeclared$/u.test(fault));
    verdicts.push({ step: `${tag}: no console faults`, pass: faults.length === 0, evidence: { faults } });
  } finally { await pane.context.close(); }
}

const pasteExecute = '[id^="command-"][id$=".paste-execute"]';
const pasteAnchor = '[id^="command."][id$=".paste.arg.anchor.input"]';
const pastePosition = '[id^="command."][id$=".paste.arg.position.input"]';

/** 📋️ Opens the Paste command form unless the Edit tab already staged it after Copy; a staged form replaces the Paste row. */
async function openPasteForm(pane: Pane) {
  if (await pane.page.locator(pasteExecute).count() > 0) return "staged";
  return pane.press("paste");
}

/** 📋 Copies and cuts a selected text object, pastes both clipboard entries, and verifies Save and Reopen. */
async function clipboard(browser: Browser, language: "en" | "de") {
  const tag = `clipboard-${language}`;
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", tag, { width: 2400, height: 1000 });
  const marker = "Rich Fixture Helvetica";
  const markerRows = pane.page.locator('[id^="window:pdf.text-layer/pdf-text-layer-p"][role="button"], button[id^="window:pdf.text-layer/pdf-text-layer-p"]').filter({ hasText: marker });
  const countMarker = () => markerRows.count();
  const awaitMarkerCount = async (count: number) => {
    const started = Date.now();
    let seen = await countMarker();
    while (seen !== count && Date.now() - started < 35_000) {
      await sleep(400);
      seen = await countMarker();
    }
    return { count: seen, elapsedMs: Date.now() - started, rows: await pane.page.locator('[id^="window:pdf.text-layer/pdf-text-layer-p"]').allTextContents() };
  };
  const select = () => markerRows.first().click();
  const paste = async (via: "actions" | "shortcut") => {
    const cursor = (await pane.notices()).length;
    if (via === "shortcut") {
      await pane.page.keyboard.press("ControlOrMeta+v");
      return { via, ...await awaitMarkerCount(2), notices: (await pane.notices()).slice(cursor) };
    }
    const pressed = await openPasteForm(pane);
    const submitted = await pane.page.locator(pasteExecute).first().waitFor({ state: "visible", timeout: 8000 })
      .then(() => clickUncovered(pane.page, pasteExecute), () => "no form");
    return { via, pressed, submitted, ...await awaitMarkerCount(2), notices: (await pane.notices()).slice(cursor) };
  };
  try {
    const opened = await pane.open(content);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    const { count: before } = await awaitMarkerCount(1);
    await select();
    const copy = await pane.press("copy");
    await sleep(1500);
    const afterCopy = await countMarker();
    const fromCopy = await paste("actions");
    verdicts.push({ step: `${tag}: copy preserves the source and paste duplicates it`, pass: before === 1 && afterCopy === 1 && fromCopy.count === 2, evidence: { opened, before, copy, afterCopy, fromCopy } });
    if (fromCopy.count !== 2) {
      verdicts.push({ step: `${tag}: cut and paste the copied object`, pass: false, evidence: { blockedBy: "copy and paste did not produce two selectable text rows" } });
      verdicts.push({ step: `${tag}: no console faults`, pass: pane.faults.length === 0, evidence: { faults: pane.faults } });
      return;
    }
    const selected = await selectAt(pane, 120, 726, fields => fields.text === marker);
    const cutCursor = (await pane.notices()).length;
    const cut = await pane.press("cut");
    const cutResult = await awaitMarkerCount(1);
    const afterCut = cutResult.count;
    verdicts.push({ step: `${tag}: cut removes the selected text`, pass: selected.text === marker && afterCut === 1, evidence: { selected, cut, beforeCut: fromCopy.count, afterCut, cutResult, notices: (await pane.notices()).slice(cutCursor) } });
    const fromCut = await paste("shortcut");
    verdicts.push({ step: `${tag}: paste restores the cut text`, pass: afterCut === 1 && fromCut.count === 2, evidence: fromCut });
    if (fromCut.count === 2) await saveAndReopen(pane, tag, `${tag}.pdf`, ["clipboard", "{pdf}", marker, content], rows => rows.filter(row => row.includes(marker)).length === 2);
    verdicts.push({ step: `${tag}: no console faults`, pass: pane.faults.length === 0, evidence: { faults: pane.faults } });
  } finally { await pane.context.close(); }
}

/** 📐️ Copies a painted rectangle at a new top-right anchor and checks saved geometry and reopened canvas pixels. */
async function pasteAtTopRight(pane: Pane, x: string, y: string) {
  const paste = await openPasteForm(pane);
  const anchor = pane.page.locator(pasteAnchor).first();
  await anchor.click();
  await pane.page.getByRole("listbox").locator('[role="option"][data-value="topRight"]').click();
  const position = pane.page.locator(pastePosition).first();
  for (const [axis, value] of [["x", x], ["y", y], ["z", "0"]]) {
    const field = position.locator(`input[id$=".${axis}"]`);
    await field.fill(value!);
    await field.press("Tab");
  }
  const submitted = await clickUncovered(pane.page, pasteExecute);
  return { paste, submitted };
}

async function clipboardRectangle(browser: Browser, language: "en" | "de") {
  const tag = `clipboard-rectangle-${language}`;
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", tag, { width: 2400, height: 1000 });
  const label = language === "de" ? "Vektorgrafik" : "Vector graphic";
  const rows = pane.page.getByRole("button", { name: label, exact: true });
  const targetPixel = async () => {
    const canvas = pageCanvas(pane);
    const paper = await canvas.evaluate(firstPaperBounds);
    if (!paper) throw new Error("the first rendered PDF page has no measurable paper bounds");
    return canvas.evaluate((element, paper) => {
      const node = element as HTMLCanvasElement;
      const rect = node.getBoundingClientRect();
      const x = Math.floor((paper.left - rect.left + 450 * paper.zoom) * node.width / rect.width);
      const y = Math.floor((paper.top - rect.top + 382 * paper.zoom) * node.height / rect.height);
      if (x < 0 || x >= node.width || y < 0 || y >= node.height) throw new Error("the clipboard rectangle target is outside the visible PDF canvas");
      return [...node.getContext("2d")!.getImageData(x, y, 1, 1).data];
    }, paper);
  };
  const red = (pixel: number[]) => pixel[0]! > 245 && pixel[1]! < 10 && pixel[2]! < 10 && pixel[3] === 255;
  try {
    const opened = await pane.open(content);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await rows.nth(1).waitFor({ state: "visible", timeout: 15_000 });
    const before = await targetPixel();
    const fields = await selectAt(pane, 120, 590, entry => entry.width === "200" && entry.height === "100");
    const copy = await pane.press("copy");
    const { paste, submitted } = await pasteAtTopRight(pane, "550", "460");
    const didPaste = await rows.nth(2).waitFor({ state: "visible", timeout: 35_000 }).then(() => true, () => false);
    const after = await targetPixel();
    verdicts.push({ step: `${tag}: clipboard preserves the source and paints at the chosen top-right anchor`, pass: fields.width === "200" && fields.height === "100" && !red(before) && didPaste && red(after), evidence: { fields, before, copy, paste, submitted, after, notices: await pane.notices() } });
    if (didPaste) {
      await saveAndReopen(pane, tag, `${tag}.pdf`, ["clipboard-rectangle", "{pdf}", content], items => items.filter(item => item === label).length === 3);
      const reopenedPixel = await targetPixel();
      verdicts.push({ step: `${tag}: the reopened canvas paints the rectangle at its anchored position`, pass: red(reopenedPixel), evidence: { reopenedPixel } });
    }
    verdicts.push({ step: `${tag}: no console faults`, pass: pane.faults.length === 0, evidence: { faults: pane.faults } });
  } finally { await pane.context.close(); }
}

async function clipboardSelection(browser: Browser, language: "en" | "de") {
  const tag = `clipboard-selection-${language}`;
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", tag, { width: 2400, height: 1000 });
  const label = language === "de" ? "Vektorgrafik" : "Vector graphic";
  const rows = pane.page.getByRole("button", { name: label, exact: true });
  try {
    const opened = await pane.open(join(fixtures, "clipboard-selection.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await rows.nth(1).waitFor({ state: "visible", timeout: 20_000 });
    await unfoldActionsRail(pane.page);
    const before = await rows.count();
    const canvas = await stableHash(pane);
    const select = await pane.press("selectAll");
    const outlined = await untilHash(pane, hash => hash !== canvas, 8000);
    const copy = await pane.press("copy");
    const afterCopy = await rows.count();
    const { paste, submitted } = await pasteAtTopRight(pane, "120", "160");
    await rows.nth(3).waitFor({ state: "visible", timeout: 35_000 }).catch(() => undefined);
    const afterPaste = await rows.count();
    const passed = outlined.ok && before === 2 && afterCopy === 2 && afterPaste === 4;
    verdicts.push({ step: `${tag}: Select All copies and pastes both rectangles`, pass: passed, evidence: { select, outlined: outlined.ok, copy, before, afterCopy, paste, submitted, afterPaste, notices: await pane.notices() } });
    if (passed) await saveAndReopen(pane, tag, `${tag}.pdf`, ["clipboard-anchor", "{pdf}", "top-right"], items => items.filter(item => item === label).length === 4);
    verdicts.push({ step: `${tag}: no console faults`, pass: pane.faults.length === 0, evidence: { faults: pane.faults } });
  } finally { await pane.context.close(); }
}

const refusalCases: [string, Record<string, string>, "notice" | "blocked"][] = [
  ["insert-text", { page: "99", x: "72", y: "600", text: "X", height: "14" }, "notice"],
  ["insert-text", { page: "1", x: "", y: "600", text: "X", height: "14" }, "blocked"],
  ["insert-rectangle", { page: "99", x: "1", y: "1", width: "10", height: "10", red: "0", green: "0", blue: "0" }, "notice"],
  ["insert-line", { page: "99", x: "1", y: "1", width: "10", height: "10", red: "0", green: "0", blue: "0" }, "notice"],
  ["set-text", { page: "1", object: "p0:t9", text: "x" }, "notice"],
  ["move", { page: "1", object: "p0:t9", x: "1", y: "1" }, "notice"],
  ["resize", { page: "1", object: "p0:v9", x: "1", y: "1", width: "5", height: "5" }, "notice"],
  ["delete", { page: "1", object: "p0:v9" }, "notice"],
  ["set-fill", { page: "1", object: "p0:i0", red: "1", green: "0", blue: "0" }, "notice"],
  ["set-stroke", { page: "1", object: "p0:t0", width: "1", red: "1", green: "0", blue: "0" }, "notice"],
  ["set-font", { page: "1", object: "p0:t0", text: "NoSuchFont" }, "notice"],
  ["set-font-size", { page: "1", object: "p0:v0", size: "12" }, "notice"],
  ["set-image", { page: "1", object: "p0:i0", text: "1,2,3", width: "2", height: "2" }, "notice"],
  ["insert-page", { page: "99", width: "100", height: "100" }, "notice"],
  ["remove-page", { page: "99" }, "notice"],
  ["move-page", { page: "1", x: "99" }, "notice"],
  ["set-page-size", { page: "99", width: "100", height: "100" }, "notice"],
  ["set-page-rotation", { page: "1", x: "45" }, "notice"],
  ["set-page-box", { page: "1", text: "bogus", x: "0", y: "0", width: "10", height: "10" }, "notice"],
  ["set-page-user-unit", { page: "99", x: "2" }, "notice"],
  ["set-page-label", { page: "1", text: "bogusStyle", extra: "", x: "1" }, "notice"],
  ["set-page-transition", { page: "99", text: "Fade", extra: "", x: "1" }, "notice"],
  ["set-page-extra", { page: "99", object: "group", text: "deviceRgb", extra: "-", x: "1", y: "0" }, "notice"],
  ["replace-page", { page: "99", payload: "", extra: "", width: "100", height: "100" }, "notice"],
  ["replace-page-pick", { page: "99", extra: "" }, "notice"],
  ["merge-pick", { page: "99", extra: "" }, "notice"],
  ["merge-document", { page: "1", payload: "bm90IGEgcGRm", extra: "" }, "notice"],
  ["extract-pages", { extra: "99" }, "notice"],
];

async function refusals(browser: Browser, lang: "en" | "de") {
  const pane = await session(browser, lang === "de" ? "de-DE" : "en-US", `refusals-${lang}`);
  const tag = `refusals-${lang}`;
  try {
    await pane.open(content);
    await unfoldActionsRail(pane.page);
    await sleep(2500);
    await pane.page.evaluate(() => {
      const log: string[] = [];
      Object.defineProperty(window, "__sweepNotices", { value: log });
      const known = new WeakMap<Element, string>();
      new MutationObserver(() => { for (const element of document.querySelectorAll("[data-semio-transient-notice]")) { const line = `${element.getAttribute("data-notice-code") ?? ""}|${element.getAttribute("role")}|${(element.firstChild?.textContent ?? element.textContent ?? "").trim()}`; if (known.get(element) !== line) { known.set(element, line); log.push(line); } } }).observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
    });
    const english = /[ ]the |could not|does not exist|Enter a page/u;
    for (const [id, args, kind] of refusalCases) {
      for (const deadline = Date.now() + 15_000; Date.now() < deadline && (await pane.page.locator("[data-semio-transient-notice]").count()) > 0; await sleep(500));
      const count = await pane.page.evaluate(() => (window as unknown as { __sweepNotices: string[] }).__sweepNotices.length);
      const run = await pane.act(id, args);
      await sleep(kind === "notice" ? 2500 : 500);
      const fresh = await pane.page.evaluate(n => (window as unknown as { __sweepNotices: string[] }).__sweepNotices.slice(n), count);
      const alert = fresh.find(line => line.split("|")[1] === "alert");
      const blocked = run.executeState.some(state => state.includes("|true|"));
      const localized = alert === undefined ? false : lang === "de" ? !english.test(alert.split("|").slice(2).join("|")) : true;
      const pass = kind === "notice" ? alert !== undefined && localized : blocked;
      verdicts.push({ step: `${tag} ${id}: invalid input is refused${kind === "blocked" ? " by the form (Execute is aria-disabled)" : " with a localized alert"}`, pass, evidence: { args: Object.fromEntries(Object.entries(args).map(([key, value]) => [key, value.slice(0, 24)])), fresh, blocked, localized } });
    }
    verdicts.push({ step: `${tag}: no console faults beyond the intended refusals`, pass: faultsOutside(pane).length === 0, evidence: { faults: faultsOutside(pane).slice(0, 6) } });
  } finally { await pane.context.close(); }
}

const language = (step: string) => (step.endsWith("de") ? "de" : "en");
await runSteps(["content-en", "content-de", "inline-en", "inline-de", "structure-en", "structure-de", "props-en", "props-de", "images", "images-de", "picks", "picks-de", "selection", "selection-de", "clipboard-en", "clipboard-de", "clipboard-rectangle-en", "clipboard-rectangle-de", "clipboard-selection-en", "clipboard-selection-de", "refusals-en", "refusals-de"], { "refusals-en": browser => refusals(browser, "en"), "refusals-de": browser => refusals(browser, "de"), selection: browser => selection(browser, "en"), "selection-de": browser => selection(browser, "de"), images, "images-de": browser => images(browser, "de"), picks, "picks-de": browser => picks(browser, "de"), "clipboard-en": browser => clipboard(browser, "en"), "clipboard-de": browser => clipboard(browser, "de"), "clipboard-rectangle-en": browser => clipboardRectangle(browser, "en"), "clipboard-rectangle-de": browser => clipboardRectangle(browser, "de"), "clipboard-selection-en": browser => clipboardSelection(browser, "en"), "clipboard-selection-de": browser => clipboardSelection(browser, "de"), "props-en": browser => pagesProps(browser, "en"), "props-de": browser => pagesProps(browser, "de"), "content-en": browser => contentRail(browser, "en"), "content-de": browser => contentRail(browser, "de"), "inline-en": browser => contentInline(browser, "en"), "inline-de": browser => contentInline(browser, "de"), "structure-en": browser => pagesStructure(browser, "en"), "structure-de": browser => pagesStructure(browser, "de") });
void out; void oracle; void language;
