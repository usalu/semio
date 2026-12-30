import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, firstPaperBounds, fixtures, out, runSteps, session, verdicts } from "./journey-kit.ts";

/** 🧑‍🤝‍🧑 Sweep of what a user expects of a PDF editor beyond single actions, in English and German: measured open, first page, edit and save, dark mode, phone and tablet widths, keyboard alone, export and print, a password-protected file, redaction, bookmarks and layers, text edited in place, and moving and resizing with the pointer.
 * Saved files are read by pymupdf and pypdf (`oracle-experience.py`), the screen by its canvas and the Text layer tab.
 * Usage: as `pdf-pane-journey.ts`, after `python -I experience-fixture.py "$PDF_JOURNEY_FIXTURES/experience"`.
 * @see ./experience-fixture.py */
type Language = "en" | "de";
type Pane = Awaited<ReturnType<typeof session>>;
const folder = join(fixtures, "experience");
const plain = join(folder, "experience.pdf");
const locked = join(folder, "experience-locked.pdf");
const locale = (language: Language) => language === "en" ? "en-US" : "de-DE";
const oracle = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "oracle-experience.py"), ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: run.exitCode === 0, output: `${run.stdout}${run.stderr}`.slice(-1200) }; };
const words = {
  en: { opened: "shell.documentTransfer.file-opened|", pageOf: (page: number) => `Page ${page} / 3`, redact: "Apply redactions?", redactSubmit: "Apply redactions", password: "Password required", outline: "Chapter Gamma", layer: /Notes/u },
  de: { opened: "shell.documentTransfer.file-opened|", pageOf: (page: number) => `Seite ${page} / 3`, redact: "Schwärzungen anwenden?", redactSubmit: "Schwärzungen anwenden", password: "Passwort erforderlich", outline: "Chapter Gamma", layer: /Notes/u },
};
const verdict = (language: Language, step: string, pass: boolean, evidence: Record<string, unknown>) => verdicts.push({ step: `${language}: ${step}`, pass, evidence });
const pause = (pane: Pane, ms = 1500) => pane.page.waitForTimeout(ms);
const saveAs = (pane: Pane, name: string) => pane.save(name).then(saved => ({ ...saved, error: undefined as string | undefined }), error => ({ path: "", suggested: "", pressed: "failed", bytes: new Uint8Array(), error: String(error).slice(0, 200) }));
const painted = (pane: Pane) => pane.page.evaluate(() => [...document.querySelectorAll("canvas")].some(canvas => canvas.width > 200 && canvas.height > 200 && canvas.getContext("2d")?.getImageData(canvas.width >> 1, canvas.height >> 1, 1, 1).data[3] === 255));

/** 🖱️ The CSS point of a PDF point (bottom-left origin) on the first page. */
async function paperPoint(pane: Pane, x: number, y: number) {
  const paper = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(firstPaperBounds);
  if (!paper) throw new Error("the first rendered page has no measurable paper bounds");
  return { x: paper.left + x * paper.zoom, y: paper.top + (792 - y) * paper.zoom };
}

async function withPane(browser: Browser, language: Language, step: string, work: (pane: Pane) => Promise<void>, viewport?: { width: number; height: number }) {
  const pane = await session(browser, locale(language), `${step}-${language}`, viewport);
  try {
    await work(pane);
    consoleVerdict(`${language} ${step}`, pane);
  } finally { await pane.context.close(); }
}

const opening = async (pane: Pane, language: Language, path: string) => {
  const result = await pane.open(path);
  return { ...result, ok: result.notice.startsWith(words[language].opened) };
};

const timings = (browser: Browser, language: Language) => withPane(browser, language, "timings", async pane => {
  const measure = async <T>(work: () => Promise<T>) => { const started = performance.now(); const value = await work(); return { value, ms: Math.round(performance.now() - started) }; };
  const blank = await pane.canvasHash();
  const opened = await measure(() => opening(pane, language, plain));
  const first = await measure(async () => { for (const deadline = Date.now() + 30_000; JSON.stringify(await pane.canvasHash()) === JSON.stringify(blank) && Date.now() < deadline;) await pause(pane, 50); return painted(pane); });
  const edited = await measure(() => pane.insertText("Timed edit", "1"));
  const saved = await measure(() => saveAs(pane, `${language}-timed.pdf`));
  const read = saved.value.bytes.byteLength > 0 ? oracle("text", saved.value.path, "1", "Timed edit") : { ok: false, output: saved.value.error ?? "" };
  await pane.shot(`${language}-timings`);
  verdict(language, "open, first page, edit and save complete and are measured", opened.value.ok && first.value && edited.value.visible && read.ok, { openMs: opened.ms, firstPageMs: opened.ms + first.ms, editMs: edited.value.visibleAfterMs, saveMs: saved.ms, reader: read.output });
});

const dark = (browser: Browser, language: Language) => withPane(browser, language, "dark", async pane => {
  await opening(pane, language, plain);
  await pane.page.emulateMedia({ colorScheme: "light" });
  await pause(pane);
  const luminance = () => pane.page.evaluate(() => {
    const context = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d")!;
    context.fillStyle = getComputedStyle(document.querySelector("[data-window-frame-border], [data-slot]")!).backgroundColor;
    context.fillRect(0, 0, 1, 1);
    const [red, green, blue] = context.getImageData(0, 0, 1, 1).data;
    return (0.2126 * red! + 0.7152 * green! + 0.0722 * blue!) / 255;
  });
  const light = await luminance();
  await pane.page.emulateMedia({ colorScheme: "dark" });
  await pause(pane);
  const night = await luminance();
  const paper = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(firstPaperBounds);
  await pane.shot(`${language}-dark`);
  verdict(language, "dark mode darkens the workspace and keeps the paper white", light > 0.5 && night < 0.35 && paper !== null, { light, night, paper });
});

const widths = (browser: Browser, language: Language, name: string, viewport: { width: number; height: number }) => withPane(browser, language, name, async pane => {
  await pane.page.setViewportSize({ width: 1600, height: 1000 });
  const opened = await opening(pane, language, plain);
  await pane.page.setViewportSize(viewport);
  await pause(pane);
  const tab = pane.page.locator('[role="tab"][id$="-pdf.page"]').first();
  if (await tab.count() > 0 && await tab.getAttribute("aria-selected") !== "true") await tab.click();
  await pause(pane, 3000);
  const layout = await pane.page.evaluate(() => ({ overflow: document.documentElement.scrollWidth - window.innerWidth, canvas: [...document.querySelectorAll("canvas")].map(canvas => canvas.getBoundingClientRect()).reduce((best, box) => Math.max(best, box.width), 0), offscreen: [...document.querySelectorAll("button")].filter(button => { const box = button.getBoundingClientRect(); return box.width > 0 && (box.left < -1 || box.right > window.innerWidth + 1); }).length }));
  const shown = await painted(pane);
  await pane.shot(`${language}-${name}`);
  verdict(language, `${name} width shows the page without sideways scrolling`, opened.ok && shown && layout.overflow <= 1 && layout.canvas >= viewport.width * 0.5, { opened: opened.notice, viewport, ...layout, shown });
}, viewport);

const keyboard = (browser: Browser, language: Language) => withPane(browser, language, "keyboard", async pane => {
  await opening(pane, language, plain);
  await pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  const stops: { name: string; visible: boolean }[] = [];
  for (let index = 0; index < 60; index++) {
    await pane.page.keyboard.press("Tab");
    const stop = await pane.page.evaluate(() => {
      const element = document.activeElement as HTMLElement;
      const box = element.getBoundingClientRect();
      return { name: (element.getAttribute("aria-label") ?? element.textContent ?? element.tagName).trim().slice(0, 60), body: element === document.body, x: Math.max(0, box.x - 4), y: Math.max(0, box.y - 4), width: box.width + 8, height: box.height + 8 };
    });
    let visible = stop.body;
    if (!stop.body && stop.width > 8 && stop.height > 8) {
      const clip = { x: stop.x, y: stop.y, width: stop.width, height: stop.height };
      const focused = await pane.page.screenshot({ clip });
      await pane.page.evaluate(() => (document.activeElement as HTMLElement).blur());
      visible = !focused.equals(await pane.page.screenshot({ clip }));
    }
    stops.push({ name: stop.name, visible });
  }
  const hidden = stops.filter(stop => !stop.visible);
  verdict(language, "Tab reaches many controls and every stop shows focus", new Set(stops.map(stop => stop.name)).size >= 20 && hidden.length === 0, { distinct: new Set(stops.map(stop => stop.name)).size, hidden: hidden.slice(0, 10), stops: stops.slice(0, 20) });
  await pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  const before = JSON.stringify(await pane.canvasHash());
  await pane.page.keyboard.press("PageDown");
  await pause(pane);
  const down = await pane.shows(words[language].pageOf(2));
  verdict(language, "PageDown turns the page without the pointer", down && JSON.stringify(await pane.canvasHash()) !== before, { down });
});

const exportAndPrint = (browser: Browser, language: Language) => withPane(browser, language, "export", async pane => {
  await opening(pane, language, plain);
  await pane.insertText("Exported marker", "1");
  const download = await Promise.all([pane.page.waitForEvent("download", { timeout: 90_000 }), pane.press("exportMediaFile")]).then(([file]) => file, () => null);
  let exported = { ok: false, output: "no download" };
  if (download) { const path = join(out, `${language}-export.pdf`); await download.saveAs(path); exported = oracle("text", path, "1", "Exported marker"); }
  verdict(language, "Export PDF File downloads a readable PDF with the edit", exported.ok, { suggested: download?.suggestedFilename(), reader: exported.output });
  await pane.page.evaluate(() => {
    const seen: { pages: number }[] = [];
    Object.defineProperty(window, "__printed", { value: seen });
    new MutationObserver(records => { for (const node of records.flatMap(record => [...record.addedNodes])) if (node instanceof HTMLIFrameElement && node.hasAttribute("data-host-print")) { node.addEventListener("load", () => seen.push({ pages: node.contentDocument?.querySelectorAll("img").length ?? 0 }), { once: true, capture: true }); } }).observe(document.body, { childList: true, subtree: true });
  });
  await pane.act("print-document", { extra: "" }).catch(() => undefined);
  const printed = await pane.page.waitForFunction(() => (window as unknown as { __printed: { pages: number }[] }).__printed.length > 0, undefined, { timeout: 60_000 }).then(() => pane.page.evaluate(() => (window as unknown as { __printed: { pages: number }[] }).__printed), () => []);
  verdict(language, "Print hands one sheet per page to the browser", printed[0]?.pages === 3, { printed });
});

const protectedFile = (browser: Browser, language: Language) => withPane(browser, language, "password", async pane => {
  const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser"), pane.press("openArtifactFile")]);
  await chooser.setFiles(locked);
  const prompt = pane.page.getByRole("dialog", { name: words[language].password });
  const secret = prompt.locator('input[name="secret"][type="password"]');
  const asked = await secret.waitFor({ state: "visible", timeout: 60_000 }).then(() => true, () => false);
  let readable = false;
  if (asked) {
    await secret.fill("user");
    await secret.press("Enter");
    await prompt.waitFor({ state: "hidden", timeout: 60_000 }).catch(() => undefined);
    await pause(pane, 8000);
    await pane.showTab("pdf.text-layer");
    await pause(pane, 3000);
    readable = (await pane.pageText()).includes("Alpha body");
  }
  await pane.shot(`${language}-password`);
  verdict(language, "a protected PDF asks for its password and then shows its text", asked && readable, { asked, readable, notices: await pane.notices() });
});

const redaction = (browser: Browser, language: Language) => withPane(browser, language, "redaction", async pane => {
  await opening(pane, language, plain);
  const marked = await pane.act("create-annotation", { page: "1", object: "redact", text: "x", x: "60", y: "690", width: "200", height: "34", red: "0", green: "0", blue: "0" });
  await pause(pane);
  await pane.press("apply-redactions");
  const dialog = pane.page.getByRole("dialog", { name: words[language].redact });
  const asked = await dialog.waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false);
  if (asked) await dialog.getByRole("button", { name: words[language].redactSubmit, exact: true }).click();
  await pause(pane, 5000);
  const saved = await saveAs(pane, `${language}-redacted.pdf`);
  const gone = saved.bytes.byteLength > 0 ? oracle("absent", saved.path, "Alpha body") : { ok: false, output: saved.error ?? "" };
  const kept = saved.bytes.byteLength > 0 ? oracle("text", saved.path, "2", "Beta body") : gone;
  await pane.shot(`${language}-redaction`);
  verdict(language, "applying a redaction asks first and removes the text from the saved file", asked && gone.ok && kept.ok, { marked, asked, removed: gone.output, kept: kept.output, notices: await pane.notices() });
});

const navigation = (browser: Browser, language: Language) => withPane(browser, language, "navigation", async pane => {
  await opening(pane, language, plain);
  await pane.showTab("pdf.outline");
  await pane.page.getByRole("treeitem", { name: words[language].outline }).first().press("Enter").catch(() => pane.page.getByText(words[language].outline, { exact: true }).first().click());
  const jumped = await pane.shows(words[language].pageOf(3));
  await pane.shot(`${language}-outline`);
  verdict(language, "a bookmark goes to its page", jumped, { jumped });
  await pane.press("previous-page");
  await pane.press("previous-page");
  await pause(pane);
  const before = JSON.stringify(await pane.canvasHash());
  await pane.showTab("pdf.layers");
  await pane.page.getByRole("treeitem", { name: words[language].layer }).or(pane.page.getByRole("checkbox", { name: words[language].layer })).or(pane.page.getByRole("switch", { name: words[language].layer })).first().click();
  await pause(pane, 3000);
  const changed = JSON.stringify(await pane.canvasHash()) !== before;
  await pane.shot(`${language}-layers`);
  verdict(language, "switching a layer off repaints the page", changed, { changed });
});

const inPlaceText = (browser: Browser, language: Language) => withPane(browser, language, "textedit", async pane => {
  await opening(pane, language, plain);
  await pause(pane, 3000);
  const at = await paperPoint(pane, 100, 706);
  await pane.page.mouse.dblclick(at.x, at.y);
  const field = pane.page.locator("input[data-canvas-text-edit]");
  const opened = await field.waitFor({ state: "visible", timeout: 15_000 }).then(() => true, () => false);
  if (opened) { await field.fill("Rewritten body"); await field.press("Enter"); }
  await pause(pane, 3000);
  const saved = await saveAs(pane, `${language}-textedit.pdf`);
  const read = saved.bytes.byteLength > 0 ? oracle("text", saved.path, "1", "Rewritten body") : { ok: false, output: saved.error ?? "" };
  await pane.shot(`${language}-textedit`);
  verdict(language, "a double click edits text in place and the file keeps it", opened && read.ok, { opened, reader: read.output });
});

const pointer = (browser: Browser, language: Language) => withPane(browser, language, "pointer", async pane => {
  await opening(pane, language, plain);
  await pause(pane, 3000);
  const drag = async (from: { x: number; y: number }, to: { x: number; y: number }) => {
    await pane.page.mouse.move(from.x, from.y);
    await pane.page.mouse.down();
    await pane.page.mouse.move(to.x, to.y, { steps: 12 });
    await pane.page.mouse.up();
    await pause(pane, 3000);
  };
  const centre = await paperPoint(pane, 152, 442);
  await pane.page.mouse.click(centre.x, centre.y);
  await pause(pane);
  await drag(centre, await paperPoint(pane, 252, 392));
  const moved = await saveAs(pane, `${language}-moved.pdf`);
  const moveRead = moved.bytes.byteLength > 0 ? oracle("rect", moved.path, "1", "172", "350", "332", "450") : { ok: false, output: moved.error ?? "" };
  await pane.shot(`${language}-pointer-moved`);
  verdict(language, "dragging a shape moves it and the file keeps the new place", moveRead.ok, { reader: moveRead.output });
  await drag(await paperPoint(pane, 332, 342), await paperPoint(pane, 372, 302));
  const resized = await saveAs(pane, `${language}-resized.pdf`);
  const sizeRead = resized.bytes.byteLength > 0 ? oracle("rect", resized.path, "1", "172", "350", "372", "490") : { ok: false, output: resized.error ?? "" };
  await pane.shot(`${language}-pointer-resized`);
  verdict(language, "dragging a handle resizes the shape and the file keeps the new size", sizeRead.ok, { reader: sizeRead.output });
});

const flows: Record<string, (browser: Browser, language: Language) => Promise<void>> = {
  timings, dark, phone: (browser, language) => widths(browser, language, "phone", { width: 390, height: 844 }), tablet: (browser, language) => widths(browser, language, "tablet", { width: 820, height: 1180 }),
  keyboard, export: exportAndPrint, password: protectedFile, redaction, navigation, textedit: inPlaceText, pointer,
};
const steps = Object.fromEntries((["en", "de"] as const).flatMap(language => Object.entries(flows).map(([name, flow]) => [`${name}-${language}`, (browser: Browser) => flow(browser, language)])));
await runSteps(Object.keys(steps), steps);
