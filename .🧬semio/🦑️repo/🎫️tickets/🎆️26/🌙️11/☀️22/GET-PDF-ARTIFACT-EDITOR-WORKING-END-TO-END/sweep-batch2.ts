import type { Browser } from "playwright";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { cropSteps, validCropFile } from "./pdf-crop-document-witness.mjs";
import { consoleVerdict, firstPaperBounds, fixtures, isPrefix, out, reveal, root, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 🧰️ Sweep of the batch-2 features, in English and German: character selection with copy and markup, freehand ink, crop by drag, headers, footers, page numbers, Bates numbers and watermark, page labels, font upload, signature validity, two-page view, presentation, context menu and shortcut help.
 * Every verdict reads a saved file with pymupdf, pypdf or openssl (`batch2-oracle.py`), the clipboard, or canvas pixels. Pointer positions come from the coloured square each fixture page carries at 40..120 points from its top left.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [<flow>-<en|de> ...]` from the repo root.
 * @see ./batch2-oracle.py */
type Language = "en" | "de";
type Pane = Awaited<ReturnType<typeof session>>;
type Color = "red" | "green" | "blue" | "magenta";
const base = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base");
const folder = join(fixtures, "batch2");
const tools = join(folder, "tools.pdf");
const authority = join(folder, "authority.pem");
const fontFile = join(root, "🧰️framework/🔨️modules/🖼️assets/🔤️fonts/🚀️anta/🏛️latin/📖️regular/🔤️outline.ttf");
const oracle = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "batch2-oracle.py"), ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: run.exitCode === 0, output: `${run.stdout}${run.stderr}`.slice(-1200) }; };
const built = oracle("fixtures", folder, join(base, "🔨️modules/🔏️signature/🧪️tests/🧫️fixtures/📄️documents.json"));
if (!built.ok) throw new Error(`fixtures failed: ${built.output}`);
const words = await Bun.file(join(folder, "words.json")).json() as Record<string, [number, number, number, number]>;
const mod = process.platform === "darwin" ? "Meta" : "Control";
const verdict = (language: Language, step: string, pass: boolean, evidence: Record<string, unknown>) => verdicts.push({ step: `${language}: ${step}`, pass, evidence });
const pause = (pane: Pane, ms = 2000) => pane.page.waitForTimeout(ms);
const pageCanvas = (pane: Pane) => pane.page.locator(".semio-canvas-2d-host canvas").first();

/** 🎨️ Per marker colour its pixel count and CSS box on the page canvas. */
const marks = (pane: Pane) => pageCanvas(pane).evaluate(node => {
  const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
  const data = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
  const found = Object.fromEntries(["red", "green", "blue", "magenta"].map(name => [name, { count: 0, x0: 1e9, y0: 1e9, x1: -1, y1: -1 }]));
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const i = (y * canvas.width + x) * 4, r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
    const name = r > 240 && g < 20 && b < 20 ? "red" : r < 20 && g > 185 && g < 225 && b < 20 ? "green" : r < 20 && g < 20 && b > 240 ? "blue" : r > 240 && g < 20 && b > 240 ? "magenta" : undefined;
    if (!name) continue;
    const box = found[name]!;
    box.count++; box.x0 = Math.min(box.x0, x); box.y0 = Math.min(box.y0, y); box.x1 = Math.max(box.x1, x + 1); box.y1 = Math.max(box.y1, y + 1);
  }
  const sx = rect.width / canvas.width, sy = rect.height / canvas.height;
  return Object.fromEntries(Object.entries(found).map(([name, box]) => [name, { count: box.count, left: rect.left + box.x0 * sx, top: rect.top + box.y0 * sy, width: (box.x1 - box.x0) * sx, height: (box.y1 - box.y0) * sy }])) as Record<"red" | "green" | "blue" | "magenta", { count: number; left: number; top: number; width: number; height: number }>;
});
async function untilMarks(pane: Pane, accept: (found: Awaited<ReturnType<typeof marks>>) => boolean, ms = 20_000) {
  let found = await marks(pane);
  for (const deadline = Date.now() + ms; !accept(found) && Date.now() < deadline; found = await marks(pane)) await pause(pane, 300);
  return { ok: accept(found), found };
}

/** 📐️ The CSS point of a point (from the top left, in points) of the page carrying `color`; folds an Actions overlay that covers it. */
async function at(pane: Pane, x: number, y: number, color: Color = "red") {
  const locate = async () => {
    const box = (await untilMarks(pane, found => found[color].count > 100)).found[color];
    if (box.count <= 100) throw new Error(`the ${color} page marker is not on the canvas`);
    const markerZoom = box.width / 80;
    const paper = color === "red" ? await pageCanvas(pane).evaluate(firstPaperBounds) : null;
    const matchesPaper = paper && Math.abs(paper.left + 40 * paper.zoom - box.left) < 3 && Math.abs(paper.top + 40 * paper.zoom - box.top) < 3;
    const point = matchesPaper
      ? { x: paper.left + x * paper.zoom, y: paper.top + y * paper.zoom }
      : { x: box.left + (x - 40) * markerZoom, y: box.top + (y - 40) * markerZoom };
    return pageCanvas(pane).evaluate((canvas, point) => {
      const top = document.elementFromPoint(point.x, point.y);
      return { ...point, onCanvas: top === canvas, fold: top?.closest('[data-slot="window-engagement-overlay"]:not([data-folded="true"])')?.querySelector('[id$=".engagement.toggle"]')?.id, obstruction: top?.closest("[id]")?.id ?? top?.tagName };
    }, point);
  };
  let target = await locate();
  if (!target.onCanvas && target.fold) { await pane.page.locator(`[id="${target.fold}"]`).click(); await pause(pane, 1000); target = await locate(); }
  if (!target.onCanvas) throw new Error(`page point ${x},${y} is covered by ${target.obstruction ?? "the viewport edge"}`);
  return { x: target.x, y: target.y };
}

async function drag(pane: Pane, ...points: { x: number; y: number }[]) {
  await pane.page.mouse.move(points[0]!.x, points[0]!.y);
  await pane.page.mouse.down();
  for (const point of points.slice(1)) await pane.page.mouse.move(point.x, point.y, { steps: 10 });
  await pane.page.mouse.up();
  await pause(pane);
}

const click = async (pane: Pane, key: string) => { await (await uiControl(pane.page, key)).click(); await pause(pane, 1500); };
const fill = async (pane: Pane, key: string, value: string) => { const input = await uiControl(pane.page, key); await input.fill(value); await input.press("Tab"); await pause(pane, 1500); };
const blur = (pane: Pane) => pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());

async function saved(pane: Pane, name: string, check: string, ...args: string[]) {
  const file = await pane.save(name).catch(error => ({ path: "", bytes: new Uint8Array(), error: String(error).slice(0, 200) }));
  return file.bytes.byteLength > 0 ? oracle(check, file.path, ...args) : { ok: false, output: "error" in file ? file.error : "empty download" };
}

async function withPane(browser: Browser, language: Language, step: string, path: string, work: (pane: Pane) => Promise<void>, fit = true) {
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", `${step}-${language}`);
  try {
    await pane.context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(pane.page.url()).origin });
    const opened = await pane.open(path);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(`open failed: ${opened.notice}`);
    await pause(pane, 3000);
    if (fit) { await click(pane, "pdf-view-fit-page"); await untilMarks(pane, found => found.red.count > 100 || path !== tools); }
    await work(pane);
    await pane.shot(`${language}-${step}`);
    consoleVerdict(`${language} ${step}`, pane);
  } finally { await pane.context.close(); }
}

const selection = (browser: Browser, language: Language) => withPane(browser, language, "selection", tools, async pane => {
  const clipboard = () => pane.page.evaluate(() => navigator.clipboard.readText());
  const clear = () => pane.page.evaluate(() => navigator.clipboard.writeText(""));
  const until = async (wanted: string) => { let held = await clipboard(); for (const deadline = Date.now() + 10_000; held !== wanted && Date.now() < deadline; held = await clipboard()) await pause(pane, 250); return held; };
  const [quick, brown, second] = [words.quick!, words.brown!, words.Second!];
  const middle = (box: number[]) => (box[1]! + box[3]!) / 2;
  await click(pane, "pdf-view-select-text");
  await clear();
  const from = await at(pane, quick[0] + 0.5, middle(quick)), to = await at(pane, brown[2] - 0.5, middle(brown));
  const clip = { x: from.x, y: from.y - 6, width: to.x - from.x, height: 12 };
  const unselected = await pane.page.screenshot({ clip });
  await drag(pane, from, to);
  const painted = !unselected.equals(await pane.page.screenshot({ clip }));
  const report = await pane.shows(language === "en" ? "Selected text (11 characters): quick brown" : "Ausgewählter Text (11 Zeichen): quick brown");
  await pane.page.keyboard.press(`${mod}+c`);
  const byKeys = await until("quick brown");
  verdict(language, "a drag selects characters, paints them, says so and copies them with the keyboard", painted && report && byKeys === "quick brown", { painted, report, byKeys });
  await clear();
  await click(pane, "pdf-view-copy-text");
  const byButton = await until("quick brown");
  verdict(language, "the Copy button copies the selection", byButton === "quick brown", { byButton });
  await clear();
  const word = await at(pane, (second[0] + second[2]) / 2, middle(second));
  await pane.page.mouse.dblclick(word.x, word.y);
  await pause(pane);
  await pane.page.keyboard.press(`${mod}+c`);
  const byDouble = await until("Second");
  await clear();
  await pane.page.mouse.click(word.x, word.y, { clickCount: 3 });
  await pause(pane);
  await pane.page.keyboard.press(`${mod}+c`);
  const byTriple = await until("Second line of words");
  verdict(language, "double click takes a word and triple click a line", byDouble === "Second" && byTriple === "Second line of words", { byDouble, byTriple });
  await drag(pane, from, to);
  await click(pane, "pdf-view-highlight");
  const marked = await saved(pane, `${language}-highlight.pdf`, "highlight", String(quick[0]), String(quick[1]), String(brown[2]), String(quick[3]));
  verdict(language, "marking the selection up writes a Highlight annotation over exactly those words", marked.ok, { reader: marked.output });
});

/** 🖊️ Counts the chosen red pen colour in the raw canvas pixels. */
const inkPixels = (pane: Pane) => pageCanvas(pane).evaluate(node => {
  const canvas = node as HTMLCanvasElement;
  const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
  let count = 0;
  for (let i = 0; i < data.length; i += 4) {
    if (Math.abs(data[i]! - 217) < 8 && Math.abs(data[i + 1]! - 26) < 12 && Math.abs(data[i + 2]! - 26) < 12) count++;
  }
  return count;
});

const ink = (browser: Browser, language: Language) => withPane(browser, language, "ink", tools, async pane => {
  await click(pane, "pdf-view-draw");
  await click(pane, "pdf-view-pen-red");
  await fill(pane, "pdf-view-pen-width", "6");
  const points = [await at(pane, 120, 420), await at(pane, 220, 520), await at(pane, 320, 420), await at(pane, 420, 520)];
  const before = await inkPixels(pane);
  await drag(pane, ...points);
  const painted = await inkPixels(pane);
  const image = await pane.page.screenshot({ clip: { x: points[0]!.x - 8, y: points[0]!.y - 8, width: points[3]!.x - points[0]!.x + 16, height: points[1]!.y - points[0]!.y + 16 } });
  const read = await saved(pane, `${language}-ink.pdf`, "ink", "0.85,0.1,0.1", "6", "120", "420", "420", "520");
  await Bun.write(join(out, `${language}-ink-stroke.png`), image);
  verdict(language, "a stroke drawn with the pointer is saved as an ink annotation with the chosen colour and width", read.ok && painted > before + 25, { reader: read.output, inkPixelsBefore: before, inkPixelsAfter: painted, picture: `${language}-ink-stroke.png` });
});

const cropFile = (file: Awaited<ReturnType<Pane["save"]>>, mode: "cropped" | "reset") => {
  const bytes = file.bytes.byteLength, sha256 = createHash("sha256").update(file.bytes).digest("hex");
  const check = Bun.spawnSync([...python, join(import.meta.dir, "pdf-crop-document-oracle.py"), file.path, mode], { stdout: "pipe", stderr: "pipe" });
  if (check.exitCode !== 0) return { bytes, sha256, error: check.stderr.toString().slice(-1200) };
  try { return { bytes, sha256, readback: JSON.parse(check.stdout.toString()) }; }
  catch { return { bytes, sha256, error: "Invalid crop witness output" }; }
};

const crop = (browser: Browser, language: Language) => withPane(browser, language, "crop", tools, async pane => {
  await click(pane, "pdf-view-crop");
  const apply = await uiControl(pane.page, "pdf-view-crop-apply");
  const initiallyDisabled = await apply.isDisabled();
  const before = (await marks(pane)).red;
  const from = await at(pane, 20, 20);
  await drag(pane, from, await at(pane, 21, 21));
  const smallDragDisabled = await apply.isDisabled();
  verdict(language, cropSteps[0]!, initiallyDisabled && smallDragDisabled, { initiallyDisabled, smallDragDisabled });
  const targets = [await at(pane, 450, 450), await at(pane, 395, 450)];
  const sample = () => pageCanvas(pane).evaluate((node, positions) => {
    const canvas = node as HTMLCanvasElement;
    const rect = canvas.getBoundingClientRect();
    const context = canvas.getContext("2d")!;
    return positions.map(({ x, y }) => {
      const px = Math.floor((x - rect.left) * canvas.width / rect.width);
      const py = Math.floor((y - rect.top) * canvas.height / rect.height);
      if (px < 2 || py < 2 || px + 2 >= canvas.width || py + 2 >= canvas.height) throw new RangeError("Crop preview sample is outside the canvas");
      const data = context.getImageData(px - 2, py - 2, 5, 5).data;
      return data.filter((_, i) => i % 4 !== 3).reduce((sum, channel) => sum + channel, 0) / 75;
    });
  }, targets);
  const base = await sample();
  const to = await at(pane, 420, 520);
  await drag(pane, from, to);
  const becameEnabled = await apply.click({ trial: true, timeout: 30_000 }).then(() => true, () => false);
  verdict(language, cropSteps[1]!, becameEnabled, { from, to, becameEnabled });
  if (!becameEnabled) return;
  const preview = await sample();
  await pane.shot(`${language}-crop-pending`);
  const outsideChange = base[0]! - preview[0]!, insideChange = Math.abs(base[1]! - preview[1]!);
  verdict(language, cropSteps[2]!, outsideChange >= 25 && insideChange <= 8, { targets, base, preview, outsideChange, insideChange });
  const beforeRetry = cropFile(await pane.save(`${language}-crop-pending-before-retry.pdf`), "reset");
  const retryFrom = { x: (from.x + to.x) / 2, y: (from.y + to.y) / 2 };
  const retryTo = { x: retryFrom.x + (to.x - from.x) / 400, y: retryFrom.y + (to.y - from.y) / 500 };
  await drag(pane, retryFrom, retryTo);
  const retryEnabled = await apply.isEnabled();
  const retryPreview = await sample();
  const afterRetry = cropFile(await pane.save(`${language}-crop-pending-after-retry.pdf`), "reset");
  const retryStable = retryPreview.every((value, index) => Math.abs(value - preview[index]!) <= 8);
  verdict(language, cropSteps[3]!, retryEnabled && retryStable && validCropFile(beforeRetry, "reset") && validCropFile(afterRetry, "reset"), { retryFrom, retryTo, retryEnabled, preview, retryPreview, retryStable, beforeRetry, afterRetry });
  await apply.click();
  const after = (await untilMarks(pane, found => found.red.count > 100)).found.red;
  const cropped = await pane.save(`${language}-cropped.pdf`);
  const exported = cropFile(cropped, "cropped");
  verdict(language, cropSteps[4]!, validCropFile(exported, "cropped") && before.count > 100 && after.count > 100, { ...exported, markerBefore: before, markerAfter: after });
  const reopen = await pane.open(cropped.path);
  const opened = reopen.notice.startsWith("shell.documentTransfer.file-opened|");
  if (!opened) {
    verdict(language, "the cropped PDF reopens", false, { notice: reopen.notice });
    return;
  }
  await untilMarks(pane, found => found.red.count > 100);
  const roundTrip = await pane.save(`${language}-cropped-after-reopen.pdf`);
  const reopened = cropFile(roundTrip, "cropped");
  verdict(language, cropSteps[5]!, validCropFile(reopened, "cropped"), { ...reopened, notice: reopen.notice });
  await click(pane, "pdf-view-crop-reset");
  await pause(pane, 3000);
  const reset = cropFile(await pane.save(`${language}-uncropped.pdf`), "reset");
  verdict(language, cropSteps[6]!, validCropFile(reset, "reset"), reset);
});

const stamps = (browser: Browser, language: Language) => withPane(browser, language, "stamps", tools, async pane => {
  const count = async (wanted: string) => pane.shows(`${language === "en" ? "Stamped pages:" : "Gestempelte Seiten:"} ${wanted}`);
  await fill(pane, "pdf-view-stamp-text", "Confidential {page}/{pages}");
  await click(pane, "pdf-view-stamp-header");
  await fill(pane, "pdf-view-stamp-text", "BATES-{bates}");
  await fill(pane, "pdf-view-stamp-start", "100");
  await click(pane, "pdf-view-stamp-footer");
  await fill(pane, "pdf-view-stamp-text", "");
  await fill(pane, "pdf-view-stamp-start", "1");
  await click(pane, "pdf-view-stamp-numbers");
  await fill(pane, "pdf-view-stamp-text", "DRAFT");
  const before = JSON.stringify(await pane.canvasHash());
  await click(pane, "pdf-view-stamp-watermark");
  await pause(pane, 3000);
  const repainted = JSON.stringify(await pane.canvasHash()) !== before;
  const counted = await count("4");
  await pane.shot(`${language}-stamps-added`);
  const present = await saved(pane, `${language}-stamped.pdf`, "stamps", "present");
  verdict(language, "header, Bates footer, page numbers and watermark are on every page of the saved file", present.ok && repainted && counted, { reader: present.output, repainted, counted });
  await click(pane, "pdf-view-stamp-remove");
  await pause(pane, 3000);
  const none = await count("0");
  const absent = await saved(pane, `${language}-unstamped.pdf`, "stamps", "absent");
  verdict(language, "removing the stamps takes all of them out of the saved file", absent.ok && none, { reader: absent.output, counted: none });
});

const labels = (browser: Browser, language: Language) => withPane(browser, language, "labels", tools, async pane => {
  await pane.showTab("pdf.object");
  const key = '[data-ui-node-key="pdf-page-label-prefix"], [id$="/pdf-page-label-prefix"]';
  const revealed = await reveal(pane.page, "pdf.object", key);
  if (revealed) await fill(pane, "pdf-page-label-prefix", "A-");
  const read = await saved(pane, `${language}-labels.pdf`, "labels", "A-");
  verdict(language, "a page label prefix set in the inspector is what both readers show as page labels", revealed && read.ok, { revealed, reader: read.output });
});

const font = (browser: Browser, language: Language) => withPane(browser, language, "font", tools, async pane => {
  const line = words.quick!;
  const target = await at(pane, (line[0] + line[2]) / 2, (line[1] + line[3]) / 2);
  await pane.page.mouse.click(target.x, target.y);
  await pause(pane);
  await pane.showTab("pdf.object");
  const revealed = await reveal(pane.page, "pdf.object", '[data-ui-node-key="pdf-object-font-file"], [id$="/pdf-object-font-file"]');
  if (!revealed) throw new Error("the selected text offers no font file button");
  const before = JSON.stringify(await pane.canvasHash());
  const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), click(pane, "pdf-object-font-file")]);
  await chooser.setFiles(fontFile);
  await pause(pane, 5000);
  const repainted = JSON.stringify(await pane.canvasHash()) !== before;
  const read = await saved(pane, `${language}-font.pdf`, "font", "Anta", "quick");
  verdict(language, "an uploaded TrueType font is embedded, shows the selected text and keeps it readable", read.ok && repainted, { reader: read.output, repainted, notices: await pane.notices() });
});

const sentences = {
  en: { intact: "Signed bytes: unchanged", changed: "Signed bytes: CHANGED or forged", whole: "Coverage: the whole file", unchanged: "Changes after signing: none", forbidden: "(NOT allowed)", none: "No signatures", second: "Signature 2", signer: "TEST Signer rsa", identity: "Identity: not verified" },
  de: { intact: "Signierte Bytes: unverändert", changed: "Signierte Bytes: VERÄNDERT oder gefälscht", whole: "Abdeckung: die gesamte Datei", unchanged: "Änderungen nach dem Signieren: keine", forbidden: "(NICHT zulässig)", none: "Keine Signaturen", second: "Signatur 2", signer: "TEST Signer rsa", identity: "Identität: nicht geprüft" },
};
const signatureCases = [
  { name: "unsigned-table", openssl: "[]", expected: ["none"] },
  { name: "approval", openssl: "[true]", expected: ["signer", "identity", "intact", "whole", "unchanged"] },
  { name: "tampered-signed-bytes", openssl: "[false]", expected: ["changed"] },
  { name: "shadow-replace-content", openssl: "[true]", expected: ["intact", "forbidden"] },
  { name: "two-signatures", openssl: "[true, true]", expected: ["second", "intact"] },
] as const;

const signatures = (browser: Browser, language: Language) => withPane(browser, language, "signatures", join(folder, "signature-unsigned-table.pdf"), async pane => {
  for (const { name, openssl, expected } of signatureCases) {
    const path = join(folder, `signature-${name}.pdf`);
    const opened = await pane.open(path);
    await pause(pane, 4000);
    await pane.showTab("pdf.signatures");
    const panel = pane.page.locator('[id="pdf.signatures"]').first();
    let shown = "";
    for (const deadline = Date.now() + 30_000; !expected.every(key => shown.includes(sentences[language][key])) && Date.now() < deadline; await pause(pane, 500)) shown = await panel.evaluate(node => node.textContent ?? "");
    await pane.shot(`${language}-signature-${name}`);
    const independent = oracle("signatures", path, authority);
    const missing = expected.filter(key => !shown.includes(sentences[language][key]));
    verdict(language, `signature panel of ${name} agrees with openssl`, opened.notice.startsWith("shell.documentTransfer.file-opened|") && missing.length === 0 && independent.output.trim() === openssl, { missing, openssl: independent.output, shown: shown.slice(0, 600) });
  }
  const path = join(folder, "signature-approval.pdf");
  await pane.open(path);
  await pause(pane, 4000);
  await pane.showTab("pdf.object");
  await pane.insertText("After signing", "1");
  const file = await pane.save(`${language}-signed-edited.pdf`).catch(() => undefined);
  const original = new Uint8Array(await Bun.file(path).arrayBuffer());
  const still = file ? oracle("signatures", file.path, authority) : { ok: false, output: "no download" };
  const read = file ? oracle("text", file.path, "1", "After signing") : still;
  verdict(language, "editing a signed file saves an update that openssl still verifies", file !== undefined && isPrefix(original, file.bytes) && still.output.trim() === "[true]" && read.ok, { openssl: still.output, reader: read.output });
}, false);

const spread = (browser: Browser, language: Language) => withPane(browser, language, "spread", tools, async pane => {
  await click(pane, "pdf-view-two-pages");
  await click(pane, "pdf-view-fit-page");
  const pair = await untilMarks(pane, found => found.red.count > 50 && found.green.count > 50 && Math.abs(found.red.top - found.green.top) < 3 && found.green.left > found.red.left + found.red.width);
  await pane.shot(`${language}-spread-pair`);
  verdict(language, "two-page view shows pages 1 and 2 side by side", pair.ok, { marks: pair.found });
  await click(pane, "pdf-view-cover");
  await click(pane, "pdf-view-fit-page");
  const alone = await untilMarks(pane, found => found.red.count > 50 && (found.green.count < 20 || found.green.top > found.red.top + found.red.height));
  await click(pane, "pdf-view-next");
  const second = await untilMarks(pane, found => found.green.count > 50 && found.blue.count > 50 && Math.abs(found.green.top - found.blue.top) < 3 && found.blue.left > found.green.left);
  verdict(language, "with a cover, page 1 stands alone and pages 2 and 3 form the next spread", alone.ok && second.ok, { cover: alone.found, next: second.found });
});

const present = (browser: Browser, language: Language) => withPane(browser, language, "present", tools, async pane => {
  await blur(pane);
  await pane.page.keyboard.press("Shift+P");
  const shows = (color: Color) => untilMarks(pane, found => (["red", "green", "blue", "magenta"] as const).every(name => name === color ? found[name].count > 50 : found[name].count < 20));
  const first = await shows("red");
  await pane.page.keyboard.press("ArrowRight");
  const forward = await shows("green");
  const target = await at(pane, 300, 400, "green");
  await pane.page.mouse.click(target.x, target.y);
  const pressed = await shows("blue");
  await pane.page.keyboard.down("Shift");
  const back = await at(pane, 300, 400, "blue");
  await pane.page.mouse.click(back.x, back.y);
  await pane.page.keyboard.up("Shift");
  const returned = await shows("green");
  await pane.shot(`${language}-presentation`);
  await pane.page.keyboard.press("Escape");
  await pause(pane);
  const pressedState = await (await uiControl(pane.page, "pdf-view-presentation")).evaluate(element => element.getAttribute("aria-pressed") ?? element.getAttribute("aria-checked"));
  verdict(language, "presentation shows one page at a time, steps by keys and presses, and Escape ends it", first.ok && forward.ok && pressed.ok && returned.ok && pressedState === "false", { first: first.ok, forward: forward.ok, pressed: pressed.ok, returned: returned.ok, pressedState });
});

const menuNames = { en: { duplicate: "Duplicate", edit: "Edit Text", shortcuts: "Keyboard Shortcuts", draw: "Draw Freehand" }, de: { duplicate: "Duplizieren", edit: "Text bearbeiten", shortcuts: "Tastenkürzel", draw: "Freihand zeichnen" } };

const menu = (browser: Browser, language: Language) => withPane(browser, language, "menu", tools, async pane => {
  const names = menuNames[language];
  const items = () => pane.page.getByRole("menuitem").evaluateAll(nodes => nodes.map(node => (node.textContent ?? "").trim()));
  const open = async (x: number, y: number) => {
    const target = await at(pane, x, y);
    await pane.page.mouse.click(target.x, target.y, { button: "right" });
    await pane.page.getByRole("menuitem").first().waitFor({ state: "visible", timeout: 15_000 }).catch(() => undefined);
    return items();
  };
  const blank = await open(450, 600);
  const has = (list: string[], name: string) => list.some(item => item.startsWith(name));
  await pane.page.getByRole("menuitem", { name: new RegExp(`^${names.shortcuts}`, "u") }).first().click();
  const listed = await pane.page.locator('[data-ui-node-key="pdf-view-shortcut-0"], [id$="/pdf-view-shortcut-0"]').first().waitFor({ state: "attached", timeout: 15_000 }).then(() => true, () => false);
  verdict(language, "right click on empty paper offers the page tools, not object commands, and its row works", has(blank, names.draw) && !has(blank, names.duplicate) && listed, { blank, listed });
  const line = words.quick!;
  const onText = await open((line[0] + line[2]) / 2, (line[1] + line[3]) / 2);
  await pane.shot(`${language}-menu`);
  await pane.page.getByRole("menuitem", { name: new RegExp(`^${names.duplicate}`, "u") }).first().click();
  await pause(pane, 3000);
  const read = await saved(pane, `${language}-duplicated.pdf`, "copies", "quick", "2");
  verdict(language, "right click on a text offers editing it and Duplicate copies that text", has(onText, names.edit) && has(onText, names.duplicate) && read.ok, { onText, reader: read.output });
});

const shortcuts = (browser: Browser, language: Language) => withPane(browser, language, "shortcuts", tools, async pane => {
  await blur(pane);
  await pane.page.keyboard.press("F1");
  const rows = pane.page.locator('[data-ui-node-key^="pdf-view-shortcut-"]:not([data-ui-node-key="pdf-view-shortcut-list"])');
  await rows.first().waitFor({ state: "attached", timeout: 15_000 }).catch(() => undefined);
  const listed = await rows.evaluateAll(nodes => nodes.map(node => (node.textContent ?? "").trim()));
  const wanted = language === "en" ? [
    "Shift + T: Two Pages",
    "F1: Keyboard Shortcuts",
    "Control + = (Windows/Linux) or Command + = (Apple): Zoom In",
    "Delete or Backspace: Delete Selection",
  ] : [
    "Umschalt + T: Doppelseiten",
    "F1: Tastenkürzel",
    "Strg + = (Windows/Linux) oder Command + = (Apple): Vergrößern",
    "Entf oder Rücktaste: Auswahl löschen",
  ];
  const translated = wanted.every(row => listed.includes(row));
  await pane.shot(`${language}-shortcuts-list`);
  await blur(pane);
  await pane.page.keyboard.press("Shift+T");
  const spreadOn = (await untilMarks(pane, found => found.green.count > 50 && Math.abs(found.red.top - found.green.top) < 3)).ok;
  await pane.page.keyboard.press("F1");
  await pause(pane);
  const closed = await rows.count() === 0;
  verdict(language, "F1 lists the shortcuts in this language, a listed one works and F1 closes the list", listed.length >= 29 && translated && spreadOn && closed, { rows: listed.length, translated, spreadOn, closed, listed: listed.slice(0, 40) });
});

const navigation = async (browser: Browser, language: Language) => {
  await withPane(browser, language, "empty-pages", join(folder, "empty-pages.pdf"), async pane => {
    const title = language === "en" ? "No pages" : "Keine Seiten";
    const insert = language === "en" ? "Insert page" : "Seite einfügen";
    const status = pane.page.locator('[data-ui-node-key="pdf-view-page-count"], [id$="/pdf-view-page-count"]').first();
    const inspector = pane.page.getByRole("heading", { name: title, exact: true });
    const rotation = pane.page.getByRole("textbox", { name: language === "en" ? "Rotation" : "Drehung", exact: true });
    const add = pane.page.getByRole("button", { name: insert, exact: true });
    const empty = await status.filter({ hasText: new RegExp(`^${title}$`, "u") })
      .waitFor({ state: "visible", timeout: 10_000 }).then(() => true, () => false);
    verdict(language, "zero-page document offers first-page insertion without phantom edits",
      empty && await inspector.isVisible() && await rotation.count() === 0 && await add.isEnabled(), {
        status: await status.textContent(), phantomRotation: await rotation.count(),
      });
    await add.click();
    const position = language === "en" ? "1 of 1" : "1 von 1";
    const inserted = await status.filter({ hasText: new RegExp(`^${position}$`, "u") })
      .waitFor({ state: "visible", timeout: 10_000 }).then(() => true, () => false);
    const read = await saved(pane, `${language}-first-page.pdf`, "page-count", "1");
    verdict(language, "the first inserted page is saved as one real page", inserted && await rotation.isVisible() && read.ok, { readers: read.output });
  }, false);
  await withPane(browser, language, "navigation", tools, async pane => {
  const casesPath = join(import.meta.dir, "pdf-page-navigation-cases.json");
  const cases = await Bun.file(casesPath).json() as { control: string; page: number; rotate: number | null; commit?: "Enter" | "Tab" }[];
  const pageName = language === "en" ? "Page" : "Seite";
  const pageCount = pane.page.locator('[data-ui-node-key="pdf-view-page-count"], [id$="/pdf-view-page-count"]').first();
  const heading = pane.page.locator('[data-ui-node-key="pdf-object-kind"], [id$="/pdf-object-kind"]').first();
  for (const step of cases) {
    if (step.control === "pdf-view-page") {
      if (!step.commit) throw Error("Page number case needs a commit key");
      const input = await uiControl(pane.page, step.control);
      await input.fill(String(step.page));
      await input.press(step.commit);
    } else if (step.control.startsWith("pdf-thumbnail-")) {
      await pane.page.getByRole("treeitem", { name: new RegExp(`^${pageName} ${step.page} / 4`, "u") }).click();
      const state = language === "en" ? "Selected" : "Ausgewählt";
      const selectedRow = pane.page.getByRole("treeitem", { name: new RegExp(`^${pageName} ${step.page} / 4 \\(\\d+x\\d+\\): ${state}$`, "u") });
      await selectedRow.waitFor({ state: "visible", timeout: 10_000 });
    } else {
      await (await uiControl(pane.page, step.control)).click();
    }
    const position = `${step.page} ${language === "en" ? "of" : "von"} 4`;
    const inspector = `${pageName} ${step.page}`;
    const reached = await pageCount.filter({ hasText: new RegExp(`^${position}$`, "u") })
      .waitFor({ state: "visible", timeout: 10_000 }).then(() => true, () => false);
    const aligned = await heading.filter({ hasText: new RegExp(`^${inspector}$`, "u") })
      .waitFor({ state: "visible", timeout: 10_000 }).then(() => true, () => false);
    const control = step.commit ? `${step.control} with ${step.commit}` : step.control;
    verdict(language, `${control} synchronizes the viewer and page inspector`, reached && aligned, {
      position: await pageCount.textContent(),
      heading: await heading.textContent(),
    });
    if (step.rotate !== null && reached && aligned) await fill(pane, "pdf-page-rotation", String(step.rotate));
  }
  const read = await saved(pane, `${language}-navigation-rotations.pdf`, "rotations", casesPath);
  verdict(language, "navigation edits rotate exactly the intended pages", read.ok, { readers: read.output });
  }, false);
};

const flows: Record<string, (browser: Browser, language: Language) => Promise<void>> = { selection, ink, crop, stamps, labels, font, signatures, spread, present, menu, shortcuts, navigation };
const steps = Object.fromEntries((["en", "de"] as const).flatMap(language => Object.entries(flows).map(([name, flow]) => [`${name}-${language}`, (browser: Browser) => flow(browser, language)])));
await runSteps(Object.keys(steps), steps);
