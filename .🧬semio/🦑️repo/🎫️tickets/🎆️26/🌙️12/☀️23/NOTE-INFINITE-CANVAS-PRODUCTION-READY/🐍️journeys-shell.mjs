/** 🐚️ Whole-site journeys: first visit, export and import of every format, persistence, two tabs, corrupt storage, languages,
 * dark mode, mobile touch, keyboard only, unsupported browser, offline and the opt-in ten-minute soak. */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { PNG } from "pngjs";
import { act, blockBox, blockElement, blocks, byId, canonical, canvasBox, canvasSelector, centre, chooseArgument, clearNote, deliver, deselect, drag, focusCanvas, fresh, insert, mod, openFile, openInsert, openInspector, palette, reachable, persisted, plain, ready, scene, select, settled, source, spot, stored, tool, until, url, utility } from "./🐍️journey-lib.mjs";
import { checkExport, exportFormats } from "./🐍️export-checks.mjs";
import { PIXELS } from "./🐍️journeys-editing.mjs";

const NOTE = "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const LABELS = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/💽️browser-documents/🗣️labels/🔣️.json";
const sample = (language) => source(`${NOTE}/📚️examples/🎬️demo-session/🖼️assets/🔣️sample-${language}.json`);
const origin = new URL(url).origin;
const lang = (page) => page.evaluate(() => document.documentElement.lang);
const RECORD_LANG = () => {
  window.__langAtStart = null;
  document.addEventListener("readystatechange", () => (window.__langAtStart ??= document.documentElement.getAttribute("lang") ?? ""), { once: true });
};

async function write(page, at, words) {
  const before = await blocks(page);
  const place = await openInsert(page, at);
  await page.locator('[data-ink-insert="text"]').click();
  if (place) await page.mouse.click(at.x, at.y);
  await page.locator(`${canvasSelector} [contenteditable=true]`).waitFor({ timeout: 8000 }).catch(async (error) => {
    throw new Error(`no text editor after placing at ${JSON.stringify(at)} (by ${place ? "corner button" : "context menu"}); blocks ${before.length} -> ${(await blocks(page)).length}: ${error.message.slice(0, 120)}`);
  });
  await page.keyboard.type(words);
  await page.keyboard.press(`${mod}+Enter`);
  return fresh(before, await until(page, (all) => all.some((block) => plain(block) === words)))[0];
}

const holds = async (page, words, timeout = 15000) => (await until(page, (all) => all.some((block) => plain(block) === words), timeout)).some((block) => plain(block) === words);

/** 📤️ Exports through the search entry and the staged form, returning the downloaded bytes. */
export async function exportAs(page, format, language, out, saveName) {
  await palette(page, language === "de" ? "Exportieren" : "Export", language === "de" ? /^Exportieren…/ : /^Export…/);
  await chooseArgument(page, /^Format/, format[language]);
  const pending = page.waitForEvent("download", { timeout: 60000 });
  await page.locator('[id^="command-"][id$="-execute"]').first().click();
  const download = await pending;
  const name = download.suggestedFilename();
  const path = join(out, saveName ?? name);
  await download.saveAs(path);
  return { name, bytes: readFileSync(path), path };
}

export const isNoteCoreUrl = url => /\/semio_hub_note_component\.core\d*\.wasm(?:\.gz\.bin)?$/u.test(new URL(url).pathname);

export const shell = {
  "find-long-text": {
    async run(page, { check }) {
      const fixture = source("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔎️ink-find/🔣️.json");
      await clearNote(page);
      const text = "x".repeat(fixture.prefixLength) + fixture.runs.join("");
      const block = await write(page, await spot(page, 0.3, 0.3), text);
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+f`);
      const input = page.getByRole("combobox").last();
      await input.waitFor({ timeout: 10000 });
      await input.fill(fixture.query);
      await input.fill("no-such-canvas-token");
      await page.waitForTimeout(300);
      check("a superseded full-text query does not expose its old target", await page.locator(`[data-command-item-id="${block.id}"]`).count() === 0);
      await input.fill(fixture.query);
      const match = page.locator(`[data-command-item-id="${block.id}"]`);
      await match.waitFor({ timeout: 15000 });
      check("Find locates the visible text beyond the preview", await match.count() === 1);
      await match.click();
      const target = page.locator(`${canvasSelector} [data-ink-block-id="${block.id}"]`);
      await target.waitFor({ state: "visible", timeout: 10000 });
      const inside = await target.evaluate(element => {
        const rect = element.getBoundingClientRect();
        return rect.bottom > 0 && rect.right > 0 && rect.top < innerHeight && rect.left < innerWidth;
      });
      check("selecting the full-text hit reveals its original block", inside, { id: block.id });
    },
  },

  "warm-core-reload": {
    options: { boot: false },
    async run(page, { check, context }) {
      let requests = 0;
      const countCoreRequest = request => {
        if (isNoteCoreUrl(request.url())) requests += 1;
      };
      context.on("request", countCoreRequest);
      try {
        await page.goto(url, { waitUntil: "domcontentloaded" });
        await ready(page, 30000);
        const cold = requests;
        check("a fresh browser downloaded a Note core", cold > 0, cold);
        await page.reload({ waitUntil: "domcontentloaded" });
        await ready(page, 30000);
        check("reload reused the persisted Note core", requests === cold, { cold, reload: requests - cold });
      } finally {
        context.off("request", countCoreRequest);
      }
    },
  },

  "first-visit": {
    options: { boot: false, initScript: RECORD_LANG },
    async run(page, { check, shot, requests, open }) {
      const html = await (await page.request.get(url)).text();
      check("the served page assumes no language", !/<html[^>]*\slang=/.test(html), html.slice(0, 200));
      check("the served page has title and description", html.includes("<title>semio note</title>") && html.includes('name="description"'));
      const at = await open();
      check("no lang attribute before boot", (await at.evaluate(() => window.__langAtStart)) === "", await at.evaluate(() => window.__langAtStart));
      check("lang follows the browser language after boot", (await lang(at)) === "en", await lang(at));
      check("the window title names the product", /semio note/i.test(await at.title()), await at.title());
      const want = sample("en");
      const all = await until(at, (now) => now.length >= want.blocks.length, 15000);
      check("the sample note is shown", want.blocks.every((block) => byId(all, block.id)), { missing: want.blocks.filter((block) => !byId(all, block.id)).map((block) => block.id), got: all.length });
      check("its title is readable on the canvas", await at.locator(canvasSelector).getByText(want.blocks[0].paragraphs[0].runs[0].text).first().isVisible());
      for (const [label, selector] of [["insert button", "[data-ink-insert-button]"], ["shortcut button", "[data-ink-help-button]"], ["title block", '[data-ink-block-id="sample-title"]']]) {
        const hit = await reachable(at, `${canvasSelector} ${selector}`);
        check(`the ${label} is not covered by window controls`, hit.ok, hit);
      }
      check("its widgets paint previews", (await at.locator(`${canvasSelector} [data-ink-preview]`).count()) >= 4, await at.locator(`${canvasSelector} [data-ink-preview]`).count());
      check("no interface key leaks into the page", !/\bui\.[a-z]+\.[a-zA-Z.]+/.test(await at.locator("body").innerText()), (await at.locator("body").innerText()).match(/\bui\.[a-z]+\.[a-zA-Z.]+/)?.[0]);
      check("every request stays on this host", requests.every((request) => !/^https?:/.test(request) || new URL(request).origin === origin), requests.filter((request) => /^https?:/.test(request) && new URL(request).origin !== origin));
      await shot(at, "first-visit");
    },
  },

  "export-all-formats": {
    async run(page, { check, out }) {
      const want = sample("en");
      await until(page, (now) => now.length >= want.blocks.length, 15000);
      const words = { pdf: ["Welcome"], svg: ["Welcome"], markdown: ["Welcome to semio note", "Research"], html: ["Welcome to semio note", "Research"], text: ["Welcome to semio note", "Research"], csv: ["Task", "Research"], tsv: ["Task", "Research"], json: ["Welcome to semio note"], dsl: ["sample-title"] };
      const sizes = {};
      for (const format of exportFormats()) {
        try {
          const file = await exportAs(page, format, "en", out);
          check(`${format.id} downloads with its extension`, file.name.endsWith(`.${format.extension}`), file.name);
          const result = await checkExport(format.id, file.bytes, words[format.id] ?? []);
          sizes[format.id] = { bytes: file.bytes.length, ...result };
          check(`${format.id} has valid bytes`, true, sizes[format.id]);
          if (format.id === "png") {
            const decoded = await page.evaluate(async (base64) => {
              const bitmap = await createImageBitmap(new Blob([Uint8Array.from(atob(base64), (c) => c.charCodeAt(0))], { type: "image/png" }));
              return [bitmap.width, bitmap.height];
            }, file.bytes.toString("base64"));
            check("the browser decodes the png at the same size", decoded[0] === result.width && decoded[1] === result.height && result.width >= 880, [decoded, result]);
          }
        } catch (error) {
          check(`${format.id} exports`, false, String(error.message).slice(0, 400));
          await page.keyboard.press("Escape");
        }
      }
      writeFileSync(join(out, "exports.json"), JSON.stringify(sizes, null, 2));
    },
  },

  "export-png-stroke": {
    async run(page, { check, out }) {
      await clearNote(page);
      await utility(page, "Pencil", "Stift");
      const start = await spot(page, 0.2, 0.6);
      await page.mouse.move(start.x, start.y);
      await page.mouse.down();
      for (let index = 1; index <= 24; index += 1) {
        await page.mouse.move(start.x + index * 12, start.y + Math.sin(index / 3) * 18);
      }
      await page.mouse.up();
      const drawn = await until(page, rows => rows.some(row => row.kind === "stroke"));
      const stroke = drawn.find(row => row.kind === "stroke");
      check("the real canvas contains the drawn stroke", (stroke?.points.length ?? 0) > 5);
      if (!stroke) return;
      await utility(page, "Direct", "Direkt");
      await page.mouse.click(start.x + 144, start.y + Math.sin(4) * 18);
      await (await tool(page, "ui.ink.colorRed")).click();
      await (await tool(page, "inkWidth")).selectOption("8");
      await settled(page);
      const styled = (await blocks(page)).find(row => row.id === stroke.id);
      check("the exported stroke is red and thick in the document", styled?.color[0] > 0.8 && styled?.color[2] < 0.3 && styled?.strokeWidth === 8);
      const format = exportFormats().find(row => row.id === "png");
      await deselect(page);
      const file = await exportAs(page, format, "en", out, "stroke.png");
      const image = PNG.sync.read(file.bytes);
      let count = 0;
      let first = image.width;
      let last = -1;
      for (let offset = 0; offset < image.data.length; offset += 4) {
        const red = image.data[offset];
        const green = image.data[offset + 1];
        const blue = image.data[offset + 2];
        const alpha = image.data[offset + 3];
        if (alpha < 128 || red < 170 || red - green < 55 || red - blue < 55) continue;
        const x = (offset / 4) % image.width;
        first = Math.min(first, x);
        last = Math.max(last, x);
        count += 1;
      }
      check("the downloaded PNG renders the red path across the canvas", count >= 32 && last - first >= 30, { count, span: Math.max(0, last - first) });
    },
  },

  "export-portable-name": {
    async run(page, { check, out }) {
      const fixture = source(`${NOTE}/🎮️commands/💾️save-download/🧪️tests/🔣️portable-stems.json`);
      const json = exportFormats().find((candidate) => candidate.id === "json");
      await openInspector(page);
      await deselect(page);
      const title = page.getByRole("textbox", { name: /Note title|Notiztitel/ }).first();
      const cases = fixture.filter(([name]) => name === "NuL.txt" || name === "lpt²" || Buffer.byteLength(name) > 255);
      for (const [index, [name, stem]] of cases.entries()) {
        const previous = await stored(page);
        await title.fill(name);
        await title.blur();
        await persisted(page, previous.digest);
        const current = (await scene(page)).document.title;
        check("the exported note retains the title", current === name, current);
        const file = await exportAs(page, json, "en", out, `case-${index}.note.json`);
        check("the download name uses the portable compound filename", file.name === `${stem}.note.json`, file.name);
        await page.keyboard.press("Escape");
      }
    },
  },

  "export-loss-notice": {
    async run(page, { check, out }) {
      const fixture = source(`${NOTE}/🎮️commands/💾️save-download/🧪️tests/🔣️export-completion.json`);
      const expected = fixture.notices.find((row) => row.id === "missing-image-en").notice;
      const json = exportFormats().find((candidate) => candidate.id === "json");
      const original = await exportAs(page, json, "en", out);
      const document = JSON.parse(original.bytes.toString("utf8"));
      await page.keyboard.press("Escape");
      document.blocks.push({
        kind: "image", id: "missing-export-picture", name: "Missing picture", x: 900, y: 0,
        width: 160, height: 120, rotation: 0, visible: true, locked: false, imageKey: "unavailable",
      });
      await act(page, "loadDocumentJson", { json: JSON.stringify(document) });
      const hasMissingPicture = (all) => all.some((block) => block.id === "missing-export-picture" && block.kind === "image");
      const loaded = await until(page, hasMissingPicture, 20000);
      check("the test document retains its unresolved picture", hasMissingPicture(loaded));
      if (!hasMissingPicture(loaded)) return;
      await settled(page);
      const notice = page.locator("[data-semio-transient-notice]").filter({ hasText: expected });
      for (const id of ["pdf", "png"]) {
        const format = exportFormats().find((candidate) => candidate.id === id);
        const file = await exportAs(page, format, "en", out);
        const result = await checkExport(id, file.bytes, id === "pdf" ? ["Welcome"] : []);
        check(`${id} still downloads a valid export`, true, result);
        const shown = await notice.waitFor({ state: "visible", timeout: 5000 }).then(() => true, () => false);
        check(`${id} announces the missing picture once`, shown && await notice.count() === 1);
        if (shown) await notice.first().getByRole("button").click();
      }
    },
  },

  "export-json-reimport": {
    async run(page, { check, out }) {
      await clearNote(page);
      await write(page, await spot(page, 0.3, 0.3), "round trip");
      await insert(page, "note.checklist", await spot(page, 0.65, 0.4));
      await insert(page, "table", await spot(page, 0.3, 0.7));
      await settled(page);
      const format = exportFormats().find((candidate) => candidate.id === "json");
      const file = await exportAs(page, format, "en", out);
      check("the downloaded filename declares the Note JSON format", file.name.endsWith(".note.json"), file.name);
      writeFileSync(join(out, "before-reimport.json"), file.bytes);
      const { id: _sourceId, ...expected } = JSON.parse(file.bytes.toString("utf8"));
      await page.keyboard.press("Escape");
      await clearNote(page);
      const empty = (await blocks(page)).length === 0;
      check("the original blocks are removed before opening the export", empty);
      if (!empty) return;
      await openFile(page, file.path);
      const imported = await until(page, (all) => all.length >= 3, 20000);
      check("opening the exported JSON recreates all three blocks", imported.length === 3, imported.map((block) => block.kind));
      if (imported.length !== 3) return;
      await settled(page);
      const roundTrip = await exportAs(page, format, "en", out);
      writeFileSync(join(out, "after-reimport.json"), roundTrip.bytes);
      const { id: _importId, ...actual } = JSON.parse(roundTrip.bytes.toString("utf8"));
      check("JSON reimport preserves the note’s document content", isDeepStrictEqual(actual, expected), Object.keys(expected).filter((key) => !isDeepStrictEqual(actual[key], expected[key])));
    },
  },

  "export-json-load-action": {
    optIn: true,
    async run(page, { check, out }) {
      const fixture = readFileSync(join(out, "..", "export-json-reimport", "before-reimport.json"), "utf8");
      const expected = JSON.parse(fixture);
      await clearNote(page);
      const before = await stored(page);
      await act(page, "loadDocumentJson", { json: fixture });
      const imported = await until(page, (items) => items.length === expected.blocks.length, 10000);
      check("the Note JSON loader restores the exported block kinds", isDeepStrictEqual(imported.map((block) => block.kind), expected.blocks.map((block) => block.kind)), imported.map((block) => block.kind));
      if (imported.length !== expected.blocks.length) return;
      const after = await persisted(page, before.digest, 10000);
      check("the loaded blocks reach device storage", Boolean(after.digest && after.digest !== before.digest));
    },
  },

  "import-every-type": {
    async run(page, { check, shot }) {
      await clearNote(page);
      const base64 = PIXELS.toString("base64");
      const cases = [
        ["plain text paste", "paste", { strings: { "text/plain": "pasted words" } }, (b) => b.kind === "text" && plain(b).includes("pasted words")],
        ["html paste", "paste", { strings: { "text/html": "<h1>Head</h1><p>Body <b>bold</b></p>", "text/plain": "Head\nBody bold" } }, (b) => JSON.stringify(b).includes("Head")],
        ["url paste", "paste", { strings: { "text/uri-list": "https://example.org/" } }, (b) => b.widget === "note.bookmark"],
        ["svg drop", "drop", { files: [{ name: "shape.svg", type: "image/svg+xml", text: '<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8"/></svg>' }] }, (b) => b.kind !== "text" && b.widget !== "note.file"],
        ["png drop", "drop", { files: [{ name: "dot.png", type: "image/png", base64 }] }, (b) => b.kind === "image"],
        ["jpeg drop", "drop", { files: [{ name: "dot.jpg", type: "image/jpeg", base64: "/9j/4AAQSkZJRgABAQEASABIAAD/2wBDAP//////////////////////////////////////////////////////////////////////////////////////wgALCAABAAEBAREA/8QAFBABAAAAAAAAAAAAAAAAAAAAAP/aAAgBAQABPxA=" }] }, (b) => b.kind === "image"],
        ["csv drop", "drop", { files: [{ name: "data.csv", type: "text/csv", text: "a,b\n1,2\n" }] }, (b) => b.kind === "table" || b.widget === "note.chart"],
        ["tsv drop", "drop", { files: [{ name: "data.tsv", type: "text/tab-separated-values", text: "a\tb\n1\t2\n" }] }, (b) => b.kind === "table" || b.widget === "note.chart"],
        ["markdown drop", "drop", { files: [{ name: "note.md", type: "text/markdown", text: "# Heading\n\nbody\n" }] }, (b) => JSON.stringify(b).includes("Heading")],
        ["html drop", "drop", { files: [{ name: "page.html", type: "text/html", text: "<!doctype html><p>from html</p>" }] }, (b) => JSON.stringify(b).includes("from html")],
        ["text file drop", "drop", { files: [{ name: "plain.txt", type: "text/plain", text: "from txt" }] }, (b) => JSON.stringify(b).includes("from txt")],
        ["dxf drop", "drop", { files: [{ name: "line.dxf", type: "image/vnd.dxf", text: "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n11\n50\n21\n50\n0\nENDSEC\n0\nEOF\n" }] }, (b) => b.kind === "stroke" || b.kind === "group"],
        ["source file drop", "drop", { files: [{ name: "main.rs", type: "text/plain", text: "fn main() {}" }] }, (b) => b.widget === "note.code"],
        ["audio drop", "drop", { files: [{ name: "tone.wav", type: "audio/wav", base64: "UklGRiQAAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA=" }] }, (b) => b.widget === "note.media"],
        ["unknown file drop", "drop", { files: [{ name: "blob.bin", type: "application/octet-stream", text: "raw" }] }, (b) => b.widget === "note.file"],
      ];
      for (const [label, type, payload, expected] of cases) {
        const before = await blocks(page);
        await deliver(page, type, payload, await spot(page, 0.5, 0.6));
        const made = fresh(before, await until(page, (all) => all.length > before.length, 8000));
        check(`${label} creates the matching block`, made.some(expected), made.map((b) => ({ kind: b.kind, widget: b.widget })));
        await focusCanvas(page);
        if (made.length) await page.keyboard.press(`${mod}+z`);
        await settled(page);
      }
      await shot(page, "imported");
    },
  },

  "persistence-reload": {
    async run(page, { check, shot, open }) {
      await clearNote(page);
      const before = (await stored(page)).digest;
      await write(page, await spot(page, 0.3, 0.3), "kept across reload");
      await insert(page, "note.checklist", await spot(page, 0.65, 0.4));
      const document = await settled(page);
      check("the edit reaches the device", (await persisted(page, before)).records > 0, await stored(page));
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      check("the text is there after a reload", await holds(page, "kept across reload"));
      check("the whole document is identical after a reload", (await settled(page)) === document);
      await shot(page, "reloaded");
      const other = await open();
      check("a new tab opens the same document", await holds(other, "kept across reload"));
    },
  },

  "close-right-after-edit": {
    async run(page, { check, shot, open }) {
      const notice = (target) => target.getByText(source(LABELS).en.reopenFailed).isVisible();
      await write(page, await spot(page, 0.5, 0.85), "typed and gone");
      await page.close();
      const next = await open();
      check("an edit made just before closing the tab survives", await holds(next, "typed and gone"), (await blocks(next)).map(plain).filter(Boolean));
      await next.waitForTimeout(12000);
      const start = byId(await blocks(next), "sample-sticky-a");
      const box = await blockBox(next, "sample-sticky-a");
      await drag(next, { x: box.x + 6, y: box.y + 6 }, { x: box.x + 96, y: box.y + 36 });
      const moved = byId(await until(next, (all) => byId(all, "sample-sticky-a").x !== start.x), "sample-sticky-a");
      check("the drag moved the note", moved.x !== start.x, [start.x, moved.x]);
      await next.close();
      const last = await open();
      check("a move made just before closing survives", byId(await until(last, (all) => byId(all, "sample-sticky-a")?.x === moved.x, 15000), "sample-sticky-a")?.x === moved.x, moved.x);
      await last.close();
      const quick = await open();
      await quick.waitForTimeout(3000);
      check("closing a tab seconds after opening it does not make the note unopenable", !(await notice(quick)) && (await holds(quick, "typed and gone")), { notice: await notice(quick), texts: (await blocks(quick)).map(plain).filter(Boolean) });
      await shot(quick, "reopened-quickly");
    },
  },

  "reopen-quickly": {
    async run(page, { check, shot, open, context }) {
      await write(page, await spot(page, 0.9, 0.6), "my own words");
      await persisted(page);
      const mine = async (target, label) => {
        const started = Date.now();
        const present = await holds(target, "my own words", 12000);
        const skipped = await target.locator("[data-semio-reopen-skipped], [data-semio-transient-notice]").allInnerTexts();
        check(label, present, { afterMs: Date.now() - started, notices: skipped, marks: await target.evaluate(() => Object.keys(localStorage).filter((key) => key.startsWith("semio.autosave")).map((key) => `${key}=${localStorage.getItem(key).slice(0, 80)}`)) });
        return present;
      };
      for (let round = 1; round <= 5; round += 1) {
        await page.reload({ waitUntil: "domcontentloaded" });
        await ready(page);
        if (!(await mine(page, `quick reload ${round} shows my note`))) await shot(page, `reload-${round}`);
      }
      let tab = page;
      for (let round = 1; round <= 4; round += 1) {
        await tab.close();
        tab = await open();
        if (!(await mine(tab, `quick close and reopen ${round} shows my note`))) await shot(tab, `reopen-${round}`);
      }
      await tab.reload();
      await ready(tab);
      const second = await open();
      await mine(second, "a second tab within 10 s shows my note");
      const third = await open();
      await mine(third, "a third tab shows my note");
      await shot(third, "third-tab");
      await context.pages().at(-1).waitForTimeout(100);
    },
  },

  "typing-before-arrival": {
    async run(page, { check, shot }) {
      await write(page, await spot(page, 0.9, 0.6), "my own words");
      await persisted(page);
      await page.addInitScript(() => {
        const timeline = (window.__timeline = []);
        let last = "";
        const look = () => {
          const blocks = document.querySelectorAll("[data-ink-block-id]");
          const state = !document.querySelector("[data-ink-insert-button]") ? "no canvas" : [...blocks].some((block) => block.textContent.includes("my own words")) ? "my note" : blocks.length ? "other content" : "empty canvas";
          if (state !== last) timeline.push([Math.round(performance.now()), (last = state)]);
          requestAnimationFrame(look);
        };
        requestAnimationFrame(look);
      });
      const windows = [];
      for (let round = 0; round < 3; round += 1) {
        await page.reload({ waitUntil: "domcontentloaded" });
        await ready(page);
        await holds(page, "my own words", 15000);
        await page.waitForTimeout(500);
        const timeline = await page.evaluate(() => window.__timeline);
        const usable = timeline.find(([, state]) => state !== "no canvas");
        const arrived = timeline.find(([, state]) => state === "my note");
        windows.push({ timeline, ms: usable && arrived ? arrived[0] - usable[0] : null });
      }
      check("the canvas never shows something else before the stored note", windows.every((entry) => entry.ms === 0), windows);
      await page.reload({ waitUntil: "domcontentloaded" });
      await page.locator(`${canvasSelector} [data-ink-insert-button]`).waitFor({ timeout: 60000 });
      const early = { shownMyNote: (await blocks(page)).some((block) => plain(block) === "my own words") };
      const at = await spot(page, 0.9, 0.3);
      const place = await openInsert(page, at);
      await page.locator('[data-ink-insert="text"]').click();
      if (place) await page.mouse.click(at.x, at.y);
      const editor = page.locator(`${canvasSelector} [contenteditable=true]`);
      early.editorOpened = await editor.waitFor({ timeout: 1500 }).then(() => true, () => false);
      await page.keyboard.type("typed early", { delay: 120 });
      early.editorStillOpen = (await editor.count()) === 1;
      early.shownWhileTyping = (await blocks(page)).map(plain).filter((text) => text === "my own words" || text === "typed early");
      await page.keyboard.press(`${mod}+Enter`);
      await shot(page, "typed-early");
      await page.waitForTimeout(8000);
      early.after = (await blocks(page)).map(plain).filter((text) => text === "my own words" || text === "typed early");
      early.notices = await page.locator("[data-semio-reopen-skipped], [data-semio-transient-notice], [data-semio-tab-conflict]").allInnerTexts();
      check("words typed right at start and the stored note are both there", early.after.length === 2, early);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      await page.waitForTimeout(6000);
      const stored = (await blocks(page)).map(plain);
      check("after the next reload my note is still the one shown", stored.includes("my own words"), stored.filter(Boolean));
    },
  },

  "refused-then-edit": {
    async run(page, { check, shot, expect }) {
      await clearNote(page);
      await write(page, await spot(page, 0.2, 0.2), "before refusal");
      const text = "word ".repeat(20000);
      await deliver(page, "paste", { strings: { "text/plain": text } });
      await page.waitForTimeout(8000);
      const accepted = (await blocks(page)).some((block) => plain(block).length > 90000);
      const told = await page.locator("[data-semio-transient-notice]").allInnerTexts();
      check("100 KB pasted at once is taken, or the person is told why not", accepted || told.length > 0, { accepted, told });
      expect(/OwnershipLimit|notice /);
      let editable = false;
      try {
        await write(page, await spot(page, 0.8, 0.85), "after refusal");
        editable = await holds(page, "after refusal");
      } catch {}
      check("an edit works right after the refused command", editable, (await blocks(page)).length);
      await shot(page, "after-refusal");
    },
  },

  "undo-after-reload": {
    async run(page, { check, shot }) {
      await clearNote(page);
      const states = [await settled(page)];
      for (const [index, words] of ["first", "second"].entries()) {
        await write(page, await spot(page, 0.2 + index * 0.35, 0.3), words);
        states.push(await settled(page));
      }
      await focusCanvas(page);
      await page.keyboard.press("Shift+ArrowRight");
      states.push(await settled(page));
      await persisted(page);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      await holds(page, "second");
      await deselect(page);
      const texts = async () => (await blocks(page)).map(plain).join("|");
      const want = states.at(-2);
      await page.keyboard.press(`${mod}+z`);
      check("one undo after a reload takes back the last edit exactly", (await settled(page)) === want, await texts());
      for (let index = 0; index < 4; index += 1) await page.keyboard.press(`${mod}+z`);
      await settled(page);
      check("further undos reach the empty note", (await blocks(page)).length === 0, await texts());
      for (let index = 0; index < 5; index += 1) await page.keyboard.press(`${mod}+Shift+z`);
      await settled(page);
      check("redo brings everything back after a reload", (await texts()) === "first|second", await texts());
      await shot(page, "undo-after-reload");
    },
  },

  "undo-two-tabs": {
    async run(page, { check, open }) {
      await clearNote(page);
      await write(page, await spot(page, 0.2, 0.3), "tab one");
      await persisted(page);
      const second = await open();
      await holds(second, "tab one");
      await write(second, await spot(second, 0.6, 0.3), "tab two");
      await page.bringToFront();
      await holds(page, "tab two");
      await deselect(page);
      await page.keyboard.press(`${mod}+z`);
      await page.waitForTimeout(4000);
      const texts = async (target) => (await blocks(target)).map(plain).filter(Boolean);
      check("undo in tab one takes back tab one's own edit only", JSON.stringify(await texts(page)) === JSON.stringify(["tab two"]), await texts(page));
      check("the second tab keeps its edit, once", (await texts(second)).filter((text) => text === "tab two").length === 1, await texts(second));
    },
  },

  "title-close-guard": {
    async run(page, { check, open }) {
      await openInspector(page);
      await deselect(page);
      const title = page.getByRole("textbox", { name: /Note title|Notiztitel/ }).first();
      await title.click();
      await page.keyboard.press(`${mod}+a`);
      await page.keyboard.type("Close guard title", { delay: 60 });
      let dialogType = null;
      page.once("dialog", async (dialog) => { dialogType = dialog.type(); await dialog.dismiss(); });
      await page.close({ runBeforeUnload: true });
      await new Promise((resolve) => setTimeout(resolve, 1000));
      check("closing a dirty title asks before leaving", dialogType === "beforeunload", dialogType);
      check("cancelling the close keeps the page open", !page.isClosed());
      if (page.isClosed()) return;
      await page.waitForTimeout(5000);
      check("the title commits after cancelling close", (await scene(page)).document.title === "Close guard title", (await scene(page)).document.title);
      await page.close();
      const next = await open();
      await next.waitForTimeout(3000);
      check("a later new tab opens the saved title", (await scene(next)).document.title === "Close guard title", (await scene(next)).document.title);
    },
  },

  "inspector-live-target": {
    async run(page, { check }) {
      await clearNote(page);
      const first = await insert(page, "table", await spot(page, 0.25, 0.3));
      const second = await insert(page, "table", await spot(page, 0.7, 0.6));
      await openInspector(page);
      await select(page, first.id);
      const field = () => page.locator('[id$="note-inspector.name.input"]').first();
      await field().click();
      await page.keyboard.press(`${mod}+a`);
      await page.keyboard.type("First draft", { delay: 50 });
      await select(page, second.id);
      await page.waitForTimeout(5000);
      const document = await blocks(page);
      check("changing selection does not rename the second block", byId(document, second.id)?.name === "Table", byId(document, second.id)?.name);
      check("the second inspector shows its own value", (await field().inputValue()) === "Table", await field().inputValue());
      check("the first name commits to the first block", byId(document, first.id)?.name === "First draft", byId(document, first.id)?.name);
    },
  },

  "inspector-draft-target": {
    async run(page, { check }) {
      await clearNote(page);
      const first = await insert(page, "table", await spot(page, 0.25, 0.3));
      const second = await insert(page, "table", await spot(page, 0.7, 0.6));
      await persisted(page);
      await openInspector(page);
      await select(page, first.id);
      const field = () => page.locator('[id$="note-inspector.name.input"]').first();
      await field().click();
      await page.keyboard.press(`${mod}+a`);
      await page.keyboard.type("First draft", { delay: 50 });
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      await openInspector(page);
      await select(page, second.id);
      await page.waitForTimeout(5000);
      const document = await blocks(page);
      check("a draft for the first block never renames the second", byId(document, second.id)?.name === "Table", byId(document, second.id)?.name);
      check("the other inspector does not show the first block draft", (await field().inputValue()) === "Table", await field().inputValue());
    },
  },

  "inspector-draft-recovery": {
    async run(page, { check }) {
      await clearNote(page);
      const table = await insert(page, "table", await spot(page, 0.3, 0.3));
      await openInspector(page);
      await select(page, table.id);
      const field = () => page.locator('[id$="note-inspector.name.input"]').first();
      await field().click();
      await page.keyboard.press(`${mod}+a`);
      await page.keyboard.type("Plan", { delay: 90 });
      await page.waitForTimeout(2200);
      await page.keyboard.type(" B", { delay: 90 });
      await page.waitForTimeout(2200);
      await page.keyboard.type(" final", { delay: 60 });
      const checkpoint = await page.evaluate(() => Object.keys(sessionStorage).filter((key) => key.startsWith("semio.text-draft.v1:")).map((key) => JSON.parse(sessionStorage.getItem(key))).find((entry) => entry.draft === "Plan B final"));
      check("the checkpoint follows the accepted interim value", checkpoint?.base === "Plan B", { checkpoint, keys: await page.evaluate(() => Object.keys(sessionStorage).filter((key) => key.startsWith("semio.text-draft.v1:"))) });
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      await openInspector(page);
      await select(page, table.id);
      await page.waitForTimeout(5000);
      check("reopening the inspector recovers the pending name", (await field().inputValue()) === "Plan B final", await field().inputValue());
      check("the recovered name is committed", byId(await blocks(page), table.id)?.name === "Plan B final", byId(await blocks(page), table.id)?.name);
    },
  },

  "published-draft-undo": {
    async run(page, { check }) {
      await clearNote(page);
      const table = await insert(page, "table", await spot(page, 0.3, 0.3));
      const originalName = table.name;
      const before = await persisted(page);
      const renamed = "Published rename before undo";
      const field = () => page.locator('[id$="note-inspector.name.input"]').first();
      const checkpointMatches = (target) => target.evaluate((draft) => Object.keys(sessionStorage)
        .filter((key) => key.startsWith("semio.text-draft.v1:"))
        .some((key) => JSON.parse(sessionStorage.getItem(key))?.draft === draft), renamed);
      await openInspector(page);
      await select(page, table.id);
      await field().fill(renamed);
      check("the unsaved field creates a checkpoint", await checkpointMatches(page));
      await focusCanvas(page);
      const changed = await until(page, (items) => byId(items, table.id)?.name === renamed);
      check("the rename is published", byId(changed, table.id)?.name === renamed);
      const saved = await persisted(page, before.digest);
      check("publishing the rename retires its checkpoint", !(await checkpointMatches(page)));
      await page.keyboard.press(mod + "+z");
      const undone = await until(page, (items) => byId(items, table.id)?.name === originalName);
      check("undo restores the original name", byId(undone, table.id)?.name === originalName);
      await persisted(page, saved.digest);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      await openInspector(page);
      await select(page, table.id);
      check("the inspector does not replay the undone name", await field().inputValue() === originalName && !(await checkpointMatches(page)));
    },
  },

  "text-field-commit": {
    async run(page, { check, shot, open }) {
      await clearNote(page);
      const table = await insert(page, "table", await spot(page, 0.3, 0.3));
      await openInspector(page);
      const field = (id) => page.locator(`[id$="${id}"]`).first();
      await select(page, table.id);
      await field("note-inspector.name.input").click();
      await page.keyboard.press(`${mod}+a`);
      await page.keyboard.type("Plan ", { delay: 90 });
      await page.waitForTimeout(2200);
      check("a field commits after a pause while it keeps focus", byId(await blocks(page), table.id).name.startsWith("Plan"), byId(await blocks(page), table.id).name);
      await page.keyboard.type("B", { delay: 90 });
      await page.waitForTimeout(2200);
      check("typing on does not jump the caret", (await field("note-inspector.name.input").inputValue()) === "Plan B", await field("note-inspector.name.input").inputValue());
      await page.keyboard.type(" final", { delay: 60 });
      const checkpoint = await page.evaluate(() => Object.keys(sessionStorage).filter((key) => key.startsWith("semio.text-draft.v1:")).map((key) => JSON.parse(sessionStorage.getItem(key))).find((entry) => entry.draft === "Plan B final"));
      check("the pending inspector draft follows the last accepted value", checkpoint?.base === "Plan B", checkpoint);
      await persisted(page, "", 1500).catch(() => {});
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      const name = async (target) => byId(await until(target, (all) => byId(all, table.id)?.name === "Plan B final", 12000), table.id)?.name;
      check("an inspector field typed right before a reload is kept", (await name(page)) === "Plan B final", await name(page));
      await page.locator('[id$="note-inspector.title.input"], [id$="note-inspector.document.title.input"]').first().waitFor({ timeout: 100 }).catch(() => {});
      await openInspector(page);
      await deselect(page);
      const title = page.getByRole("textbox", { name: /Note title|Notiztitel/ }).first();
      await title.click({ timeout: 8000 });
      await page.keyboard.press(`${mod}+a`);
      await page.keyboard.type("My title", { delay: 60 });
      await page.close();
      const next = await open();
      const shown = async () => (await scene(next)).document.title;
      await next.waitForTimeout(5000);
      check("a note title typed right before closing is kept", (await shown()) === "My title", await shown());
      const box = await blockBox(next, table.id);
      await next.mouse.dblclick(box.x + box.width / 6, box.y + box.height / 2);
      await next.locator("#ink-table-cell-editor").waitFor({ timeout: 8000 });
      await next.keyboard.type("cell text", { delay: 60 });
      await next.reload({ waitUntil: "domcontentloaded" });
      await ready(next);
      await next.waitForTimeout(4000);
      const cell = byId(await blocks(next), table.id).rows[0][0].content;
      check("a table cell typed right before a reload is kept", cell === "cell text", cell);
      await shot(next, "fields");
    },
  },

  "two-tabs": {
    async run(page, { check, shot, open, context }) {
      await write(page, await spot(page, 0.5, 0.85), "from tab one");
      await persisted(page);
      const second = await open();
      check("the second tab shows the first tab's edit", await holds(second, "from tab one"));
      await write(second, await spot(second, 0.3, 0.9), "from tab two");
      await persisted(second);
      await page.bringToFront();
      const updated = await holds(page, "from tab two", 10000);
      const warned = await page.locator("[data-semio-tab-conflict]").isVisible().catch(() => false);
      check("the first tab updates or says it is outdated", updated || warned, { updated, warned });
      await shot(page, "first-tab");
      await deselect(page);
      await write(page, await spot(page, 0.7, 0.55), "one again");
      await page.waitForTimeout(3000);
      const conflict = await page.locator("[data-semio-tab-conflict]").isVisible().catch(() => false);
      await page.waitForTimeout(12000);
      const third = await context.newPage();
      await third.goto(url);
      await ready(third);
      await holds(third, "from tab two", 20000);
      const kept = (await blocks(third)).map(plain).filter(Boolean);
      check("nothing stored is lost", kept.includes("from tab one") && kept.includes("from tab two"), kept);
      check("the last edit is stored, or the tab says it is not and offers it", kept.includes("one again") || conflict, { conflict, kept });
      if (conflict) {
        const download = page.waitForEvent("download", { timeout: 15000 });
        await page.locator("[data-semio-tab-conflict] button").first().click();
        check("the outdated tab can export its version", Boolean(await download));
      }
    },
  },

  "corrupt-archive": {
    async run(page, { check, shot, expect, open, context }) {
      await write(page, await spot(page, 0.5, 0.85), "soon unreadable");
      check("something is stored", (await persisted(page)).records > 0);
      await page.close();
      const fixtureUrl = new URL("__archive_fixture__", url).href;
      await context.route(fixtureUrl, (route) => route.fulfill({ contentType: "text/html", body: "<!doctype html><title>Archive fixture</title>" }));
      page = await open({ at: fixtureUrl, boot: false });
      const damaged = await page.evaluate(async () => {
        const database = await new Promise((resolve) => {
          const request = indexedDB.open("semio.backbone");
          request.onsuccess = () => resolve(request.result);
        });
        const transaction = database.transaction("documents", "readwrite");
        const store = transaction.objectStore("documents");
        let count = 0;
        store.openCursor().onsuccess = (event) => {
          const cursor = event.target.result;
          if (!cursor) return;
          if (JSON.stringify(cursor.key).includes("/autosave/")) {
            const value = cursor.value;
            const garbage = new TextEncoder().encode("not an archive");
            if (value.archive || value.mirror?.staged?.archive) {
              if (value.archive) value.archive = garbage;
              if (value.mirror?.staged?.archive) value.mirror.staged.archive = garbage;
              cursor.update(value);
              count += 1;
            }
          }
          cursor.continue();
        };
        await new Promise((resolve) => (transaction.oncomplete = resolve));
        database.close();
        return count;
      });
      check("the stored archive is damaged", damaged > 0, damaged);
      expect(/notice .*(could not be reopened|nicht wieder geöffnet)/);
      await page.goto(url, { waitUntil: "domcontentloaded" });
      const text = source(LABELS).en.reopenFailed;
      const notice = page.getByText(text).first();
      const warned = notice.waitFor({ timeout: 30000 }).then(() => true, () => false);
      await ready(page);
      check("a notice says the document could not be reopened", await warned);
      check("the app still boots with an editable note", Boolean((await scene(page))?.document));
      await write(page, await spot(page, 0.5, 0.9), "works again");
      check("editing works after the failure", await holds(page, "works again"));
      const kept = await page.evaluate(async () => {
        const database = await new Promise((resolve) => {
          const request = indexedDB.open("semio.backbone");
          request.onsuccess = () => resolve(request.result);
        });
        const request = database.transaction("documents").objectStore("documents").getAll();
        const values = await new Promise((resolve) => (request.onsuccess = () => resolve(request.result)));
        database.close();
        return values.some((value) => new TextDecoder().decode(value.mirror?.staged?.archive ?? value.archive ?? new Uint8Array()) === "not an archive");
      });
      check("the unreadable bytes are kept", kept);
      await shot(page, "corrupt");
    },
  },

  german: {
    options: { context: { locale: "de-DE" } },
    async run(page, { check, shot, out }) {
      check("lang is de", (await lang(page)) === "de", await lang(page));
      const want = sample("de");
      const all = await until(page, (now) => now.length >= want.blocks.length, 15000);
      check("the German sample note is shown", all.some((block) => plain(block) === want.blocks[0].paragraphs[0].runs[0].text), all.map(plain).filter(Boolean));
      check("the insert button is labelled in German", /Einfügen|Block/i.test(await page.locator(`${canvasSelector} [data-ink-insert-button]`).getAttribute("aria-label")), await page.locator(`${canvasSelector} [data-ink-insert-button]`).getAttribute("aria-label"));
      await page.locator(`${canvasSelector} [data-ink-insert-button]`).click();
      const menu = await page.locator('[role="menu"]').innerText();
      check("the insert menu is German", /Haftnotiz/.test(menu) && !/Sticky note/.test(menu), menu);
      await page.keyboard.press("Escape");
      await select(page, want.blocks[0].id);
      const labels = await page.locator('[role="toolbar"] [data-ink-tool]').evaluateAll((items) => items.map((item) => item.getAttribute("aria-label") ?? item.textContent));
      check("the toolbar is German", labels.some((label) => /Fett/.test(label)) && !labels.includes("Bold"), labels);
      check("no interface key leaks", !/\bui\.[a-z]+\.[a-zA-Z.]+/.test(await page.locator("body").innerText()));
      try {
        const file = await exportAs(page, exportFormats().find((format) => format.id === "markdown"), "de", out);
        check("export works through the German entries", file.bytes.toString("utf8").includes("Willkommen"), file.name);
      } catch (error) {
        check("export works through the German entries", false, String(error.message).slice(0, 300));
      }
      await shot(page, "german");
    },
  },

  "no-default-language": {
    options: { boot: false, context: { locale: "fr-FR" } },
    async run(page, { check, shot }) {
      await page.goto(url);
      const picker = page.locator('[data-slot="shell-locale-picker"]');
      check("an unsupported browser language is asked, not assumed", await picker.waitFor({ timeout: 60000 }).then(() => true, () => false));
      await shot(page, "picker");
      await picker.locator('[data-locale="de"]').click();
      await ready(page);
      check("the chosen language is applied", (await lang(page)) === "de", await lang(page));
      await page.reload();
      await ready(page);
      check("and remembered", (await lang(page)) === "de" && (await picker.count()) === 0);
    },
  },

  "dark-mode": {
    options: { context: { colorScheme: "dark" } },
    async run(page, { check, shot }) {
      const luminance = async () => {
        const image = PNG.sync.read(await page.locator(canvasSelector).screenshot());
        const values = [];
        for (let at = 0; at < image.data.length; at += 4 * 97) values.push((0.2126 * image.data[at] + 0.7152 * image.data[at + 1] + 0.0722 * image.data[at + 2]) / 255);
        values.sort((a, b) => a - b);
        return { median: values[Math.floor(values.length / 2)], high: values[Math.floor(values.length * 0.995)] };
      };
      await until(page, (now) => now.length >= 10, 15000);
      const dark = await luminance();
      check("the system dark preference gives a dark canvas", dark.median < 0.35, dark);
      check("content still stands out", dark.high - dark.median > 0.35, dark);
      await shot(page, "dark");
      await page.emulateMedia({ colorScheme: "light" });
      await page.waitForTimeout(1500);
      check("it follows the system back to light", (await luminance()).median > 0.65, await luminance());
    },
  },

  "mobile-touch": {
    options: { context: { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true, deviceScaleFactor: 3 } },
    async run(page, { check, shot, context }) {
      const cdp = await context.newCDPSession(page);
      const touch = (type, points) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
      const gesture = async (from, to, steps = 10) => {
        await touch("touchStart", from);
        for (let index = 1; index <= steps; index += 1) await touch("touchMove", from.map(([x, y], n) => [x + ((to[n][0] - x) * index) / steps, y + ((to[n][1] - y) * index) / steps]));
        await touch("touchEnd", []);
        await page.waitForTimeout(500);
      };
      check("the page does not scroll sideways", (await page.evaluate(() => document.documentElement.scrollWidth)) <= 390);
      const box = await canvasBox(page);
      check("the canvas gets most of the screen", box.width >= 360 && box.height >= 500, box);
      await shot(page, "mobile-first");
      const camera = () => page.locator(`${canvasSelector} [data-ink-world]`).first().evaluate((world) => {
        const matrix = new DOMMatrix(getComputedStyle(world).transform);
        return { x: Math.round(matrix.e), y: Math.round(matrix.f), zoom: Math.round(matrix.a * 1000) / 1000 };
      });
      const empty = () => page.locator(`${canvasSelector} [data-ink-world]`).first().evaluate((world) => {
        const canvas = world.parentElement;
        const frame = canvas.getBoundingClientRect();
        for (let y = frame.top + 140; y < frame.bottom - 160; y += 24)
          for (let x = frame.left + 60; x < frame.right - 160; x += 24) {
            const clear = [[0, 0], [130, 0], [0, 60], [130, 60]].every(([dx, dy]) => document.elementFromPoint(x + dx, y + dy) === canvas);
            if (clear) return { x, y };
          }
        return null;
      });
      const before = await camera();
      const free = await empty();
      check("there is empty canvas to touch", Boolean(free), free);
      await gesture([[free.x, free.y]], [[free.x + 120, free.y + 50]]);
      check("one finger on empty canvas pans", (await camera()).x - before.x > 80, [before, await camera()]);
      const panned = await camera();
      await gesture([[box.x + 140, box.y + 350], [box.x + 240, box.y + 350]], [[box.x + 90, box.y + 350], [box.x + 290, box.y + 350]]);
      check("a pinch zooms", (await camera()).zoom > panned.zoom * 1.5, [panned, await camera()]);
      await page.locator(`${canvasSelector} [data-ink-insert-button]`).tap();
      await page.locator('[data-ink-insert="note.sticky"]').tap();
      const count = (await blocks(page)).length;
      const target = await empty();
      await page.touchscreen.tap(target.x + 20, target.y + 20);
      const all = await until(page, (now) => now.length > count);
      check("a tap places a sticky note", all.length === count + 1);
      const note = all.at(-1);
      await settled(page);
      const at = await blockBox(page, note.id);
      await gesture([[at.x + 20, at.y + 8]], [[at.x + 80, at.y + 90]]);
      check("a finger drags the note", byId(await blocks(page), note.id).x !== note.x, [note.x, byId(await blocks(page), note.id).x]);
      const size = await page.locator('[data-ink-tool="delete"]').first().boundingBox();
      check("toolbar targets are at least 40 px", size && size.width >= 40 && size.height >= 40, size);
      const bar = await page.locator('[role="toolbar"]').first().boundingBox();
      check("the toolbar stays on screen", bar.x >= 0 && bar.x + bar.width <= 390, bar);
      const corner = await page.locator(`${canvasSelector} [data-ink-insert-button]`).boundingBox();
      check("the insert button is a touch target", corner.width >= 40 && corner.height >= 40, corner);
      await shot(page, "mobile-edited");
      await page.locator('[data-ink-tool="delete"]').first().tap();
      check("a tap on delete removes it", (await until(page, (now) => now.length === count)).length === count);
      const checkbox = page.locator(`${canvasSelector} [data-ink-region^="check:"]`).first();
      if (await checkbox.isVisible()) {
        await gesture([[box.x + 90, box.y + 350], [box.x + 290, box.y + 350]], [[box.x + 140, box.y + 350], [box.x + 240, box.y + 350]]);
        const spotOnBlock = await checkbox.boundingBox();
        check("the checklist control is on screen", spotOnBlock.x >= box.x && spotOnBlock.x + spotOnBlock.width <= box.x + box.width && spotOnBlock.y >= box.y && spotOnBlock.y + spotOnBlock.height <= box.y + box.height, spotOnBlock);
        const state = JSON.stringify((await blocks(page)).find((block) => block.id === "sample-checklist"));
        const had = (await blocks(page)).length;
        await page.locator(`${canvasSelector} [data-ink-insert-button]`).tap();
        await page.locator('[data-ink-insert="note.sticky"]').tap();
        await page.touchscreen.tap(spotOnBlock.x + spotOnBlock.width / 2, spotOnBlock.y + spotOnBlock.height / 2);
        await page.waitForTimeout(3000);
        check("while placing, a tap on a block's control places the new block and leaves the control alone", (await blocks(page)).length === had + 1 && JSON.stringify((await blocks(page)).find((block) => block.id === "sample-checklist")) === state, { blocks: [had, (await blocks(page)).length], spotOnBlock });
      }
    },
  },

  "keyboard-only": {
    async run(page, { check, shot }) {
      const focused = () => page.evaluate(() => {
        const element = document.activeElement;
        const ring = element ? getComputedStyle(element, "::after") : null;
        return { ring: ring && { content: ring.content, width: ring.borderTopWidth, style: ring.borderTopStyle, color: ring.borderTopColor }, tag: element?.tagName, label: element?.getAttribute("aria-label"), canvas: Boolean(element?.closest('[data-surface-id*="note-composite"]')), block: element?.getAttribute("data-ink-block-id"), outline: element ? getComputedStyle(element).outlineStyle !== "none" || getComputedStyle(element).boxShadow !== "none" || Boolean(ring && ring.content !== "none" && ring.content !== "normal" && ring.borderTopStyle !== "none" && parseFloat(ring.borderTopWidth) > 0 && ring.visibility === "visible" && Number(ring.opacity) > 0) : false };
      });
      let reached = false;
      for (let index = 0; index < 80 && !reached; index += 1) {
        await page.keyboard.press("Tab");
        reached = (await focused()).canvas;
      }
      check("Tab reaches the canvas", reached, await focused());
      check("focus is visible", (await focused()).outline, await focused());
      const count = (await blocks(page)).length;
      await page.keyboard.press("/");
      const insertMenu = page.locator("[data-ink-insert-menu]");
      check("slash opens the insert menu", await insertMenu.count() === 1);
      await page.keyboard.press("Escape");
      const canvasActive = await page.evaluate(() => document.activeElement?.matches('[role="application"][data-surface-id*="note-composite"]') === true);
      check("Escape closes the insert menu and returns focus to the canvas", await insertMenu.count() === 0 && canvasActive);
      await page.keyboard.press("/");
      await insertMenu.waitFor({ timeout: 5000 });
      await page.keyboard.press("Enter");
      await page.locator("[contenteditable=true]").waitFor({ timeout: 8000 });
      await page.keyboard.type("by keyboard");
      await page.keyboard.press(`${mod}+Enter`);
      check("a text block is written without a pointer", await holds(page, "by keyboard"));
      const id = (await blocks(page)).find((block) => plain(block) === "by keyboard").id;
      const x = byId(await blocks(page), id).x;
      await page.keyboard.press("ArrowRight");
      check("arrows move the focused block", byId(await until(page, (all) => byId(all, id).x !== x), id).x > x);
      await page.keyboard.press("F10");
      check("F10 reaches the toolbar", await page.evaluate(() => Boolean(document.activeElement?.closest('[role="toolbar"]'))));
      await page.keyboard.press("Escape");
      check("Escape on the toolbar returns focus to the canvas", (await focused()).canvas && (await focused()).tag === "DIV", await focused());
      await page.keyboard.press("Delete");
      check("delete removes it", (await until(page, (all) => all.length === count)).length === count);
      await page.keyboard.press(`${mod}+z`);
      check("undo brings it back", (await until(page, (all) => all.length === count + 1)).length === count + 1);
      const dialog = page.getByRole("dialog");
      const canvas = page.locator('[role="application"][data-surface-id*="note-composite"]');
      await page.keyboard.press("?");
      await dialog.waitFor({ timeout: 5000 });
      check("? shows the shortcuts", await dialog.count() === 1);
      await page.keyboard.press("Escape");
      await dialog.waitFor({ state: "hidden", timeout: 5000 });
      check("dismissing shortcuts from the canvas restores its focus", await dialog.count() === 0 && await canvas.evaluate((element) => element === document.activeElement));
      const help = page.locator("[data-ink-help-button]");
      await help.focus();
      await page.keyboard.press("Enter");
      await dialog.locator(":focus").waitFor({ timeout: 5000 });
      check("opening shortcuts from its button focuses the dialog", await dialog.evaluate((element) => element.contains(document.activeElement)));
      await page.keyboard.press("Shift+Tab");
      check("reverse Tab keeps focus in the shortcuts", await dialog.evaluate((element) => element.contains(document.activeElement)));
      await page.keyboard.press("Enter");
      await dialog.waitFor({ state: "hidden", timeout: 5000 });
      check("closing shortcuts restores their opening button", await dialog.count() === 0 && await help.evaluate((element) => element === document.activeElement));
      await page.keyboard.press("Escape");
      check("Escape from the palette returns focus to the canvas", await canvas.evaluate(element => element === document.activeElement));
      if (!(await canvas.evaluate(element => element === document.activeElement))) throw new Error("keyboard focus did not return to the canvas");
      const subsetWords = ["by keyboard", "keyboard subset second", "keyboard subset third"];
      for (const words of subsetWords.slice(1)) {
        await page.keyboard.press("/");
        await insertMenu.waitFor({ timeout: 5000 });
        await page.keyboard.press("Enter");
        await page.locator("[contenteditable=true]").waitFor({ timeout: 8000 });
        await page.keyboard.type(words);
        await page.keyboard.press(`${mod}+Enter`);
        if (!(await holds(page, words))) throw new Error(`keyboard insert did not retain ${words}`);
      }
      const beforeGroup = (await scene(page)).document;
      const created = subsetWords.map(words => beforeGroup.blocks.find(block => plain(block) === words));
      if (created.some(block => !block)) throw new Error("keyboard subset blocks are missing");
      const ordered = [...created].sort((a, b) => Math.round(a.y / 24) - Math.round(b.y / 24) || a.x - b.x || beforeGroup.blocks.indexOf(a) - beforeGroup.blocks.indexOf(b));
      const [first, middle, third] = ordered.map(block => block.id);
      await page.keyboard.press("Escape");
      await page.waitForFunction(selector => JSON.parse(window.__inkProps(selector)?.node.inkCanvas?.selectionJson || "[]").length === 0, canvasSelector, { timeout: 8000 });
      const advance = async key => {
        const previous = (await focused()).block;
        await page.keyboard.press(key);
        await page.waitForFunction(previous => document.activeElement?.getAttribute("data-ink-block-id") !== previous && document.activeElement?.hasAttribute("data-ink-block-id"), previous, { timeout: 8000 });
      };
      for (let steps = 0; steps <= beforeGroup.blocks.length && (await focused()).block !== first; steps += 1) await advance("Tab");
      if ((await focused()).block !== first) throw new Error("keyboard traversal did not reach the first subset block");
      await page.waitForFunction(({ selector, id }) => JSON.stringify(JSON.parse(window.__inkProps(selector)?.node.inkCanvas?.selectionJson || "[]")) === JSON.stringify([id]), { selector: canvasSelector, id: first }, { timeout: 8000 });
      for (let steps = 0; steps <= beforeGroup.blocks.length && (await focused()).block !== third; steps += 1) await advance(`${mod}+ArrowRight`);
      if ((await focused()).block !== third) throw new Error("focus-only traversal did not reach the third subset block");
      check("focus-only traversal preserves the first selection", isDeepStrictEqual((await scene(page)).selection, [first]));
      await page.keyboard.press("Shift+Space");
      await page.waitForFunction(({ selector, ids }) => {
        const selected = JSON.parse(window.__inkProps(selector)?.node.inkCanvas?.selectionJson || "[]");
        return selected.length === ids.length && ids.every(id => selected.includes(id));
      }, { selector: canvasSelector, ids: [first, third] }, { timeout: 8000 });
      const selected = (await scene(page)).selection;
      check("keyboard selection contains the first and third, not the middle", selected.length === 2 && selected.includes(first) && selected.includes(third) && !selected.includes(middle), selected);
      await page.keyboard.press(`${mod}+g`);
      const grouped = await until(page, all => all.some(block => block.kind === "group" && block.children?.length === 2 && [first, third].every(id => block.children.some(child => child.id === id))));
      const group = grouped.find(block => block.kind === "group" && block.children?.length === 2 && [first, third].every(id => block.children.some(child => child.id === id)));
      const afterGroup = (await scene(page)).document;
      check("keyboard grouping contains exactly the nonadjacent subset", Boolean(group) && afterGroup.blocks.some(block => block.id === middle) && !group.children.some(child => child.id === middle), group?.children?.map(child => child.id));
      let returned = await canvas.evaluate(element => element === document.activeElement);
      for (let steps = 0; steps < 200 && !returned; steps += 1) {
        await page.keyboard.press("Tab");
        await page.waitForTimeout(25);
        returned = await canvas.evaluate(element => element === document.activeElement);
      }
      check("keyboard navigation returns to the canvas after grouping", returned, await focused());
      if (!returned) throw new Error("keyboard could not restore canvas focus after grouping");
      await page.keyboard.press(`${mod}+z`);
      const deadline = Date.now() + 8000;
      while (Date.now() < deadline && !(await scene(page)).document.blocks.some(block => block.id === first)) await page.waitForTimeout(100);
      const undone = (await scene(page)).document;
      check("keyboard undo restores the three original blocks", [first, middle, third].every(id => undone.blocks.some(block => block.id === id)) && !undone.blocks.some(block => block.id === group?.id), undone.blocks.map(block => block.id));
      const unnamed = await page.locator("button, [role=button], input, select, textarea").evaluateAll((elements) => elements.filter((element) => element.offsetParent && !element.getAttribute("aria-label") && !element.getAttribute("aria-labelledby") && !element.getAttribute("title") && !element.textContent.trim() && !element.labels?.length).map((element) => element.outerHTML.slice(0, 160)));
      check("every visible control has a name", unnamed.length === 0, unnamed.slice(0, 5));
      await shot(page, "keyboard");
    },
  },

  "unsupported-browser": {
    options: { boot: false, initScript: () => { delete WebAssembly.Suspending; } },
    async run(page, { check, shot, expect }) {
      expect(/notice /);
      for (const [label, languages] of [["en-US", 1], ["fr-FR", 2]]) {
        await page.addInitScript((value) => Object.defineProperty(navigator, "languages", { configurable: true, get: () => [value] }), label);
        await page.goto(url);
        const alert = page.locator("main[role=alert]");
        check(`${label}: a notice explains the browser is unsupported`, await alert.waitFor({ timeout: 30000 }).then(() => true, () => false));
        check(`${label}: it speaks ${languages === 1 ? "the reader's language" : "both offered languages"}`, (await alert.locator("section").count()) === languages, await alert.innerText().catch(() => ""));
        check(`${label}: nothing else boots`, (await page.locator("[data-surface-id]").count()) === 0);
        await shot(page, `unsupported-${label}`);
      }
    },
  },

  "checkpoint-storage-unavailable": {
    optIn: true,
    options: {
      boot: false,
      initScript: () => Object.defineProperty(globalThis, "sessionStorage", {
        configurable: true,
        get() {
          const error = new DOMException("Session storage is blocked", "SecurityError");
          Error.captureStackTrace?.(error);
          throw error;
        },
      }),
    },
    async run(page, { check }) {
      await page.goto(url, { waitUntil: "domcontentloaded" });
      await ready(page, 15000);
      await clearNote(page);
      const text = "Note text with session storage blocked";
      const before = await stored(page);
      await write(page, await spot(page, 0.3, 0.3), text);
      const saved = await until(page, (items) => items.some((block) => plain(block) === text));
      const block = saved.find((item) => plain(item) === text);
      check("the canvas stays editable when checkpoint storage is unavailable", Boolean(block));
      check("the edit is saved on the device", (await persisted(page, before.digest)).records > 0);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page, 15000);
      const reopened = await until(page, (items) => items.some((item) => item.id === block?.id));
      check("reload restores the same saved block without session storage", reopened.some((item) => item.id === block?.id && plain(item) === text));
    },
  },

  "device-mark-storage-unavailable": {
    optIn: true,
    options: {
      boot: false,
      initScript: () => Object.defineProperty(globalThis, "localStorage", {
        configurable: true,
        get() {
          const error = new DOMException("Device mark storage is blocked", "SecurityError");
          Error.captureStackTrace?.(error);
          throw error;
        },
      }),
    },
    async run(page, { check }) {
      await page.goto(url, { waitUntil: "domcontentloaded" });
      await ready(page, 15000);
      await clearNote(page);
      const before = await stored(page);
      const text = "Note edit without device mark storage";
      const block = await write(page, await spot(page, 0.3, 0.3), text);
      check("the editor accepts an edit when device mark storage is unavailable", Boolean(block));
      check("the edit is saved on the device", (await persisted(page, before.digest)).records > 0);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page, 15000);
      const restored = await until(page, (items) => items.some((item) => item.id === block?.id));
      check("the same tab reopens the saved note", restored.some((item) => item.id === block?.id && plain(item) === text));
    },
  },

  "offline-after-load": {
    async run(page, { check, shot, context, requests, out, expect }) {
      await page.waitForTimeout(5000);
      await context.setOffline(true);
      const before = requests.length;
      await clearNote(page);
      await write(page, await spot(page, 0.3, 0.3), "written offline");
      const placements = [["note.checklist", 0.12, 0.44], ["note.chart", 0.55, 0.39], ["note.kanban", 0.12, 0.73], ["math", 0.74, 0.69]];
      for (const [kind, x, y] of placements) check(`${kind} inserts offline`, Boolean(await insert(page, kind, await spot(page, x, y))));
      await focusCanvas(page);
      try {
        const file = await exportAs(page, exportFormats().find((format) => format.id === "pdf"), "en", out);
        check("PDF export works offline", file.bytes.subarray(0, 5).toString() === "%PDF-", file.name);
      } catch (error) {
        check("PDF export works offline", false, String(error.message).slice(0, 300));
      }
      const wanted = requests.slice(before).filter((request) => /^https?:/.test(request));
      check("nothing needed the network", wanted.length === 0, wanted.slice(0, 10));
      await persisted(page);
      await shot(page, "offline");
      await context.setOffline(false);
      expect(/requestfailed .*ERR_INTERNET_DISCONNECTED/);
      await page.reload();
      await ready(page);
      check("the offline edit is there after reconnect and reload", await holds(page, "written offline"));
    },
  },

  soak: {
    optIn: true,
    async run(page, { check, out, context }) {
      const minutes = Number(process.env.SEMIO_SOAK_MINUTES ?? 10);
      const cdp = await context.newCDPSession(page);
      const heap = async () => {
        await cdp.send("HeapProfiler.collectGarbage");
        const { usedSize } = await cdp.send("Runtime.getHeapUsage");
        return { mb: Math.round(usedSize / 1048576), elements: await page.evaluate(() => document.getElementsByTagName("*").length), blocks: (await blocks(page)).length };
      };
      let seed = 1;
      const random = () => ((seed = (seed * 48271) % 2147483647), seed / 2147483647);
      const at = () => spot(page, 0.05 + random() * 0.85, 0.08 + random() * 0.75);
      const kinds = ["text", "math", "table", "note.sticky", "note.checklist", "note.shape"];
      const moves = [
        async () => insert(page, kinds[Math.floor(random() * kinds.length)], await at()),
        async () => drag(page, await at(), await at()),
        async () => page.mouse.wheel(random() * 400 - 200, random() * 400 - 200),
        async () => page.keyboard.press(`${mod}+z`),
        async () => page.keyboard.press(`${mod}+Shift+z`),
        async () => page.keyboard.press("Delete"),
        async () => page.keyboard.press(`${mod}+d`),
        async () => {
          await utility(page, "Pencil", "Stift");
          await drag(page, await at(), await at(), { steps: 25 });
          await utility(page, "Direct", "Direkt");
        },
      ];
      const samples = [];
      const start = Date.now();
      let steps = 0;
      let next = 0;
      let errors = 0;
      while (Date.now() - start < minutes * 60000) {
        if (Date.now() - start >= next) {
          samples.push({ second: Math.round((Date.now() - start) / 1000), steps, ...(await heap()) });
          console.log(JSON.stringify(samples.at(-1)));
          next += 30000;
        }
        try {
          if ((await blocks(page)).length > 150) await clearNote(page);
          await moves[Math.floor(random() * moves.length)]();
          await page.keyboard.press("Escape");
        } catch {
          errors += 1;
        }
        steps += 1;
      }
      await clearNote(page);
      samples.push({ second: Math.round((Date.now() - start) / 1000), steps, ...(await heap()) });
      writeFileSync(join(out, "heap.json"), JSON.stringify(samples, null, 2));
      const warm = samples[Math.min(4, samples.length - 1)];
      check("edits keep working for the whole run", errors < steps * 0.02, { errors, steps });
      check("heap growth after warm-up stays under 50 MB and 50%", samples.at(-1).mb - warm.mb < Math.max(50, warm.mb * 0.5), { warm, end: samples.at(-1) });
      await write(page, await spot(page, 0.5, 0.5), "still alive");
      check("the app still answers", await holds(page, "still alive"));
    },
  },
};
