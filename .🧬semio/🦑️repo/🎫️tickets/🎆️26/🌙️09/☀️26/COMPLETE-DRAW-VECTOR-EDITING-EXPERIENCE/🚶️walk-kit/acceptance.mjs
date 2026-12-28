/** ✅️ Walks single Draw journeys in en and de against a served editor, judges each in the exported document and writes `../✅️acceptance.md`. */
import assert from "node:assert/strict";
import { execSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { assertOneBrowserStore } from "./one-browser-store.mjs";
import { registerBasics } from "./basics.mjs";

const GESTURE_GAP_MS = 1500;

const kit = dirname(fileURLToPath(import.meta.url)), ticket = dirname(kit), repo = resolve(kit, "../../../../../../../..");
/** 🗣️ Labels and words come from the sources of the served build when `SEMIO_RELEASE_SOURCE` names them; the walk itself is this one. */
const words = resolve(process.env.SEMIO_RELEASE_SOURCE || repo);
const drawing = join(words, "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing");
const editor = join(drawing, "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const browserTests = join(repo, "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const scratch = process.argv.includes("--out") ? resolve(process.argv[process.argv.indexOf("--out") + 1]) : undefined;
const out = scratch ?? join(ticket, "🗑️generated/acceptance"), table = join(scratch ?? ticket, "✅️acceptance.md"), stateFile = join(out, process.argv.includes("--shard") ? `state-${process.argv[process.argv.indexOf("--shard") + 1]}.json` : "state.json");
const source = path => readFileSync(path, "utf8");
const terminology = source(join(editor, "🗣️terminology/🦀️.rs")), manifest = source(join(editor, "🛂️manifest/🦀️.rs"));
const fixture = JSON.parse(source(join(browserTests, "🧭️journeys.json"))), shared = JSON.parse(source(join(words, "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔣️.json")));
const locales = ["en", "de"], mod = process.platform === "darwin" ? "Meta" : "Control";
const args = process.argv.slice(2);
const flag = (name, fallback) => { const index = args.indexOf(name); return index < 0 ? fallback : args[index + 1]; };
const timeout = Number(flag("--timeout", "30000")), bootTimeout = Number(flag("--boot-timeout", "120000"));

//#region 🔖️Labels
const at = locale => locales.indexOf(locale) + 1;
const term = (key, locale) => {
  const match = terminology.match(new RegExp(`\\b${key}: native_en "((?:[^"\\\\]|\\\\.)*)", native_de "((?:[^"\\\\]|\\\\.)*)"`));
  assert(match, `Terminology no longer declares ${key}`);
  return match[at(locale)];
};
const man = (kind, id, locale) => {
  const match = manifest.match(new RegExp(`${kind}\\(\\s*"${id}",\\s*(?:semio_ui_locale::)?LocalizedLabel::native\\(\\s*"([^"]*)"\\s*,\\s*"([^"]*)"`));
  assert(match, `Manifest no longer declares ${kind} ${id}`);
  return match[at(locale)];
};
const utilityName = (id, locale) => man("drawing_utility", id, locale);
const commandName = (id, locale) => man("bounded_catalog", id, locale);
//#endregion 🔖️Labels

//#region 🔖️Document
const all = document => { const list = [], walk = layers => { for (const layer of layers ?? []) { list.push(layer); walk(layer.kind === "group" ? layer.children : []); } }; walk(document.layers); return list; };
const ids = document => document.layers.map(layer => layer.id);
const byId = (document, id) => { const layer = all(document).find(layer => layer.id === id); assert(layer, `Layer ${id} is gone`); return layer; };
const local = layer => {
  if (layer.rect) return [layer.rect.x, layer.rect.y, layer.rect.width, layer.rect.height].map(Number);
  if (layer.ellipse) { const { cx, cy, rx, ry } = layer.ellipse; return [cx - rx, cy - ry, 2 * rx, 2 * ry].map(Number); }
  const points = layer.line ? [[layer.line.x1, layer.line.y1], [layer.line.x2, layer.line.y2]] : layer.polygon?.points ?? (layer.segments ?? []).flatMap(segment => segment.to ? [segment.to] : []);
  assert(points.length, `Layer ${layer.id} has no geometry`);
  const xs = points.map(point => Number(point[0])), ys = points.map(point => Number(point[1]));
  return [Math.min(...xs), Math.min(...ys), Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)];
};
const box = layer => {
  const [x, y, width, height] = local(layer), t = layer.transform, sx = Number(t.scaleX), sy = Number(t.scaleY);
  return { x: Number(t.x) + Math.min(x * sx, (x + width) * sx), y: Number(t.y) + Math.min(y * sy, (y + height) * sy), w: width * Math.abs(sx), h: height * Math.abs(sy) };
};
const centreX = b => b.x + b.w / 2, centreY = b => b.y + b.h / 2;
const near = (left, right, tolerance = 0.51) => Math.abs(left - right) <= tolerance;
const colour = (value, hex) => Array.isArray(value) && [1, 3, 5].every((offset, channel) => near(Number(value[channel]), parseInt(hex.slice(offset, offset + 2), 16) / 255, 0.01));
const summary = layer => layer ? `${layer.kind}${layer.shapeKind ? `:${layer.shapeKind}` : ""}${layer.segments ? ` ${layer.segments.length} segments` : ""}` : "no layer";
//#endregion 🔖️Document

//#region 🔖️Session
/** 🐣️ Off by default. `KNOWN_BIRTH_LAYER=1` sets aside the one empty path a new drawing is born with on the first cut (row `new-drawing-is-empty` records it). */
const birthLayer = process.env.KNOWN_BIRTH_LAYER === "1";
const isBirthLayer = layer => layer.id === "initial-layer" && layer.kind === "path" && layer.segments?.length === 0;
const median = values => Math.round([...values].sort((a, b) => a - b)[Math.floor(values.length / 2)]);
const session = async (runtime, browser, url, locale, folder) => {
  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1000 }, acceptDownloads: true, ...(process.env.WALK_SW === "block" && { serviceWorkers: "block" }) });
  await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: url.origin }).catch(() => undefined);
  const page = await context.newPage(), consoleErrors = [], failedRequests = [], facts = [], times = [], history = {};
  page.setDefaultTimeout(timeout);
  await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
  page.on("pageerror", error => consoleErrors.push(String(error).slice(0, 500)));
  const warnings = [], opened = performance.now();
  page.on("console", message => { if (message.type() === "warning") warnings.push(`${Math.round((performance.now() - opened) / 1000)}s ${message.text()}`.slice(0, 600)); });
  page.on("console", message => { if (message.type() === "error" || message.type() === "warning" && message.text().includes("refused: dispatch-failed")) consoleErrors.push(message.text().slice(0, 500)); });
  page.on("requestfailed", request => failedRequests.push(`${request.failure()?.errorText} ${request.url()}`.slice(0, 300)));
  page.on("response", response => { if (response.status() >= 400) failedRequests.push(`${response.status()} ${response.url()}`.slice(0, 300)); });
  const surface = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
  const canvas = surface.locator("canvas").first();
  const byDomId = id => page.locator(`[id="${id}"]`).first();
  const s = { page, context, locale, folder, consoleErrors, warnings, failedRequests, facts, times, history, surface, canvas, byDomId, url };
  s.term = key => term(key, locale);
  s.last = "open";
  s.utility = id => utilityName(id, locale);
  s.fact = text => facts.push(text);
  s.ready = async () => {
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: bootTimeout });
    assert.equal(await page.evaluate(() => document.documentElement.dataset.semioOsReady), shared.ready, "The editor did not report ready");
    await canvas.waitFor({ state: "visible" });
  };
  s.goto = async () => { await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: bootTimeout }); await s.ready(); };
  s.blank = async () => {
    await byDomId("playground.navbar.fixture").click({ timeout: 60000 });
    await page.getByRole("option", { name: shared.blankExample.labels[locale], exact: true }).click();
    await byDomId("playground.navbar.fixture").filter({ hasText: shared.blankExample.labels[locale] }).waitFor();
    await delay(Number(process.env.WALK_SETTLE_MS ?? 8000));
    const notice = page.locator("div").filter({ hasText: /^(Preview for trying out|Vorschau zum Ausprobieren|Proof of concept|Machbarkeitsnachweis)/ }).getByRole("button").last();
    if (await notice.isVisible()) await notice.click();
  };
  s.panel = async (name, button) => {
    const panel = page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${name}"]`).first();
    if (!await panel.isVisible()) await page.locator(`button[id="framework.panel.${button ?? name}"]`).first().click();
    return panel;
  };
  s.at = async ([x, y]) => { const b = await canvas.boundingBox(); assert(b, "Visible canvas required"); return [b.x + b.width * x, b.y + b.height * y]; };
  let gesture = 0;
  const spaced = () => delay(Math.max(0, gesture + GESTURE_GAP_MS - Date.now()));
  /** 🚪️ Folds the Command panel the walk opened to read or run something, so that it covers nothing afterwards. */
  s.shut = async () => {
    const tab = page.locator('[id^="command.category."]').first();
    if (await tab.isVisible()) await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click();
    await tab.waitFor({ state: "hidden" });
  };
  /** 🛡️ Every pressed page point belongs to the editor surface; otherwise the walk folds its own panel, and fails as its own fault. */
  s.clear = async (...points) => {
    const cover = () => surface.evaluate((host, points) => {
      for (const [x, y] of points) {
        const hit = document.elementFromPoint(x, y);
        if (hit && host.closest('[data-surface-role="editor"]').contains(hit) && !hit.closest('[data-slot="panel"]')) continue;
        const named = hit?.closest('[data-slot="panel"][id]') ?? hit?.closest("[id],[aria-label],[data-slot]");
        return `${named?.id || named?.getAttribute("aria-label") || named?.getAttribute("data-slot") || hit?.tagName || "nothing"} at ${Math.round(x)},${Math.round(y)}`;
      }
      return null;
    }, points);
    await page.locator("[data-semio-document-switch]").waitFor({ state: "detached" });
    if (await cover()) await s.shut();
    const name = await cover();
    assert(!name, `walk: covered by ${name}`);
  };
  s.way = (from, to) => [0, 0.25, 0.5, 0.75, 1].map(t => [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t]);
  s.click = async (point, { modifiers = [], ...options } = {}) => {
    s.last = `${[...modifiers, options.button ?? ""].join(" ")} click ${point}`;
    const at = await s.at(point);
    await s.clear(at);
    await spaced();
    for (const key of modifiers) await page.keyboard.down(key);
    await page.mouse.click(...at, options);
    for (const key of modifiers) await page.keyboard.up(key);
    gesture = Date.now();
  };
  s.drag = async (from, to, { offset = [0, 0], button = "left", modifiers = [] } = {}) => {
    s.last = `${modifiers.join(" ")} drag ${from} to ${to}`;
    const start = await s.at(from), end = await s.at(to);
    await s.clear(...s.way(start, [end[0] + offset[0], end[1] + offset[1]]));
    await spaced();
    await page.mouse.move(...start);
    for (const key of modifiers) await page.keyboard.down(key);
    await page.mouse.down({ button });
    await page.mouse.move(end[0] + offset[0], end[1] + offset[1], { steps: 12 });
    await page.mouse.up({ button });
    for (const key of modifiers) await page.keyboard.up(key);
    gesture = Date.now();
  };
  s.key = async value => { s.last = `key ${value}`; await surface.focus(); await page.keyboard.press(value); };
  s.settled = async () => {
    let previous = await canvas.screenshot();
    for (let attempt = 0; attempt < 40; attempt++) {
      await delay(150);
      const next = await canvas.screenshot();
      if (next.equals(previous)) return next;
      previous = next;
    }
    throw Error("The canvas never settled");
  };
  s.timed = async act => {
    const before = await s.settled(), started = performance.now();
    await act();
    while (performance.now() - started < timeout) {
      if (!(await canvas.screenshot()).equals(before)) { const ms = performance.now() - started; times.push(ms); return ms; }
      await delay(10);
    }
    times.push(performance.now() - started);
  };
  s.command = async (command, category) => {
    s.last = `command ${command}`;
    const row = await runtime.commands.openCommandRow(page, { ...shared.exportCommand, command, category });
    assert((await row.textContent()).includes(commandName(command, locale)), `Command ${command} is not labelled "${commandName(command, locale)}"`);
    return row;
  };
  s.download = async (format, name) => {
    const form = await runtime.commands.openCommandForm(page, shared.exportCommand);
    await form.arg("format").click();
    await page.getByRole("option", { name: format, exact: true }).click();
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 30000 }), form.execute.click()]);
    assert.equal(await download.failure(), null);
    const path = join(folder, name);
    await download.saveAs(path);
    await s.shut();
    return readFileSync(path);
  };
  s.form = async (command, category) => runtime.commands.openCommandForm(page, { ...shared.exportCommand, command, category });
  s.rawDoc = async () => JSON.parse((await s.download("JSON", "document.json")).toString("utf8"));
  s.doc = async () => { const document = await s.rawDoc(); return birthLayer ? { ...document, layers: document.layers.filter(layer => !isBirthLayer(layer)) } : document; };
  s.expect = async (what, predicate) => {
    const deadline = Date.now() + timeout;
    for (;;) {
      const document = await s.doc();
      let failure;
      try { if (predicate(document) !== false) return document; } catch (error) { failure = error.message; }
      if (Date.now() > deadline) throw Error(`Expected ${what}; document has ${all(document).map(summary).join(", ") || "no layers"}${failure ? ` (${failure})` : ""}`);
      await delay(500);
    }
  };
  s.edit = async (what, act, predicate) => {
    const before = await s.doc();
    await s.timed(act);
    const after = await s.expect(what, document => predicate(document, before));
    s.fact(what);
    const step = async (name, chord, target) => {
      await s.key(chord);
      try { await s.expect(`${name} of ${what}`, document => { assert.deepEqual(document, target); }); history[name] ??= true; }
      catch { history[name] = false; }
    };
    await step("undo", `${mod}+z`, before);
    await step("redo", `${mod}+Shift+z`, after);
    return after;
  };
  s.counts = async (layers, selected) => {
    const extra = birthLayer ? 1 : 0, everything = selected !== undefined && selected !== null && selected > 0 && selected === layers;
    const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
    if (!await status.isVisible()) await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click();
    await page.waitForFunction(({ layers, selected, extra, everything }) => {
      const match = document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);
      return match && (layers === null || Number(match[1]) === layers || Number(match[1]) === layers + extra) && (selected === null || Number(match[2]) === selected || everything && Number(match[2]) === selected + extra);
    }, { layers: layers ?? null, selected: selected ?? null, extra, everything }, { timeout });
  };
  s.button = async id => {
    const button = byDomId(id);
    if (!await button.isVisible()) {
      const unfold = page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first();
      if (await unfold.isVisible()) await unfold.click();
      for (const group of await page.locator('[id^="ui.utilities."][id*=".group.group:"]').all()) {
        if (await button.isVisible()) break;
        await group.click();
      }
    }
    await button.waitFor({ state: "visible" });
    const name = await button.evaluate(element => `${element.getAttribute("aria-label")} ${element.getAttribute("title")} ${element.textContent}`);
    assert(name.includes(s.utility(id)), `Tool ${id} is not labelled "${s.utility(id)}" but "${name}"`);
    return button;
  };
  s.tool = async (id, key) => { if (key) await s.key(key); else await (await s.button(id)).click(); s.last = `tool ${id}`; };
  s.editorOpen = () => page.waitForFunction(() => document.activeElement?.tagName === "TEXTAREA" && !!document.activeElement.closest('[data-surface-role="editor"]'), undefined, { timeout });
  s.typeText = async text => { await s.editorOpen(); await page.keyboard.type(text); };
  s.shape = async ([from, to] = fixture.shapes.first) => {
    const before = all(await s.doc()).map(layer => layer.id);
    await s.tool("shapeRect", "r");
    await s.drag(from, to);
    const document = await s.expect("a new rectangle", document => all(document).length === before.length + 1);
    return all(document).find(layer => !before.includes(layer.id)).id;
  };
  s.row = async id => (await s.panel("artifact")).locator(`[role="treeitem"][id^="panel:framework.panel.artifact/"][id$="${id}"]`).first();
  s.pick = async (...picked) => {
    for (const [index, id] of picked.entries()) await (await s.row(id)).click(index ? { modifiers: [mod] } : {});
    await s.counts(null, picked.length);
  };
  /** 🔎️ Returns once the inspector's Position X is that of this layer, so that a typed value cannot reach the shape selected before. */
  s.inspects = async id => {
    const input = await s.inspector("setX.input"), want = box(byId(await s.doc(), id)).x;
    await page.waitForFunction(({ element, want }) => Math.abs(Number(element.value.replace(",", ".")) - want) < 0.01, { element: await input.elementHandle(), want }, { timeout });
  };
  s.inspector = async (id, key) => {
    s.last = `inspector ${id}`;
    const panel = await s.panel("inspection");
    const target = panel.locator(`[id$="drawing-inspector.${id}"]`).first();
    await target.waitFor({ state: "visible", timeout: 4000 }).catch(() => undefined);
    if (!await target.isVisible()) { await panel.hover(); await page.mouse.wheel(0, -20000); await delay(300); }
    if (/^(referencePoint|lockProportions|unit|smallNudge|largeNudge|find)/.test(id) && !await target.isVisible()) {
      const header = panel.locator('[id$="drawing-inspector.preferences"]').first();
      for (let turn = 0; turn < 40 && !await header.isVisible(); turn++) { await panel.hover(); await page.mouse.wheel(0, 400); await delay(80); }
      if (await header.getAttribute("aria-expanded").catch(() => null) === "false") await header.click();
    }
    const anchor = /^node\.(\d+)\./.exec(id);
    if (anchor) {
      const row = panel.locator(`[id="drawing-inspector.node.${anchor[1]}"]`).first();
      await row.scrollIntoViewIfNeeded({ timeout: 5000 }).catch(() => {});
      const expander = row.locator("[aria-expanded]").first(), toggle = await expander.count() ? expander : row;
      if (await toggle.getAttribute("aria-expanded", { timeout: 2000 }).catch(() => null) === "false") await toggle.click();
    }
    for (let turn = 0; turn < 40 && !await target.isVisible(); turn++) {
      await panel.hover();
      await page.mouse.wheel(0, turn === 20 ? -20000 : 240);
      await delay(250);
    }
    await target.waitFor({ state: "visible", timeout: 5000 }).catch(() => { throw Error(`The inspector offers no drawing-inspector.${id}`); });
    if (key) {
      const text = await target.evaluate(element => `${element.getAttribute("aria-label")} ${element.closest('[role="treeitem"]')?.textContent ?? element.textContent}`);
      assert(text.includes(s.term(key)), `drawing-inspector.${id} is not labelled "${s.term(key)}" but "${text}"`);
    }
    return target;
  };
  s.field = async (id, value, key) => { const input = await s.inspector(`${id}`, key); await input.fill(String(value)); await input.blur(); };
  s.choose = async (id, option, key) => { await (await s.inspector(id, key)).click(); await page.getByRole("option", { name: option, exact: true }).first().click(); };
  s.press = async (id, key) => (await s.inspector(id, key)).click();
  s.importFile = async (command, file) => {
    const row = await s.command(command, "transfer");
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), row.click()]);
    await chooser.setFiles(file);
  };
  s.tabTo = async selector => {
    const hit = () => page.evaluate(selector => !!document.activeElement?.closest(selector), selector);
    for (let turn = 0; turn < 300; turn++) {
      if (await hit()) return;
      if (await page.evaluate(() => document.activeElement?.getAttribute("role") === "treeitem")) {
        for (let row = 0; row < 60; row++) {
          await page.keyboard.press("ArrowDown");
          if (await hit()) return;
          if (await page.evaluate(selector => !!document.activeElement?.querySelector(selector), selector)) { await page.keyboard.press("Tab"); if (await hit()) return; }
        }
        await page.keyboard.press("Home");
      }
      await page.keyboard.press("Tab");
    }
    throw Error(`The keyboard never reaches ${selector}`);
  };
  return s;
};
//#endregion 🔖️Session

//#region 🔖️Journeys
const journeys = [];
const journey = (group, name, run, options = {}) => journeys.push({ group, id: name.replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "").toLowerCase(), name, run, ...options });
const unreachable = (group, name, wired, evidence) => journey(group, name, undefined, { unreachable: () => wired() ? undefined : evidence });
const { first: a, second: b } = fixture.shapes;
const three = [[[0.15, 0.2], [0.3, 0.35]], [[0.4, 0.4], [0.48, 0.62]], [[0.7, 0.6], [0.88, 0.7]]];
const added = (document, before) => all(document).filter(layer => !all(before).some(old => old.id === layer.id));
const one = (document, before) => { const list = added(document, before); assert.equal(list.length, 1); return list[0]; };

journey("new", "new drawing is empty", async s => {
  const { layers } = await s.rawDoc();
  assert.equal(layers.length, 0, `A new drawing holds ${layers.map(layer => `${layer.kind} "${layer.name}" (${layer.id}, ${layer.segments?.length} segments)`).join(", ")}`);
  s.fact("no layers");
});
journey("new", "new drawing (playground fixture Blank Drawing)", async s => {
  await s.shape(a);
  await s.byDomId("playground.navbar.fixture").click();
  await s.page.getByRole("option", { name: "Demo", exact: true }).click();
  await s.byDomId("playground.navbar.fixture").filter({ hasText: "Demo" }).waitFor();
  await delay(6000);
  await s.timed(() => s.blank());
  await s.expect("an empty drawing", document => document.layers.length === 0);
  s.fact("no layers after choosing the blank drawing");
});
const newDrawingDialog = async s => {
  const dialog = s.page.getByRole("dialog", { name: commandName("newDrawing", s.locale) }).first();
  await dialog.waitFor({ state: "visible" });
  return dialog;
};
const newDrawingSize = async (s, dialog, option) => {
  await dialog.getByRole("combobox", { name: { en: "Size", de: "Größe" }[s.locale] }).click();
  await s.page.getByRole("option", { name: option, exact: true }).click();
};
const createDrawing = async (s, dialog) => dialog.getByRole("button", { name: { en: "Create", de: "Erstellen" }[s.locale], exact: true }).click();
const keptDocuments = () => process.env.S_DATA_DIR && existsSync(join(process.env.S_DATA_DIR, "os/local-documents")) ? readdirSync(join(process.env.S_DATA_DIR, "os/local-documents")).length : undefined;
const newEmptyDrawing = async (s, width, height) => s.expect(`another drawing of ${width} × ${height} without the present shapes`, document => document.artboard?.width === width && document.artboard?.height === height && all(document).every(layer => !layer.rect));
journey("new", "new drawing command inside the editor (size preset)", async s => {
  await s.shape(a);
  const kept = keptDocuments();
  const form = await s.form("newDrawing", "document");
  await form.arg("preset").click();
  await s.page.getByRole("option", { name: "A4", exact: true }).click();
  await form.execute.click();
  await newEmptyDrawing(s, 595, 842);
  if (kept !== undefined) assert(keptDocuments() >= kept + 2, "The present and the new drawing are both kept");
  s.fact(kept === undefined ? "A4 drawing opened; keeping of the present one not checked (S_DATA_DIR unset)" : "A4 drawing opened; present and new drawing are kept");
});
journey("new", "new drawing by shortcut with an own size", async s => {
  await s.shape(a);
  await s.key(`${mod}+Alt+n`);
  const dialog = await newDrawingDialog(s);
  await newDrawingSize(s, dialog, { en: "Own Size", de: "Eigene Größe" }[s.locale]);
  await dialog.getByLabel({ en: "Width (Own Size)", de: "Breite (eigene Größe)" }[s.locale]).first().fill("300");
  await dialog.getByLabel({ en: "Height (Own Size)", de: "Höhe (eigene Größe)" }[s.locale]).first().fill("200");
  await createDrawing(s, dialog);
  await newEmptyDrawing(s, 300, 200);
  s.fact("300 × 200 drawing opened by keyboard shortcut");
});

const creation = async (s, what, act, verify) => s.edit(what, act, (document, before) => verify(one(document, before)));
journey("shapes", "rectangle", s => creation(s, "one shape:rect with width and height", async () => { await s.tool("shapeRect", "r"); await s.drag(...a); }, l => l.shapeKind === "rect" && box(l).w > 1 && box(l).h > 1));
journey("shapes", "square with Shift", s => creation(s, "one rect with equal sides", async () => { await s.tool("shapeRect", "r"); await s.drag(...a, { modifiers: ["Shift"] }); }, l => near(box(l).w, box(l).h)));
journey("shapes", "ellipse", s => creation(s, "one shape:ellipse", async () => { await s.tool("shapeEllipse", "o"); await s.drag(...a); }, l => ["ellipse", "circle"].includes(l.shapeKind)));
journey("shapes", "line", s => creation(s, "one shape:line of non-zero length", async () => { await s.tool("shapeLine", "l"); await s.drag(...a); }, l => l.shapeKind === "line" && box(l).w > 1));
journey("shapes", "rounded rectangle", s => creation(s, "one layer with curved corners", async () => { await s.tool("shapeRoundedRect"); await s.drag(...a); }, l => l.segments.some(x => x.kind === "cubic" || x.kind === "arc")));
journey("shapes", "polygon (click corners)", s => creation(s, "one closed outline with three corners", async () => { await s.tool("shapePolygon"); for (const p of fixture.pen.anchors) await s.click(p); await s.key("Enter"); }, l => (l.polygon?.points.length ?? l.segments.filter(x => x.to).length) >= 3));
journey("shapes", "regular polygon", s => creation(s, "one hexagon (6 corners)", async () => { await s.tool("shapeRegularPolygon"); await s.drag(...a); }, l => l.segments.filter(x => x.kind === "line").length >= 5 && l.segments.length <= 8));
journey("shapes", "star", s => creation(s, "one outline with 10 corners (5 points)", async () => { await s.tool("shapeStar"); await s.drag(...a); }, l => l.segments.filter(x => x.to).length >= 10));
journey("shapes", "arc", s => creation(s, "one arc outline", async () => { await s.tool("shapeArc"); await s.drag(...a); }, l => l.segments.some(x => x.kind === "cubic" || x.kind === "arc")));
journey("shapes", "spiral", s => creation(s, "one spiral of many curves", async () => { await s.tool("shapeSpiral"); await s.drag(...a); }, l => l.segments.filter(x => x.kind === "cubic").length >= 6));

const { anchors, pull, nodeDrag } = fixture.pen;
const pulled = [anchors[1][0] + pull[0], anchors[1][1] + pull[1]];
const drawPen = async s => { await s.tool("pen", "p"); await s.click(anchors[0]); await s.drag(anchors[1], pulled); await s.click(anchors[2]); await s.click(anchors[0]); };
const penPath = async s => { await drawPen(s); return (await s.expect("a pen path", document => all(document).length === 1 && all(document)[0].kind === "path")).layers[0].id; };
journey("pen", "pen path with curves, closed", s => creation(s, "one closed path with a cubic segment", () => drawPen(s), l => l.kind === "path" && l.segments.some(x => x.kind === "cubic") && l.segments.at(-1).kind === "close"));
const node = (name, what, act, verify) => journey("nodes", name, async s => {
  const id = await penPath(s);
  await s.pick(id);
  await s.edit(what, () => act(s, id), (document, before) => verify(byId(document, id).segments, byId(before, id).segments));
});
const nodes = async s => { await s.tool("editNodes", "a"); };
node("drag an anchor", "only that anchor moved", async s => { await nodes(s); await s.drag(anchors[2], [anchors[2][0] + nodeDrag[0], anchors[2][1] + nodeDrag[1]]); }, (now, was) => now.length === was.length && now.filter((x, i) => JSON.stringify(x.to) !== JSON.stringify(was[i].to)).length === 1);
node("drag a curve handle", "a control point moved, anchors did not", async s => { await nodes(s); await s.click(anchors[1]); await s.drag(pulled, [pulled[0] + nodeDrag[0], pulled[1] + nodeDrag[1]]); }, (now, was) => now.every((x, i) => JSON.stringify(x.to) === JSON.stringify(was[i].to)) && JSON.stringify(now) !== JSON.stringify(was));
node("type an anchor coordinate", "anchor 1 x = 12", s => s.field("node.0.anchor.x", 12), now => near(Number(now[0].to[0]), 12));
node("split a segment", "one more segment", s => s.press("node.1.split", "split_segment"), (now, was) => now.length === was.length + 1);
node("delete a node", "one segment fewer", s => s.press("node.2.delete", "delete_node"), (now, was) => now.length === was.length - 1);
node("straighten a segment", "one cubic fewer", s => s.press("node.1.convert.line", "straighten_segment"), (now, was) => now.filter(x => x.kind === "cubic").length === was.filter(x => x.kind === "cubic").length - 1);
node("open a contour", "no close segment", s => s.press("node.1.open", "open_contour"), now => !now.some(x => x.kind === "close"));
node("smooth node", "handles changed", s => s.press("node.1.mode.smooth", "node_smooth"), (now, was) => JSON.stringify(now) !== JSON.stringify(was));
node("reverse path", "anchor order reversed", s => s.press("node.0.reverse", "reverse_path"), (now, was) => JSON.stringify(now) !== JSON.stringify(was) && now.length === was.length);

const stroke = async s => {
  const [start, ...rest] = fixture.pencil;
  const path = await Promise.all([start, ...rest].map(s.at));
  await s.clear(...path);
  await s.page.mouse.move(...path[0]);
  await s.page.mouse.down();
  for (const point of rest) await s.page.mouse.move(...await s.at(point), { steps: 6 });
  await s.page.mouse.up();
};
journey("freehand", "freehand pencil", s => creation(s, "one path following the stroke", async () => { await s.tool("pencil", "b"); await stroke(s); }, l => l.kind === "path" && l.segments.length >= 2 && box(l).w > 5));
journey("freehand", "freehand brush", s => creation(s, "one filled brush outline", async () => { await s.tool("brush", "k"); await stroke(s); }, l => l.kind === "path" && l.segments.length >= 4));
journey("freehand", "eraser", async s => {
  await s.tool("brush", "k");
  await stroke(s);
  await s.edit("the brush outline changed by erasing", async () => { await s.tool("eraser", "e"); await s.drag([0.68, 0.55], [0.68, 0.85]); }, (document, before) => JSON.stringify(document.layers) !== JSON.stringify(before.layers));
});

const writeText = async s => { await s.tool("text", "t"); await s.click([0.4, 0.4]); await s.typeText(fixture.typed); await s.page.keyboard.press("Escape"); return (await s.expect("a text layer", document => all(document)[0]?.content === fixture.typed)).layers[0].id; };
journey("text", "text with umlauts", s => creation(s, `one text layer reading ${fixture.typed}`, async () => { await s.tool("text", "t"); await s.click([0.4, 0.4]); await s.typeText(fixture.typed); await s.page.keyboard.press("Escape"); }, l => l.kind === "text" && l.content === fixture.typed));
journey("text", "edit text in place", async s => {
  const id = await writeText(s);
  await s.edit("content replaced", async () => { await s.tool("selectDirect", "v"); await s.clear(await s.at([0.41, 0.4])); await s.page.mouse.dblclick(...await s.at([0.41, 0.4])); await s.editorOpen(); await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.type("edited"); await s.page.keyboard.press("Escape"); }, document => byId(document, id).content === "edited" && all(document).length === 1);
});
const textSetting = (name, what, act, verify) => journey("text", name, async s => { const id = await writeText(s); await s.pick(id); await s.edit(what, () => act(s), document => verify(byId(document, id))); });
textSetting("text size", "size 48", s => s.field("textSize.input", 48, "text_size"), l => Number(l.size) === 48);
textSetting("font family", "fontFamily libertinusSerif", s => s.choose("fontFamily.input", s.term("font_libertinus_serif"), "font_family"), l => l.fontFamily === "libertinusSerif");
textSetting("italic", "typography.italic true", async s => { await s.choose("fontFamily.input", s.term("font_libertinus_serif")); await s.press("textItalic.input", "text_italic"); }, l => l.typography?.italic === true);
textSetting("text alignment", "typography.align center", s => s.choose("textAlign.input", s.term("contour_centre"), "text_alignment"), l => l.typography?.align === "center");
textSetting("bold", "typography.weight 700", async s => { await s.choose("fontFamily.input", s.term("font_libertinus_serif")); await s.choose("textWeight.input", s.term("text_weight_bold"), "text_weight"); }, l => l.typography?.weight === 700);
textSetting("bold and italic by keyboard", "typography.weight 700 and italic", async s => { await s.choose("fontFamily.input", s.term("font_libertinus_serif")); await s.key(`${mod}+b`); await s.key(`${mod}+i`); }, l => l.typography?.weight === 700 && l.typography?.italic === true);
journey("text", "bold without a bold face", async s => {
  const id = await writeText(s);
  await s.pick(id);
  await s.page.getByText(s.term("font_single_face")).first().waitFor();
  const before = JSON.stringify(byId(await s.doc(), id));
  await s.key(`${mod}+b`);
  const [, en, de] = source(join(editor, "../🧬️schema/📢️fault-notices/🦀️.rs")).match(/"drawing\.text\.no-bold-face", LocalizedLabel::native\("([^"]*)", "([^"]*)"\)/);
  await s.page.getByText(en).or(s.page.getByText(de)).first().waitFor();
  assert(JSON.stringify(byId(await s.doc(), id)) === before, "bold changed a text whose font has no bold face");
});

const styled = (name, what, act, verify) => journey("style", name, async s => { const id = await s.shape(a); await s.pick(id); await s.edit(what, () => act(s, id), document => verify(byId(document, id).attributes, byId(document, id))); });
const hex = fixture.colour;
styled("fill colour", `solid fill ${hex}`, s => s.field("fillColor.input", hex, "fill"), at => at.fill?.kind === "solid" && colour(at.fill.color, hex));
styled("fill off", "no fill", s => s.choose("fill.type", s.term("fill_none"), "fill_type"), at => !at.fill);
styled("stroke colour", `stroke colour ${hex}`, async s => { if (!(await s.doc()).layers[0].attributes.stroke) await s.press("strokeEnabled.input", "stroke_enabled"); await s.field("strokeColor.input", hex, "stroke_color"); }, at => colour(at.stroke?.color, hex));
styled("stroke width", "stroke width 6", async s => { if (!(await s.doc()).layers[0].attributes.stroke) await s.press("strokeEnabled.input"); await s.field("strokeWidth.input", 6, "stroke_width"); }, at => Number(at.stroke?.width) === 6);
styled("stroke dash", "dash 8 4", async s => { if (!(await s.doc()).layers[0].attributes.stroke) await s.press("strokeEnabled.input"); await s.field("strokeDash.input", "8 4", "stroke_dash"); }, at => at.stroke?.dash?.map(Number).join() === "8,4");
for (const [kind, key] of [["linearGradient", "fill_linear"], ["radialGradient", "fill_radial"], ["conicGradient", "fill_conic"]]) styled(`gradient ${kind}`, `fill ${kind} with two stops`, s => s.choose("fill.type", s.term(key), "fill_type"), at => at.fill?.kind === kind && at.fill.stops.length >= 2);
const linear = (name, what, act, verify) => journey("style", name, async s => {
  const id = await s.shape(a);
  await s.pick(id);
  await s.choose("fill.type", s.term("fill_linear"), "fill_type");
  await s.expect("a linear gradient", document => byId(document, id).attributes.fill?.kind === "linearGradient");
  await s.edit(what, () => act(s), document => verify(byId(document, id).attributes));
});
linear("gradient stop colour", `first stop ${hex}`, s => s.field("fill.stop.0.color", hex), at => colour(at.fill?.stops?.[0]?.color, hex));
linear("gradient add stop", "three stops", s => s.press("fill.add", "add_stop"), at => at.fill?.stops?.length === 3);
linear("gradient drag on canvas", "gradient start moved", async s => { await s.tool("selectDirect", "v"); const [[x0, y0], [, y1]] = a; await s.drag([x0, (y0 + y1) / 2], [x0, y0]); }, at => at.fill?.kind === "linearGradient" && Math.abs(Number(at.fill.y1) - Number(at.fill.y2)) > 1);
styled("opacity", "opacity 0.5", s => s.field("opacity.input", 0.5, "opacity"), (_, l) => near(Number(l.opacity), 0.5, 0.001));
styled("blend mode", "blendMode multiply", s => s.choose("blendMode.input", s.term("blend_multiply"), "blend_mode"), (_, l) => l.blendMode === "multiply");

journey("select", "select by click", async s => {
  const clicked = await s.shape(a), kept = await s.shape(b);
  await s.edit("only the clicked rectangle deleted", async () => { await s.tool("selectDirect", "v"); await s.click([(a[0][0] + a[1][0]) / 2, (a[0][1] + a[1][1]) / 2]); await s.counts(2, 1); await s.key("Delete"); }, document => ids(document).join() === kept && !ids(document).includes(clicked));
});
journey("select", "select by Shift-click", async s => {
  await s.shape(a); await s.shape(b);
  await s.edit("both deleted", async () => { await s.tool("selectDirect", "v"); await s.key(`${mod}+Shift+a`); await s.counts(2, 0); await s.click([0.37, 0.4]); await s.counts(2, 1); await s.click([0.62, 0.4], { modifiers: ["Shift"] }); await s.counts(2, 2); await s.key("Delete"); }, document => document.layers.length === 0);
});
journey("select", "select by marquee", async s => {
  await s.shape(a); await s.shape(b);
  await s.edit("both deleted", async () => { await s.tool("selectDirect", "v"); await s.key(`${mod}+Shift+a`); await s.drag([0.2, 0.2], [0.8, 0.62]); await s.counts(2, 2); await s.key("Delete"); }, document => document.layers.length === 0);
});
const transform = (name, what, act, verify) => journey("transform", name, async s => {
  const id = await s.shape(a);
  await s.pick(id);
  await s.edit(what, () => act(s), (document, before) => verify(byId(document, id), byId(before, id)));
});
transform("move by drag", "moved right and down, same size", async s => { await s.tool("selectDirect", "v"); await s.drag([0.37, 0.4], [0.47, 0.5]); }, (l, was) => box(l).x > box(was).x + 1 && box(l).y > box(was).y + 1 && near(box(l).w, box(was).w));
transform("move by arrow key", "x grew, y unchanged", s => s.key("ArrowRight"), (l, was) => box(l).x > box(was).x && near(box(l).y, box(was).y, 0.001));
transform("scale by corner handle", "width and height grew", async s => { await s.tool("selectDirect", "v"); await s.drag(a[1], [a[1][0] + 0.08, a[1][1] + 0.1]); }, (l, was) => box(l).w > box(was).w * 1.1 && box(l).h > box(was).h * 1.1);
transform("rotate by handle", "rotation changed", async s => {
  await s.tool("selectDirect", "v");
  const top = await s.at([(a[0][0] + a[1][0]) / 2, a[0][1]]), side = await s.at([a[1][0] + 0.05, (a[0][1] + a[1][1]) / 2]);
  await s.clear(...s.way([top[0], top[1] - 28], side));
  await s.page.mouse.move(top[0], top[1] - 28); await s.page.mouse.down(); await s.page.mouse.move(...side, { steps: 12 }); await s.page.mouse.up();
}, l => Math.abs(Number(l.transform.rotation)) > 0.2);
transform("type position X", "left edge at 100", s => s.field("setX.input", 100, "position_x"), l => near(box(l).x, 100));
transform("type width", "width 250", s => s.field("setWidth.input", 250, "width"), l => near(box(l).w, 250));
transform("type rotation", "rotation 30 degrees", s => s.field("setRotation.input", 30, "rotation"), l => near(Number(l.transform.rotation), 30, 0.01) || near(Number(l.transform.rotation), Math.PI / 6, 0.001));
transform("flip horizontal", "negative x scale or mirrored geometry", s => s.press("flipHorizontal", "flip_horizontal"), (l, was) => JSON.stringify(l.transform) !== JSON.stringify(was.transform));
transform("rotate 90 right", "a quarter turn", s => s.press("rotateRight90", "rotate_right"), l => near(Math.abs(Number(l.transform.rotation)), 90, 0.01) || near(Math.abs(Number(l.transform.rotation)), Math.PI / 2, 0.001));
journey("transform", "drag, median of 5", async s => {
  const id = await s.shape(a);
  await s.pick(id);
  await s.tool("selectDirect", "v");
  const was = box(byId(await s.doc(), id));
  for (let turn = 0; turn < 5; turn++) {
    await s.timed(() => s.drag([0.37, 0.4], [0.47, 0.5]));
    await s.expect("a moved rectangle", document => box(byId(document, id)).x > was.x + 1);
    await s.key(`${mod}+z`);
    await s.expect("the rectangle back", document => near(box(byId(document, id)).x, was.x));
  }
  s.fact("5 drags moved and undid");
});

const arranged = (group, name, operation, key, count, verify) => journey(group, name, async s => {
  for (const shape of three.slice(0, count)) await s.shape(shape);
  await s.key(`${mod}+a`);
  await s.counts(count, count);
  await s.edit(name, () => s.press(operation, key), (document, before) => verify(document.layers.map(box), before.layers.map(box)));
});
const same = values => values.every(value => near(value, values[0]));
for (const [name, operation, key, edge] of [["align left", "alignLeft", "align_left", b => b.x], ["align horizontal centre", "alignCenter", "contour_centre", centreX], ["align right", "alignRight", "align_right", b => b.x + b.w], ["align top", "alignTop", "align_top", b => b.y], ["align middle", "alignMiddle", "align_middle", centreY], ["align bottom", "alignBottom", "align_bottom", b => b.y + b.h]]) arranged("align", name, operation, key, 3, now => same(now.map(edge)));
for (const [name, operation, key, from, size] of [["distribute horizontally", "distributeHorizontal", "distribute_horizontal", "x", "w"], ["distribute vertically", "distributeVertical", "distribute_vertical", "y", "h"]]) arranged("align", name, operation, key, 3, now => { const sorted = [...now].sort((l, r) => l[from] - r[from]); return near(sorted[1][from] - sorted[0][from] - sorted[0][size], sorted[2][from] - sorted[1][from] - sorted[1][size], 1); });

const grouped = async s => { const x = await s.shape(a), y = await s.shape(b); await s.key(`${mod}+a`); await s.key(`${mod}+g`); await s.expect("one group", document => document.layers.length === 1 && document.layers[0].kind === "group"); return [x, y]; };
journey("group", "group", async s => { await s.shape(a); await s.shape(b); await s.key(`${mod}+a`); await s.counts(2, 2); await s.edit("one group holding both", () => s.press("group", "group"), document => document.layers.length === 1 && document.layers[0].children.length === 2); });
journey("group", "ungroup", async s => { const [x, y] = await grouped(s); await s.edit("two top layers again", () => s.key(`${mod}+Shift+g`), document => ids(document).join() === `${x},${y}`); });
journey("group", "move a group", async s => { await grouped(s); await s.tool("selectDirect", "v"); await s.edit("group transform or children moved", () => s.drag([0.37, 0.4], [0.45, 0.6]), (document, before) => JSON.stringify(document.layers) !== JSON.stringify(before.layers) && document.layers.length === 1); });
for (const [name, chord, from, expected] of [["bring forward", `${mod}+]`, 0, [1, 0, 2]], ["send backward", `${mod}+[`, 2, [0, 2, 1]], ["bring to front", `${mod}+Shift+]`, 0, [1, 2, 0]], ["send to back", `${mod}+Shift+[`, 2, [2, 0, 1]]]) journey("order", name, async s => {
  const made = [];
  for (const shape of three) made.push(await s.shape(shape));
  await s.pick(made[from]);
  await s.edit(`order ${expected.join()}`, () => s.key(chord), document => ids(document).join() === expected.map(index => made[index]).join());
});
journey("layers", "reorder by drag in the layer list", async s => {
  const x = await s.shape(a), y = await s.shape(b), z = await s.shape(three[0]);
  await s.edit("order changed", async () => (await s.row(x)).dragTo(await s.row(z)), document => ids(document).join() !== [x, y, z].join() && document.layers.length === 3);
});
journey("layers", "rename in the layer list", async s => { const id = await s.shape(a); await s.edit("name Fenster", async () => { await (await s.row(id)).click(); await s.page.keyboard.press("F2"); await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.type("Fenster"); await s.page.keyboard.press("Enter"); }, document => byId(document, id).name === "Fenster"); });
for (const [name, what, act, verify] of [
  ["hide layer (inspector)", "visible false", s => s.press("visible.input", "visible"), l => l.visible === false],
  ["lock layer (inspector)", "locked true", s => s.press("locked.input", "locked"), l => l.locked === true],
  ["hide layer (keyboard)", "visible false", s => s.key(`${mod}+Shift+h`), l => l.visible === false],
  ["lock layer (keyboard)", "locked true", s => s.key(`${mod}+Shift+l`), l => l.locked === true],
]) journey("layers", name, async s => { const id = await s.shape(a); await s.pick(id); await s.edit(what, () => act(s), document => verify(byId(document, id))); });
journey("layers", "a locked layer cannot be moved", async s => {
  const id = await s.shape(a);
  await s.pick(id);
  await s.key(`${mod}+Shift+l`);
  const locked = await s.expect("a locked layer", document => byId(document, id).locked);
  await s.tool("selectDirect", "v");
  await s.drag([0.37, 0.4], [0.5, 0.6]);
  await delay(1000);
  assert.deepEqual(await s.doc(), locked, "Dragging a locked layer changed the document");
  s.fact("drag left the document unchanged");
});
const flagSelector = (s, key) => `button[aria-label^="${s.term(key)}: "]`;
const flagButton = async (s, id, key) => (await s.row(id)).locator(flagSelector(s, key)).first();
const pressedState = async (button, value) => assert.equal(await button.getAttribute("aria-pressed"), String(value), "The button announces its state");
for (const [name, key, field, value] of [["eye button hides a layer", "layer_hidden", "visible", false], ["lock button locks a layer", "layer_locked", "locked", true]]) {
  journey("layers", name, async s => {
    const id = await s.shape(a), button = await flagButton(s, id, key);
    await pressedState(button, false);
    await s.edit(`${field} ${value}`, () => button.click(), document => byId(document, id)[field] === value);
    await pressedState(await flagButton(s, id, key), true);
  });
  journey("layers", `${name} from the keyboard`, async s => {
    const id = await s.shape(a);
    await (await s.row(id)).focus();
    await s.tabTo(flagSelector(s, key));
    await s.edit(`${field} ${value}`, () => s.page.keyboard.press("Space"), document => byId(document, id)[field] === value);
  });
}
for (const [name, key, field, value] of [["drag across eye buttons hides several layers in one step", "layer_hidden", "visible", false], ["drag across lock buttons locks several layers in one step", "layer_locked", "locked", true]]) journey("layers", name, async s => {
  const made = [];
  for (const shape of three) made.push(await s.shape(shape));
  const centre = async id => { const b = await (await flagButton(s, id, key)).boundingBox(); assert(b, "Visible button required"); return [b.x + b.width / 2, b.y + b.height / 2]; };
  await s.edit(`all three ${field} ${value}`, async () => {
    await s.page.mouse.move(...await centre(made[0]));
    await s.page.mouse.down();
    await s.page.mouse.move(...await centre(made[2]), { steps: 12 });
    await s.page.mouse.up();
  }, document => made.every(id => byId(document, id)[field] === value));
});

const overlapping = async s => { for (const shape of fixture.overlap) await s.shape(shape); await s.key(`${mod}+a`); await s.counts(2, 2); };
for (const [operation, key] of [["union", "boolean_union"], ["difference", "boolean_subtract"], ["intersection", "boolean_intersect"], ["xor", "boolean_exclude"]]) journey("boolean", `boolean ${operation}`, async s => {
  await overlapping(s);
  await s.edit(`a boolean layer with operation ${operation}`, async () => { await s.press(`boolean.${operation}`, key); await s.press("boolean.apply", "boolean_apply"); }, document => all(document).some(l => l.kind === "boolean" && l.operation === operation && l.children.length === 2));
});
journey("boolean", "flatten boolean", async s => {
  await overlapping(s);
  await s.press("boolean.union");
  await s.press("boolean.apply");
  const combined = await s.expect("a boolean layer", document => all(document).some(l => l.kind === "boolean"));
  await s.pick(all(combined).find(l => l.kind === "boolean").id);
  await s.edit("one plain path", () => s.press("flattenBoolean", "flatten_boolean"), document => !all(document).some(l => l.kind === "boolean") && all(document).some(l => l.kind === "path"));
});

const clip = (name, what, act, verify) => journey("clipboard", name, async s => { const id = await s.shape(a); await s.pick(id); await s.edit(what, () => act(s), (document, before) => verify(document, byId(before, id), id)); });
const copyOf = (document, id) => { const list = document.layers.filter(l => l.id !== id); assert.equal(list.length, 1); return list[0]; };
clip("copy and paste", "a second rectangle, offset", async s => { await s.key(`${mod}+c`); await s.key(`${mod}+v`); }, (d, was, id) => near(box(copyOf(d, id)).w, box(was).w) && !near(box(copyOf(d, id)).x, box(was).x));
clip("paste in place", "a second rectangle exactly on top", async s => { await s.key(`${mod}+c`); await s.key(`${mod}+Shift+v`); }, (d, was, id) => near(box(copyOf(d, id)).x, box(was).x) && near(box(copyOf(d, id)).y, box(was).y));
clip("cut", "no layers", s => s.key(`${mod}+x`), d => d.layers.length === 0);
clip("duplicate", "two rectangles", s => s.key(`${mod}+d`), (d, was, id) => near(box(copyOf(d, id)).h, box(was).h));
clip("delete", "no layers", s => s.key("Delete"), d => d.layers.length === 0);
clip("duplicate by Alt-drag", "original stays, copy moved", async s => { await s.tool("selectDirect", "v"); await s.drag([0.37, 0.4], [0.57, 0.65], { modifiers: ["Alt"] }); }, (d, was, id) => near(box(byId(d, id)).x, box(was).x) && box(copyOf(d, id)).x > box(was).x + 1);
clip("paste via context menu", "two rectangles", async s => { await s.key(`${mod}+c`); await s.click([0.37, 0.4], { button: "right" }); await s.page.getByRole("menuitem", { name: { en: /Paste/, de: /Einfügen/ }[s.locale] }).click(); }, d => d.layers.length === 2);
journey("clipboard", "copy as SVG", async s => {
  const id = await s.shape(a);
  await s.pick(id);
  await s.timed(async () => { await s.click([0.37, 0.4], { button: "right" }); await s.page.getByRole("menuitem", { name: new RegExp(s.term("copy_as_svg")) }).click(); });
  await s.page.waitForFunction(async () => (await navigator.clipboard.readText()).includes("<svg"), undefined, { timeout });
  s.fact("clipboard holds <svg");
});

journey("history", "undo all and redo all", async s => {
  const states = [await s.doc()];
  for (const act of [() => s.shape(a), () => s.shape(b), async () => { await s.key(`${mod}+a`); await s.key(`${mod}+g`); }, () => s.key("ArrowRight"), () => s.key(`${mod}+d`)]) {
    await act();
    states.push(await s.expect("a changed document", document => JSON.stringify(document) !== JSON.stringify(states.at(-1))));
  }
  for (let index = states.length - 2; index >= 0; index--) { await s.timed(() => s.key(`${mod}+z`)); await s.expect(`state ${index} after undo`, document => { assert.deepEqual(document, states[index]); }); }
  for (let index = 1; index < states.length; index++) { await s.key(`${mod}+Shift+z`); await s.expect(`state ${index} after redo`, document => { assert.deepEqual(document, states[index]); }); }
  s.fact(`${states.length - 1} steps undone and redone`);
});

const wheelZoom = async (s, delta) => { await s.page.mouse.move(...await s.at([0.5, 0.5])); await s.page.keyboard.down("Control"); await s.page.mouse.wheel(0, delta); await s.page.keyboard.up("Control"); };
const probe = async s => { const id = await s.shape(a); return box(byId(await s.doc(), id)); };
const viewed = (name, what, act, verify) => journey("view", name, async s => {
  const was = await probe(s);
  await s.key(`${mod}+z`);
  await s.expect("an empty drawing", document => document.layers.length === 0);
  await s.timed(() => act(s));
  const now = await probe(s);
  const pixels = (await s.at(a[1]))[0] - (await s.at(a[0]))[0];
  assert(verify(now, was, pixels), `Expected ${what}; rectangle before ${JSON.stringify(was)}, after ${JSON.stringify(now)}`);
  s.fact(what);
});
viewed("zoom in (keys)", "the same screen drag draws a smaller rectangle", s => s.key(`${mod}+=`), (now, was) => now.w < was.w * 0.95);
viewed("zoom out (keys)", "the same screen drag draws a larger rectangle", s => s.key(`${mod}+-`), (now, was) => now.w > was.w * 1.05);
viewed("zoom by wheel", "the same screen drag draws a smaller rectangle", s => wheelZoom(s, -240), (now, was) => now.w < was.w * 0.95);
viewed("zoom to 100 %", "one document unit per screen pixel: rectangle as wide as the drag", async s => { await s.key(`${mod}+=`); await s.key(`${mod}+0`); }, (now, was, pixels) => near(now.w, pixels, 2));
viewed("zoom command Zoom In", "the same screen drag draws a smaller rectangle", async s => (await s.command("zoomIn", "view")).click(), (now, was) => now.w < was.w * 0.95);
viewed("pan by middle drag", "the same screen drag draws at another place", s => s.drag([0.5, 0.5], [0.6, 0.6], { button: "middle" }), (now, was) => !near(now.x, was.x, 2) && near(now.w, was.w, 1));
journey("view", "zoom, median of 5", async s => {
  await s.shape(a);
  const document = await s.doc();
  for (let turn = 0; turn < 5; turn++) await s.timed(() => wheelZoom(s, turn % 2 ? 240 : -240));
  assert.deepEqual(await s.doc(), document, "Zooming edited the document");
  s.fact("5 zoom steps, document unchanged");
});
for (const [name, chord] of [["fit drawing", "Shift+1"], ["fit selection", "Shift+2"]]) journey("view", name, async s => {
  const id = await s.shape(a);
  await s.pick(id);
  await s.key(`${mod}+-`);
  const document = await s.doc(), before = await s.settled();
  await s.timed(() => s.key(chord));
  assert(!(await s.settled()).equals(before), "The view did not change");
  assert.deepEqual(await s.doc(), document);
  s.fact("view changed, document unchanged");
});
for (const [name, command] of [["show grid", "setGridVisible"], ["show rulers", "setRulersVisible"]]) journey("view", name, async s => {
  await s.shape(a);
  const document = await s.doc(), before = await s.settled();
  await s.timed(async () => (await s.command(command, "view")).click());
  assert(!(await s.settled()).equals(before), `${command} changed nothing on screen`);
  assert.deepEqual(await s.doc(), document);
  s.fact("canvas changed, document unchanged");
});
journey("view", "second tab reads only: view, zoom, no edit, then take over", async s => {
  assert(await s.page.locator("[data-semio-save-state]").count(), "Needs a build that keeps documents in the browser (VITE_S_BROWSER_STORE=1)");
  await s.shape(a);
  await s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible" });
  const document = await s.doc(), other = await s.page.context().newPage();
  try {
    await other.goto(s.page.url());
    await other.locator('[data-semio-save-state="browser-follower"]').waitFor({ state: "visible" });
    const canvas = other.locator('[data-surface-role="viewer"] canvas').first();
    await canvas.waitFor({ state: "visible" });
    const shown = async () => { await delay(500); return canvas.screenshot(); };
    const first = await shown(), box = await canvas.boundingBox();
    await canvas.click();
    await other.keyboard.press(`${mod}+=`);
    const zoomed = await shown();
    assert(!zoomed.equals(first), "Zooming the read-only tab changed nothing");
    await other.keyboard.press("r");
    await other.mouse.move(box.x + box.width * 0.6, box.y + box.height * 0.6);
    await other.mouse.down();
    await other.mouse.move(box.x + box.width * 0.8, box.y + box.height * 0.8, { steps: 8 });
    await other.mouse.up();
    await other.keyboard.press("Delete");
    assert((await shown()).equals(zoomed), "The read-only tab changed its picture after an edit attempt");
    assert.deepEqual(await s.doc(), document, "The read-only tab edited the document");
    await other.getByRole("button", { name: { en: "Edit here (take over from the other tab)", de: "Hier bearbeiten (vom anderen Tab übernehmen)" }[s.locale], exact: true }).first().click();
    await other.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible" });
    await s.page.locator('[data-semio-save-state="browser-follower"]').waitFor({ state: "visible" });
    s.fact("second tab: picture and zoom, no edit; take over moved the writer");
  } finally {
    await other.close();
  }
});
journey("view", "snap to grid", async s => {
  await s.key(`${mod}+Shift+u`);
  const now = await probe(s);
  assert([now.x, now.y, now.w, now.h].every(value => near(value / 10, Math.round(value / 10), 0.001)), `Not on the 10-unit grid: ${JSON.stringify(now)}`);
  s.fact("x, y, width, height are multiples of 10");
});
journey("view", "snap to objects", async s => {
  const x = await s.shape(a), y = await s.shape([[0.62, 0.55], [0.72, 0.7]]);
  await s.tool("selectDirect", "v");
  await s.edit("left edges equal after a near drop", () => s.drag([0.67, 0.625], [0.35, 0.625], { offset: [3, 0] }), document => near(box(byId(document, y)).x, box(byId(document, x)).x, 0.001));
});
journey("view", "set artboard size", async s => { await s.edit("artboard width 640", async () => { await s.key(`${mod}+Shift+a`); await s.field("artboard.width", 640, "width"); }, document => Number(document.artboard?.width) === 640); });
journey("view", "fit artboard to drawing", async s => { await s.shape(a); await s.key(`${mod}+Shift+a`); await s.edit("artboard equals the rectangle", () => s.press("artboard.fit", "fit_artboard_to_drawing"), document => near(Number(document.artboard.width), box(document.layers[0]).w, 2)); });
const guideList = document => Object.entries(document.guides ?? {}).map(([id, guide]) => ({ id, ...guide }));
const guideEdit = (s, what, act, verify) => s.edit(what, act, (document, before) => verify(guideList(document), guideList(before), document));
const guideSection = async (s, act) => { await (await s.inspector("guides")).click(); return act(); };
const addedByCommand = async (s, value) => {
  const form = await s.form("addGuide", "document");
  await form.arg("value").fill(String(value));
  await form.execute.click();
  return guideList(await s.expect("a guide", document => guideList(document).length === 1))[0];
};
const rulersShown = async s => { await (await s.command("setRulersVisible", "view")).click(); await s.tool("selectDirect", "v"); await s.settled(); };
const pullFromLeftRuler = async (s, to) => {
  const [left] = await s.at([0, 0.5]), [x, y] = await s.at(to);
  for (const inset of [0, 40, 56, 72, 96, 240, 320]) {
    await s.clear(...s.way([left + inset + 10, y], [x, y]));
    await s.page.mouse.move(left + inset + 10, y);
    await s.page.mouse.down();
    await s.page.mouse.move(x, y, { steps: 12 });
    await s.page.mouse.up();
    await delay(500);
    if (guideList(await s.doc()).length) return;
  }
};
journey("view", "guides: drag from the ruler", async s => {
  await rulersShown(s);
  await guideEdit(s, "one vertical guide", () => pullFromLeftRuler(s, [0.5, 0.5]), guides => guides.length === 1 && guides[0].axis === "x");
});
journey("view", "guides: add by command with a position", s => guideEdit(s, "vertical guide at 120", () => addedByCommand(s, 120), guides => guides.length === 1 && guides[0].axis === "x" && Number(guides[0].position) === 120));
journey("view", "guides: add from the inspector", s => guideEdit(s, "one vertical guide", () => guideSection(s, () => s.press("guides.add.x")), guides => guides.length === 1 && guides[0].axis === "x"));
journey("view", "guides: move by number", async s => {
  const { id } = await addedByCommand(s, 40);
  await guideEdit(s, "guide at 120", () => s.field(`guides.${id}.position`, 120), guides => Number(guides[0]?.position) === 120);
});
journey("view", "guides: move by drag", async s => {
  await rulersShown(s);
  await pullFromLeftRuler(s, [0.5, 0.5]);
  await guideEdit(s, "the same guide further right", () => s.drag([0.5, 0.5], [0.6, 0.5]), (guides, was) => guides.length === 1 && guides[0].id === was[0].id && Number(guides[0].position) > Number(was[0].position));
});
journey("view", "guides: delete", async s => {
  const { id } = await addedByCommand(s, 120);
  await guideEdit(s, "no guide", () => s.press(`guides.${id}.delete`), guides => guides.length === 0);
});
journey("view", "guides: lock", async s => {
  await rulersShown(s);
  await pullFromLeftRuler(s, [0.5, 0.5]);
  const [{ id }] = guideList(await s.doc());
  await guideEdit(s, "a locked guide", () => s.press(`guides.${id}.lock`), guides => guides[0]?.locked === true);
  const locked = await s.doc();
  await s.drag([0.5, 0.5], [0.6, 0.5]);
  await delay(1000);
  assert.deepEqual(await s.doc(), locked, "Dragging a locked guide changed the document");
  s.fact("drag left the locked guide in place");
});
journey("view", "guides: hide all", async s => {
  await addedByCommand(s, 120);
  const document = await s.doc(), before = await s.settled();
  await s.timed(async () => (await s.command("setGuidesVisible", "view")).click());
  assert(!(await s.settled()).equals(before), "setGuidesVisible changed nothing on screen");
  assert.deepEqual(await s.doc(), document);
  s.fact("guide hidden, document unchanged");
});
journey("view", "guides: snap to a guide", async s => {
  await rulersShown(s);
  await pullFromLeftRuler(s, [0.5, 0.5]);
  const [{ position }] = guideList(await s.doc());
  await s.tool("shapeRect", "r");
  await s.edit("left edge on the guide", () => s.page.mouse.move(0, 0).then(async () => { const [x, y] = await s.at([0.5, 0.3]), [r, t] = await s.at([0.7, 0.5]); await s.clear(...s.way([x + 3, y], [r, t])); await s.page.mouse.move(x + 3, y); await s.page.mouse.down(); await s.page.mouse.move(r, t, { steps: 12 }); await s.page.mouse.up(); }), document => near(box(all(document)[0]).x, Number(position), 0.001));
});

const imported = { name: "journey.svg", mimeType: "image/svg+xml", buffer: Buffer.from(fixture.svg) };
journey("file", "import SVG", s => s.edit(`a layer filled ${hex}`, () => s.importFile("importDocument", imported), document => all(document).some(l => colour(l.attributes.fill?.color, hex))));
journey("file", "import a picture", async s => {
  const png = Buffer.from(await s.page.evaluate(() => { const c = document.createElement("canvas"); c.width = 40; c.height = 30; const g = c.getContext("2d"); g.fillStyle = "#e0401f"; g.fillRect(0, 0, 40, 30); return c.toDataURL("image/png").split(",")[1]; }), "base64");
  await s.edit("one image layer with its asset", async () => {
    const form = await s.runtime.commands.openCommandForm(s.page, { ...shared.exportCommand, category: "document", command: "addLayer" });
    await form.arg("kind").click();
    await s.page.getByRole("option", { name: s.term("kind_image"), exact: true }).click();
    const [chooser] = await Promise.all([s.page.waitForEvent("filechooser"), form.execute.click()]);
    await chooser.setFiles({ name: "journey.png", mimeType: "image/png", buffer: png });
  }, document => all(document).some(l => l.kind === "image" && document.assets?.[l.imageKey]));
});
journey("file", "save JSON and import it again", async s => {
  await s.shape(a);
  const saved = await s.doc();
  await s.key(`${mod}+a`);
  await s.key("Delete");
  await s.expect("an empty drawing", d => d.layers.length === 0);
  await s.timed(() => s.importFile("importDocument", { name: "journey.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(saved)) }));
  await s.expect("the saved layers", d => { assert.deepEqual(d.layers, saved.layers); });
  s.fact("layers identical after re-import");
});
const exported = (name, format, verify) => journey("file", `export ${name}`, async s => {
  const id = await s.shape(a);
  const painted = byId(await s.doc(), id).attributes.fill?.color;
  assert(painted, "The drawn rectangle has a fill");
  s.paint = painted.slice(0, 3).map(channel => Math.round(Number(channel) * 255));
  const started = performance.now(), bytes = await s.download(format, `journey.${name.toLowerCase()}`);
  s.times.push(performance.now() - started);
  s.fact(await verify(s, bytes));
});
exported("PNG", "PNG", async (s, bytes) => {
  const image = await s.runtime.canvas.loadImage(bytes), target = s.runtime.canvas.createCanvas(image.width, image.height).getContext("2d");
  target.drawImage(image, 0, 0);
  const pixels = target.getImageData(0, 0, image.width, image.height).data;
  let painted = 0;
  for (let index = 0; index < pixels.length; index += 4) if (s.paint.every((value, channel) => Math.abs(pixels[index + channel] - value) <= 8)) painted++;
  assert(painted > 100, `PNG paints only ${painted} pixels of the fill ${s.paint}`);
  return `PNG ${image.width}×${image.height}, ${painted} pixels of the fill ${s.paint}`;
});
exported("SVG", "SVG", async (s, bytes) => {
  const parsed = await s.page.evaluate(text => { const d = new DOMParser().parseFromString(text, "image/svg+xml"); return { root: d.documentElement.localName, errors: d.querySelectorAll("parsererror").length, shapes: d.querySelectorAll("path,rect").length }; }, bytes.toString("utf8"));
  assert(parsed.root === "svg" && !parsed.errors && parsed.shapes > 0, JSON.stringify(parsed));
  return `SVG parses, ${parsed.shapes} shapes`;
});
exported("PDF", "PDF", async (s, bytes) => { const page = await s.runtime.oracle.assertPdfPainting(bytes, 1); return `PDF 1 page ${page.width}×${page.height} renders`; });

const survivors = async s => { await s.shape(a); await writeText(s).catch(() => undefined); await s.key(`${mod}+a`); return s.doc(); };
journey("reload", "reload keeps the drawing", async s => {
  const saved = await survivors(s);
  const started = performance.now();
  await s.page.reload({ waitUntil: "domcontentloaded", timeout: bootTimeout });
  await s.ready();
  s.times.push(performance.now() - started);
  await s.expect("the same layers after reload", d => { assert.deepEqual(d.layers, saved.layers); });
  s.fact(`${saved.layers.length} layers identical after reload`);
  assertOneBrowserStore(await s.page.evaluate(async () => (await indexedDB.databases()).map(database => database.name)));
});
journey("reload", "reload with an attached folder", async s => {
  const target = join(s.folder, `document-${Date.now()}`);
  mkdirSync(target, { recursive: true });
  const panel = s.page.locator('[data-slot="panel"][id="framework.panelTab.s-sync-status"]').first();
  const card = async () => {
    if (!await panel.isVisible()) await s.byDomId("s-sync-status").click();
    const folder = s.byDomId("framework.sync.folder");
    if (!await folder.isVisible()) await s.byDomId("ui.utilities.group.sync").click();
    await folder.click();
  };
  await card();
  await s.byDomId("framework.sync.folder.path").fill(target);
  await s.page.getByRole("button", { name: /^(attach|verbinden)$/i }).click();
  await s.byDomId("framework.sync.folder.path").waitFor({ state: "hidden" });
  await s.page.keyboard.press("Escape");
  const saved = await survivors(s);
  await s.page.waitForFunction(() => [...document.querySelectorAll("[data-semio-sync-status]")].some(e => /(?:^|·)\s*(?:saved|gespeichert)(?:\s*·|$)/i.test(e.textContent ?? "")), undefined, { timeout: 60000 }).catch(() => undefined);
  const started = performance.now();
  await s.page.reload({ waitUntil: "domcontentloaded", timeout: bootTimeout });
  await s.ready();
  await s.byDomId("s-folder-reconnect").click();
  s.times.push(performance.now() - started);
  await s.expect("the same layers after reconnect", d => { assert.deepEqual(d.layers, saved.layers); });
  s.fact("layers identical after reload and reconnect");
});

const keys = async (s, list) => { await s.page.locator('[data-surface-role="editor"] [data-drawing-surface]').first().focus(); await delay(GESTURE_GAP_MS); for (const key of list) await s.key(key); };
const keyboardShape = async (s, tool = "shapeRect") => {
  const spec = fixture.drawingTools.find(entry => entry.tool === tool);
  if (spec.key) await s.key(spec.key);
  else { await s.button(tool); await s.tabTo(`[id="${tool}"]`); await s.page.keyboard.press("Enter"); }
  await keys(s, spec.keys);
};
for (const spec of fixture.drawingTools) journey("keyboard", `keyboard draws ${spec.tool}`, s => creation(s, "one new layer", () => keyboardShape(s, spec.tool), l => !!l.id));
journey("keyboard", "keyboard writes text", s => creation(s, `text ${fixture.typed}`, async () => { await keys(s, ["t", "ArrowUp", "Enter"]); await s.typeText(fixture.typed); await s.page.keyboard.press("Escape"); }, l => l.content === fixture.typed));
const outline = s => s.page.locator('[data-canvas-outline] [role="listbox"]').first();
const keyboardPair = async s => { await keyboardShape(s); await s.expect("one rectangle", d => d.layers.length === 1); await keyboardShape(s, "shapeEllipse"); return s.expect("two layers", d => d.layers.length === 2); };
const keyboardEdit = (name, what, act, verify) => journey("keyboard", name, async s => { await keyboardPair(s); await s.edit(what, () => act(s), verify); });
keyboardEdit("keyboard selects in the outline and deletes", "one layer left", async s => { await s.key(`${mod}+Shift+a`); await outline(s).focus(); await s.page.keyboard.press("Home"); await s.page.keyboard.press(" "); await s.counts(2, 1); await s.key("Delete"); }, d => d.layers.length === 1);
keyboardEdit("keyboard moves", "positions changed", async s => { await s.key(`${mod}+a`); await s.key("Shift+ArrowRight"); }, (d, was) => d.layers.every((l, i) => box(l).x > box(was.layers[i]).x));
keyboardEdit("keyboard groups", "one group", s => keys(s, [`${mod}+a`, `${mod}+g`]), d => d.layers.length === 1 && d.layers[0].kind === "group");
keyboardEdit("keyboard orders", "order swapped", async s => { await s.key(`${mod}+Shift+a`); await outline(s).focus(); await s.page.keyboard.press("Home"); await s.page.keyboard.press(" "); await s.key(`${mod}+]`); }, (d, was) => ids(d).join() === ids(was).reverse().join());
keyboardEdit("keyboard duplicates and pastes", "four layers", s => keys(s, [`${mod}+a`, `${mod}+c`, `${mod}+v`]), d => d.layers.length === 4);
const tabbed = async (s, id, value) => {
  await s.panel("inspection");
  await s.surface.focus();
  await s.tabTo(`[id="drawing-inspector.${id}"]`);
  if (value === undefined) return s.page.keyboard.press("Enter");
  await s.page.keyboard.press(`${mod}+a`);
  await s.page.keyboard.type(String(value));
  await s.page.keyboard.press("Tab");
};
const keyboardPanel = (name, what, id, value, verify) => journey("keyboard", name, async s => {
  await keyboardShape(s);
  await s.expect("one rectangle", d => d.layers.length === 1);
  await s.key(`${mod}+a`);
  await s.edit(what, () => tabbed(s, id, value), d => verify(d.layers[0]));
});
keyboardPanel("keyboard sets fill colour", "fill colour", "fillColor.input", fixture.colour, l => colour(l.attributes.fill?.color, fixture.colour));
keyboardPanel("keyboard sets opacity", "opacity 0.5", "opacity.input", 0.5, l => near(Number(l.opacity), 0.5, 0.001));
keyboardPanel("keyboard scales by typed width", "width 250", "setWidth.input", 250, l => near(box(l).w, 250));
keyboardPanel("keyboard rotates by typed angle", "rotation set", "setRotation.input", 30, l => Math.abs(Number(l.transform.rotation)) > 0.2);
journey("keyboard", "keyboard aligns", async s => { await keyboardPair(s); await s.key(`${mod}+a`); await s.edit("left edges equal", () => tabbed(s, "alignLeft"), d => same(d.layers.map(l => box(l).x))); });
journey("keyboard", "keyboard unites", async s => { await keyboardPair(s); await s.key(`${mod}+a`); await s.edit("a boolean layer", async () => { await tabbed(s, "boolean.union"); await tabbed(s, "boolean.apply"); }, d => all(d).some(l => l.kind === "boolean")); });
journey("keyboard", "keyboard exports SVG", async s => {
  await keyboardShape(s);
  await s.command("exportDocument", "transfer");
  await s.surface.focus();
  await s.tabTo('[id$="exportDocument"]');
  await s.page.keyboard.press("Enter");
  await s.tabTo('[id$="exportDocument.arg.format.input"]');
  await s.page.keyboard.press("Enter");
  await s.page.keyboard.type("SVG");
  await s.page.keyboard.press("Enter");
  await s.tabTo('[id^="command-"][id$="exportDocument-execute"]');
  const started = performance.now();
  const [download] = await Promise.all([s.page.waitForEvent("download"), s.page.keyboard.press("Enter")]);
  s.times.push(performance.now() - started);
  assert(readFileSync(await download.path(), "utf8").includes("<svg"));
  s.fact("downloaded an SVG with the keyboard alone");
});

journey("large", "large document (1000 layers): import, drag median of 5", async s => {
  const { columns, rows, cell } = fixture.large, count = columns * rows;
  const rects = Array.from({ length: count }, (_, i) => `<rect x="${(i % columns) * cell}" y="${Math.floor(i / columns) * cell}" width="${cell - 4}" height="${cell - 4}" fill="${fixture.colour}"/>`);
  const started = performance.now();
  await s.importFile("importDocument", { name: "large.svg", mimeType: "image/svg+xml", buffer: Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${columns * cell} ${rows * cell}">${rects.join("")}</svg>`) });
  await s.page.waitForFunction(count => [...document.querySelectorAll('[data-canvas-outline] [role="option"]')].some(o => Number(o.getAttribute("aria-setsize")) >= count), count, { timeout: 180000 });
  s.fact(`import ${Math.round(performance.now() - started)} ms`);
  await s.expect(`${count} layers`, d => all(d).length >= count);
  await s.key("Shift+1");
  await s.tool("selectDirect", "v");
  for (let turn = 0; turn < 5; turn++) await s.timed(() => s.drag([0.5, 0.5], [turn % 2 ? 0.4 : 0.6, 0.55]));
  s.fact(`${count} layers, 5 drags`);
}, { budget: 420000 });

const layerCap = Number(source(join(drawing, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🦀️.rs")).match(/max_nodes:(\d+)/)[1]);
const oversize = layerCap + 76, gridColumns = Math.ceil(Math.sqrt(oversize)), gridCell = 24, lastColour = "#ff00ff";
const gridAt = index => [(index % gridColumns) * gridCell, Math.floor(index / gridColumns) * gridCell];
const oversizedSvg = () => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${gridColumns * gridCell} ${gridColumns * gridCell}">${Array.from({ length: oversize }, (_, i) => `<rect x="${gridAt(i)[0]}" y="${gridAt(i)[1]}" width="20" height="20" fill="${i === oversize - 1 ? lastColour : fixture.colour}"/>`).join("")}</svg>`;
const oversizedDrawing = async s => {
  const id = await s.shape(a);
  await s.pick(id);
  await s.field("fillColor.input", fixture.colour);
  const saved = await s.expect("a filled rectangle", d => colour(d.layers[0].attributes.fill?.color, fixture.colour)), [template] = saved.layers;
  const like = (old, value) => typeof old === "string" ? String(value) : value;
  const layers = Array.from({ length: oversize }, (_, i) => {
    const layer = structuredClone(template), [x, y] = gridAt(i);
    layer.id = `cap-${i}`;
    for (const [key, value] of Object.entries({ x, y, width: 20, height: 20 })) layer.rect[key] = like(layer.rect[key], value);
    for (const [key, value] of Object.entries({ x: 0, y: 0, scaleX: 1, scaleY: 1, shear: 0, rotation: 0 })) if (key in layer.transform) layer.transform[key] = like(layer.transform[key], value);
    if (i === oversize - 1) [1, 0, 1].forEach((value, channel) => { layer.attributes.fill.color[channel] = like(layer.attributes.fill.color[channel], value); });
    return layer;
  });
  await s.blank();
  await s.expect("an empty drawing", d => d.layers.length === 0);
  return JSON.stringify({ ...saved, layers });
};
const saysCap = (locale, text) => (locale === "de" ? /ebene/i : /layer/i).test(text) && (locale === "de" ? /zu viele|höchstens|maximal|obergrenze|grenze|limit|begrenzt|überschr|1[.\s\u00a0\u202f']?024/i : /too many|limit|maximum|at most|exceed|1[,\s\u00a0\u202f']?024/i).test(text);
const listen = page => page.evaluate(() => {
  const visible = () => [...document.body.querySelectorAll("*")].filter(e => (e.matches('[role="alert"],[role="status"]') || [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim())) && e.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true }) && e.getBoundingClientRect().width > 1).map(e => e.innerText?.replace(/\s+/g, " ").trim()).filter(text => text && text.length <= 400);
  const before = new Set(visible()), said = window.__said = new Set();
  clearInterval(window.__listening);
  window.__listening = setInterval(() => { for (const text of visible()) if (!before.has(text)) said.add(text); }, 250);
});
const lastLayerDrawn = async s => {
  await s.key("Shift+1");
  const image = await s.runtime.canvas.loadImage(await s.settled()), target = s.runtime.canvas.createCanvas(image.width, image.height).getContext("2d");
  target.drawImage(image, 0, 0);
  const pixels = target.getImageData(0, 0, image.width, image.height).data;
  for (let index = 0; index < pixels.length; index += 4) if (pixels[index] > 215 && pixels[index + 1] < 40 && pixels[index + 2] > 215) return true;
  return false;
};
/** 🧱️ Above the scene cap (📋️prepare max_nodes) the interface says so in words, or every layer is drawn and exportable. */
const overCap = (verb, prepare) => journey("limits", `${verb} over cap`, async s => {
  const act = await prepare(s);
  await listen(s.page);
  const started = performance.now();
  await act();
  let seen = "no layer count read", checked = 0;
  while (performance.now() - started < 120000) {
    const message = (await s.page.evaluate(() => [...window.__said])).find(text => saysCap(s.locale, text));
    if (message) return s.fact(`the interface says: "${message}"`);
    if (performance.now() - started > 10000 && performance.now() - checked > 15000) {
      checked = performance.now();
      try {
        const count = all(await s.doc()).length;
        seen = `the document has ${count} of ${oversize} layers`;
        if (count >= oversize) {
          const drawn = await lastLayerDrawn(s), exportedShapes = (await s.download("SVG", "cap.svg")).toString("utf8").match(/<(?:rect|path)[\s/>]/g)?.length ?? 0;
          if (drawn && exportedShapes >= oversize) return s.fact(`all ${count} layers: last one drawn, ${exportedShapes} shapes exported`);
          seen += `, last layer ${drawn ? "drawn" : "not drawn"}, ${exportedShapes} shapes in the SVG`;
        }
      } catch (error) { seen = `no export: ${String(error.message).split("\n")[0].slice(0, 120)}`; }
    }
    await delay(500);
  }
  const said = (await s.page.evaluate(() => [...window.__said])).filter(text => /layer|ebene|limit|invalid|ungültig|refus|abgelehnt|fail|fehl/i.test(text)).slice(0, 3);
  assert.fail(`Cut or blank without words: ${seen}; no visible ${s.locale.toUpperCase()} message states the ${layerCap}-layer cap${said.length ? ` (only: ${said.join(" / ")})` : ""}`);
}, { budget: 420000 });
overCap("open", async s => {
  const buffer = Buffer.from(await oversizedDrawing(s));
  return () => s.importFile("importDocument", { name: "over-cap.json", mimeType: "application/json", buffer });
});
overCap("paste", async s => {
  await s.page.evaluate(text => navigator.clipboard.writeText(text), oversizedSvg());
  return () => s.key(`${mod}+v`);
});
overCap("import", async s => () => s.importFile("importDocument", { name: "over-cap.svg", mimeType: "image/svg+xml", buffer: Buffer.from(oversizedSvg()) }));
const lifetime = { edits: 9000, batch: 250, near: [7500, 8300], step: 10 };
/** 📚️ One document takes `lifetime.edits` keyboard nudges, each one command and one edit; the exported x counts the edits that exist. */
journey("limits", "nine thousand edits of one document", async s => {
  const id = await s.shape(a);
  await s.pick(id);
  const x = async () => Number(byId(await s.doc(), id).transform.x);
  const settledX = async () => {
    let previous = await x();
    for (const deadline = Date.now() + 120000; Date.now() < deadline;) {
      await delay(1000);
      const next = await x();
      if (next === previous) return next;
      previous = next;
    }
    throw Error(`The document never stopped changing, last x ${previous}`);
  };
  const origin = await x();
  await s.key("ArrowRight");
  await s.expect("one nudge", d => Number(byId(d, id).transform.x) !== origin);
  const step = await x() - origin;
  await listen(s.page);
  let applied = 1;
  while (applied < lifetime.edits) {
    const count = Math.min(applied >= lifetime.near[0] && applied < lifetime.near[1] ? lifetime.step : lifetime.batch, lifetime.edits - applied);
    await s.surface.focus();
    for (let index = 0; index < count; index++) await s.page.keyboard.press("ArrowRight");
    const reached = Math.round((await settledX() - origin) / step);
    console.log(`[accept] ${s.locale} edits ${reached} of ${applied + count}`);
    const said = (await s.page.evaluate(() => [...window.__said])).filter(text => /histor|verlauf|limit|full|voll|refus|abgelehnt|fail|fehl|fault|fehler/i.test(text)).slice(0, 3);
    const logged = s.consoleErrors.find(text => /capacity|mutation dag|plugin\.internal/i.test(text));
    if (reached < applied + count || said.length || logged) assert.fail(`Stops at ${reached} of ${lifetime.edits} edits; ${said.length ? `the interface says: "${said.join(" / ")}"` : `no visible ${s.locale.toUpperCase()} message`}${logged ? `; console: ${logged}` : ""}`);
    applied = reached;
  }
  await s.key(`${mod}+z`);
  await s.expect(`undo after ${applied} edits`, d => near(Number(byId(d, id).transform.x), origin + (applied - 1) * step, 0.001));
  s.fact(`${applied} edits applied, the last one undone`);
}, { budget: 3600000, onDemand: true });

registerBasics(journey, { a, b, three, fixture, all, ids, byId, box, colour, near, penPath, writeText, stroke, openFileMenu: s => openFileMenu(s), delay, mod, manifest, at });
if (process.argv.includes("--probe")) { const probeFile = process.argv[process.argv.indexOf("--probe") + 1]; journey("probe", "probe", s => import(pathToFileURL(resolve(probeFile)).href).then(module => module.default(Object.assign(s, { pen: fixture.pen, stroke: fixture.pencil }), { a, b, fixture, penPath, nodes, all, byId, mod })), { onDemand: true, bare: process.argv.includes("--bare"), budget: Number(process.env.PROBE_BUDGET ?? 240000) }); }
/** 🐣️ A newcomer: press V, click, drag, scale, Alt-drag a copy, Shift-click a second, delete, undo all. */
journey("newcomer", "newcomer", async s => {
  const id = await s.shape(a), drawn = await s.doc();
  await s.key("v");
  await s.click([(a[0][0] + a[1][0]) / 2, (a[0][1] + a[1][1]) / 2]);
  await s.counts(1, 1);
  await s.drag([0.37, 0.4], [0.47, 0.5]);
  const moved = await s.expect("the dragged rectangle moved", d => box(byId(d, id)).x > box(byId(drawn, id)).x + 1);
  await s.drag([a[1][0] + 0.1, a[1][1] + 0.1], [a[1][0] + 0.18, a[1][1] + 0.2]);
  const scaled = await s.expect("the corner handle scaled it", d => box(byId(d, id)).w > box(byId(moved, id)).w * 1.1);
  await s.drag([0.47, 0.5], [0.67, 0.75], { modifiers: ["Alt"] });
  const copied = await s.expect("an Alt-dragged copy beside an unmoved original", d => d.layers.length === 2 && near(box(byId(d, id)).x, box(byId(scaled, id)).x));
  await s.key(`${mod}+Shift+a`);
  await s.counts(2, 0);
  await s.click([0.45, 0.45]);
  await s.counts(2, 1);
  await s.click([0.72, 0.8], { modifiers: ["Shift"] });
  await s.counts(2, 2);
  await s.key("Delete");
  await s.expect("both deleted", d => d.layers.length === 0);
  for (let turn = 0; turn < 5; turn++) { await s.key(`${mod}+z`); await delay(500); }
  await s.expect("five undos back to an empty drawing", d => d.layers.length === 0);
  s.fact("moved, scaled, copied, both selected, deleted, undone");
  assert(copied.layers.length === 2);
});
const openFileMenu = async s => {
  for (const name of ["artifact", "inspection"]) if (await s.page.locator(`[data-slot="panel"][id="framework.panelTab.framework.panel.${name}"]`).first().isVisible()) await s.page.locator(`button[id="framework.panel.${name}"]`).first().click();
  await s.page.getByText({ en: "File", de: "Datei" }[s.locale], { exact: true }).first().click();
};
const openLibraryDocument = async (s, position) => {
  await openFileMenu(s);
  await s.page.getByRole("menuitem", { name: { en: /Documents in this browser/, de: /Dokumente in diesem Browser/ }[s.locale] }).first().click();
  const rows = s.page.locator('[data-semio-document-id] [data-semio-action="open"]');
  await rows.first().waitFor({ state: "visible" });
  await rows.nth(position).click();
  await s.ready();
};
const shownLayers = async s => {
  const status = s.page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  if (!await status.isVisible()) await s.page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click();
  await delay(800);
  return Number((await status.textContent()).match(/(\d+) (?:layers?|Ebenen?)/)[1]);
};
for (const [name, label] of [["new document", { en: /^New document$/, de: /^Neues Dokument$/ }]]) journey("documents", `${name} leaves the drawing before it unchanged`, async s => {
  await s.page.setViewportSize({ width: 2400, height: 1000 });
  for (const at of three) await s.shape(at);
  await s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible" });
  const first = await shownLayers(s);
  await openFileMenu(s);
  await s.page.getByRole("menuitem", { name: label[s.locale] }).first().click();
  await delay(5000);
  await s.ready();
  const born = await shownLayers(s);
  assert(born + 1 < first, `The new document shows ${born} layers, the one before ${first}`);
  await s.tool("shapeRect", "r");
  await s.drag(...b);
  await delay(5000);
  await s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible" });
  assert.equal(await shownLayers(s), born + 1, "The new document did not take the shape");
  await openLibraryDocument(s, 1);
  await delay(3000);
  assert.equal(await shownLayers(s), first, "The drawing before changed");
  s.fact(`${name}: the drawing before kept its ${first} layers`);
});

//#region 🔖️Preview leftovers
/** 🧫️ Drawings a visitor of the preview left in the browser: `make` writes the store and files from the preview build, the second journey plants that store before a later build starts. */
const leftovers = join(ticket, "🧫️preview-leftovers"), storeFile = join(leftovers, "store.json");
const dumpStores = page => page.evaluate(async () => {
  const bytes = async value => value instanceof ArrayBuffer ? { $buffer: Array.from(new Uint8Array(value)) } : ArrayBuffer.isView(value) ? { $bytes: Array.from(new Uint8Array(value.buffer, value.byteOffset, value.byteLength)) } : value instanceof Blob ? { $blob: Array.from(new Uint8Array(await value.arrayBuffer())), type: value.type } : Array.isArray(value) ? Promise.all(value.map(bytes)) : value && typeof value === "object" ? Object.fromEntries(await Promise.all(Object.entries(value).map(async ([key, entry]) => [key, await bytes(entry)]))) : value;
  const done = request => new Promise((resolve, reject) => { request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
  const out = [];
  for (const { name } of await indexedDB.databases()) {
    const database = await done(indexedDB.open(name)), stores = [];
    for (const storeName of database.objectStoreNames) {
      const store = database.transaction(storeName).objectStore(storeName), keys = done(store.getAllKeys()), values = done(store.getAll());
      const indexes = [...store.indexNames].map(index => { const found = store.index(index); return { name: index, keyPath: found.keyPath, unique: found.unique, multiEntry: found.multiEntry }; });
      stores.push({ name: storeName, keyPath: store.keyPath, autoIncrement: store.autoIncrement, indexes, keys: await keys, values: await values });
    }
    for (const store of stores) store.values = await bytes(store.values);
    out.push({ name, version: database.version, stores });
    database.close();
  }
  return out;
});
const plantStores = (page, databases) => page.evaluate(async databases => {
  const revive = value => Array.isArray(value) ? value.map(revive) : value && typeof value === "object" ? value.$buffer ? new Uint8Array(value.$buffer).buffer : value.$bytes ? new Uint8Array(value.$bytes) : value.$blob ? new Blob([new Uint8Array(value.$blob)], { type: value.type }) : Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, revive(entry)])) : value;
  for (const { name, version, stores } of databases) {
    const database = await new Promise((resolve, reject) => {
      const request = indexedDB.open(name, version);
      request.onupgradeneeded = () => { for (const store of stores) { const made = request.result.createObjectStore(store.name, { keyPath: store.keyPath, autoIncrement: store.autoIncrement }); for (const index of store.indexes) made.createIndex(index.name, index.keyPath, index); } };
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    for (const store of stores) await new Promise((resolve, reject) => {
      const transaction = database.transaction(store.name, "readwrite"), held = transaction.objectStore(store.name);
      store.values.forEach((value, index) => held.put(revive(value), ...(store.keyPath === null ? [store.keys[index]] : [])));
      transaction.oncomplete = resolve;
      transaction.onerror = () => reject(transaction.error);
    });
    database.close();
  }
}, databases);
const openLibrary = async s => {
  await openFileMenu(s);
  await s.page.getByRole("menuitem", { name: { en: /Documents in this browser/, de: /Dokumente in diesem Browser/ }[s.locale] }).first().click();
  await s.page.locator("[data-semio-document-library] [data-semio-document-id]").first().waitFor({ state: "visible" });
  return s.page.locator("[data-semio-document-library] [data-semio-document-id]");
};
const saveRow = async (s, row, name) => {
  const [download] = await Promise.all([s.page.waitForEvent("download", { timeout: 30000 }), row.locator('[data-semio-action="save"]').click()]);
  await download.saveAs(join(leftovers, name));
};
const PICKERS_OFF = "REAL FILE PICKERS SWITCHED OFF (download link and upload field walked instead)";
const noFilePicker = s => { s.pickersOff = PICKERS_OFF; return s.page.addInitScript(() => { delete window.showSaveFilePicker; }); };
journey("preview", "preview leftovers make", async s => {
  mkdirSync(leftovers, { recursive: true });
  await noFilePicker(s);
  await s.page.setViewportSize({ width: 2400, height: 1000 });
  await s.goto();
  await s.blank();
  const saved = () => s.page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible" }), made = [];
  const keep = async name => {
    await delay(3000);
    await saved();
    for (const format of ["JSON", "SVG"]) writeFileSync(join(leftovers, `${name}.${format.toLowerCase()}`), await s.download(format, `${name}.${format.toLowerCase()}`));
    await delay(3000);
    made.push({ name, layers: await shownLayers(s) });
  };
  const another = async () => {
    await openFileMenu(s);
    await s.page.getByRole("menuitem", { name: { en: /^New document$/, de: /^Neues Dokument$/ }[s.locale] }).first().click();
    await delay(8000);
    for (let attempt = 0; attempt < 3 && await s.page.locator("[data-semio-document-library]").count(); attempt++) {
      s.fact(`New document failed once: ${(await s.page.locator("[data-semio-document-library]").innerText()).match(/No new document[^\n]*|Kein neues[^\n]*/)?.[0] ?? "library stayed open"}`);
      await s.page.locator('[data-semio-document-library] [data-semio-action="create"]').click();
      await delay(8000);
    }
    await s.ready();
    await delay(3000);
  };
  await s.shape(a);
  await s.tool("shapeEllipse", "o");
  await s.drag(...b);
  await keep("plain");
  await another();
  const png = Buffer.from(await s.page.evaluate(() => { const c = document.createElement("canvas"); c.width = 8; c.height = 6; const g = c.getContext("2d"); g.fillStyle = "#e0401f"; g.fillRect(0, 0, 8, 6); return c.toDataURL("image/png").split(",")[1]; }), "base64");
  const form = await s.form("addLayer", "document");
  await form.arg("kind").click();
  await s.page.getByRole("option", { name: s.term("kind_image"), exact: true }).click();
  const [chooser] = await Promise.all([s.page.waitForEvent("filechooser"), form.execute.click()]);
  await chooser.setFiles({ name: "small.png", mimeType: "image/png", buffer: png });
  await s.expect("a picture layer", document => all(document).some(layer => layer.kind === "image"));
  await keep("picture");
  await another();
  await s.shape(a);
  await s.shape(b);
  await s.key(`${mod}+a`);
  await s.counts(2, 2);
  await s.key(`${mod}+g`);
  await s.expect("one group", document => all(document).some(layer => layer.kind === "group"));
  await s.tool("text", "t");
  await s.click([0.3, 0.75]);
  await s.typeText(fixture.typed);
  await s.page.keyboard.press("Escape");
  const gradient = await s.shape([[0.62, 0.55], [0.72, 0.7]]);
  await s.pick(gradient);
  await s.choose("fill.type", s.term("fill_linear"), "fill_type");
  await s.expect("a group, a text and a gradient", document => ["group", "text"].every(kind => all(document).some(layer => layer.kind === kind)) && byId(document, gradient).attributes.fill?.kind === "linearGradient");
  await keep("grouped");
  const rows = await openLibrary(s), count = await rows.count();
  assert(count >= made.length, `The library lists ${count} of ${made.length} drawings`);
  const kept = {};
  for (let index = 0; index < count; index++) {
    const listed = await openLibrary(s), row = listed.nth(index), id = await row.getAttribute("data-semio-document-id");
    await saveRow(s, row, `row-${index}.semio`);
    await row.locator('[data-semio-action="open"]').click();
    await delay(5000);
    await s.ready();
    kept[id] = await shownLayers(s);
  }
  await delay(5000);
  const store = await dumpStores(s.page);
  writeFileSync(storeFile, JSON.stringify({ origin: s.url.origin, made, kept, rows: count, store }));
  s.fact(`${count} drawings kept at ${s.url.origin}, store ${readFileSync(storeFile).length} bytes`);
}, { onDemand: true, bare: true, budget: 600000 });
journey("preview", "preview drawings open or are refused", async s => {
  const left = JSON.parse(source(storeFile));
  await noFilePicker(s);
  await s.page.setViewportSize({ width: 2400, height: 1000 });
  const blank = `${s.url.origin}/__plant`;
  await s.page.route(blank, route => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
  await s.page.goto(blank);
  await plantStores(s.page, left.store);
  await s.goto();
  const rows = await openLibrary(s), count = await rows.count(), outcomes = [];
  assert(count >= left.rows, `The library lists ${count} of ${left.rows} kept drawings`);
  const sentences = () => s.page.locator('[role="alert"],[role="status"]:not([data-semio-announcer])').allInnerTexts().then(list => list.map(text => text.replace(/\s+/g, " ").trim()).filter(text => text.length > 20 && /open|newer|version|read|refus|cannot|öffn|neuer|lesen|nicht/i.test(text)));
  for (let index = 0; index < count; index++) {
    const listed = await openLibrary(s);
    assert(await listed.count() >= count, "A drawing left the list");
    const id = await listed.nth(index).getAttribute("data-semio-document-id");
    await saveRow(s, listed.nth(index), `check-${index}.semio`);
    const before = new Set(await sentences());
    await listed.nth(index).locator('[data-semio-action="open"]').click();
    await delay(10000);
    const said = (await sentences()).filter(text => !before.has(text));
    await s.page.screenshot({ path: join(s.folder, `row-${index}.png`) });
    const layers = said.length ? undefined : await shownLayers(s);
    assert(said.length || layers === left.kept[id], `Row ${index} opened with ${layers} layers, was ${left.kept[id]}, and nothing was said`);
    outcomes.push(said.length ? `refused: "${said[0].slice(0, 120)}"` : `opened, ${layers} layers`);
  }
  const now = JSON.stringify(await dumpStores(s.page));
  for (const database of left.store) for (const store of database.stores) if (store.name === "checkpoints") for (const value of store.values) assert(now.includes(JSON.stringify(value.bytes ?? value)), `A stored ${store.name} record of ${database.name} was deleted or overwritten`);
  s.fact(outcomes.join("; "));
}, { bare: true, budget: 600000, unreachable: () => existsSync(storeFile) ? undefined : "no 🧫️preview-leftovers/store.json yet: run journey preview-leftovers-make against the preview build" });
//#endregion 🔖️Preview leftovers
//#endregion 🔖️Journeys

//#region 🔖️LaterVersion
/** ⏭️ Rows for controls that a served build of older sources does not have; each names the term its control needs. */
const laterRows = {
  layer_hidden: ["eye-button-hides-a-layer", "eye-button-hides-a-layer-from-the-keyboard", "drag-across-eye-buttons-hides-several-layers-in-one-step"],
  layer_locked: ["lock-button-locks-a-layer", "lock-button-locks-a-layer-from-the-keyboard", "drag-across-lock-buttons-locks-several-layers-in-one-step"],
  text_weight_bold: ["bold", "bold-and-italic-by-keyboard", "bold-without-a-bold-face"],
};
for (const [key, ids] of Object.entries(laterRows)) for (const id of ids) {
  const entry = journeys.find(one => one.id === id);
  assert(entry, `No journey ${id}`);
  entry.later = words !== repo && !new RegExp(`\\b${key}: native_en`).test(terminology);
}
//#endregion 🔖️LaterVersion

//#region 🔖️Table
const state = existsSync(stateFile) ? JSON.parse(source(stateFile)) : {};
const cell = text => String(text).replaceAll("|", "\\|").replaceAll("<", "&lt;").replace(/\s+/g, " ");
const merged = () => {
  const all = {};
  for (const name of readdirSync(out).filter(name => /^state(-.*)?\.json$/.test(name))) {
    let part;
    try { part = JSON.parse(source(join(out, name))); } catch { continue; }
    for (const [locale, results] of Object.entries(part)) for (const [id, result] of Object.entries(results)) if (!((all[locale] ??= {})[id]?.at > result.at)) all[locale][id] = result;
  }
  return all;
};
const observationFile = join(ticket, "🚶️walk-kit/observations.md");
const driverFault = /^(?!PLUGIN STOPPED).*(Target page, context or browser has been closed|locator\.screenshot: Timeout|page\.screenshot: Timeout|browser\.newContext)/;
/** Rows walked before the guard of 24 Dec whose canvas presses reach under the Command panel: a failure there proves nothing yet. */
const underPanel = /^(pen-path|drag-an?-|type-an-anchor|split-a|delete-a-node|straighten|open-a-contour|smooth-node|reverse-path|boolean-|flatten-boolean|align-|distribute-|bring-|send-|move-a-group|duplicate-by-alt|newcomer|snap-to-objects|guides-)/;
const writeTable = () => {
  mkdirSync(out, { recursive: true });
  const state = merged();
  const rows = journeys.map(entry => {
    const missing = entry.unreachable?.(), results = locales.map(locale => missing ? undefined : state[locale]?.[entry.id]);
    const status = result => entry.later ? "not in this version" : missing ? "not reachable" : !result ? "not run" : !result.passed && result.at < "2026-12-24T18" && underPanel.test(entry.id) ? "rerun: panel covered" : `${result.passed ? "pass" : driverFault.test(result.failure) ? "driver fault" : /^walk: covered by/.test(result.failure) ? "walk fault" : "FAIL"}${Object.entries(result.history).filter(([, ok]) => !ok).map(([name]) => `, ${name} FAIL`).join("")}`;
    const evidence = missing ? cell(missing) : results.map((result, i) => result && `${locales[i]}: ${cell(result.passed ? result.facts.join("; ") : `${result.failure} (last step: ${result.lastStep})`)}${result.consoleErrors.length ? `; console errors ${result.consoleErrors.length}` : ""}${result.failedRequests.length ? `; failed requests ${result.failedRequests.length}` : ""} [shot](${encodeURI(result.shot)}) [log](${encodeURI(result.log)})`).filter(Boolean).join("<br>");
    const time = results.map((result, i) => result?.ms !== undefined && `${locales[i]} ${result.ms} ms${result.samples > 1 ? ` (median of ${result.samples})` : ""}`).filter(Boolean).join("<br>");
    return `| ${entry.group}: ${entry.name} \`${entry.id}\` | ${status(results[0])} | ${status(results[1])} | ${evidence || "not run"} | ${time || (missing ? "–" : "not run")} |`;
  });
  const tally = locale => { const list = Object.entries(state[locale] ?? {}).filter(([id]) => journeys.some(j => j.id === id)).map(([, r]) => r); return `${locale}: ${list.filter(r => r.passed).length} pass, ${list.filter(r => !r.passed).length} fail, ${list.filter(r => Object.values(r.history).includes(false)).length} with a failed undo or redo`; };
  writeFileSync(table, [
    "# ✅️ Draw acceptance",
    "",
    "Generated by `🚶️walk-kit/acceptance.mjs`; do not edit. Run: `zsh 🚶️walk-kit/accept.sh <origin> [journey-id…]`. A pass is judged in the exported JSON document (view functions: by what the next drawn shape records, or by changed canvas pixels with an unchanged document). Every editing row also checks one undo and one redo against the document.",
    "",
    `${journeys.length} rows. ${tally("en")}. ${tally("de")}.`,
    "",
    "| function | EN | DE | evidence | time |",
    "|---|---|---|---|---|",
    ...rows,
    "",
    existsSync(observationFile) ? source(observationFile) : "",
  ].join("\n"));
};
//#endregion 🔖️Table

if (args.includes("--table")) { writeTable(); console.log(`${journeys.length} rows written to ${table}`); process.exit(0); }
assert(flag("--serve"), "--serve <origin> required (or --table)");
const url = new URL(flag("--serve"));
url.searchParams.set("plugin", "draw");
const wanted = args.includes("--basics") ? journeys.filter(entry => entry.group === "basics" && (flag("--basics") === "all" || entry.id.startsWith(`basics-${flag("--basics")}-`))).map(entry => entry.id) : args.includes("--journey") ? flag("--journey").split(",") : undefined;
const unknown = wanted?.filter(id => !journeys.some(entry => entry.id === id));
assert(!unknown?.length, `Unknown journeys: ${unknown}`);
const load = createRequire(join(browserTests, "🧭️journeys.mjs"));
const runtime = {
  commands: await import(pathToFileURL(join(browserTests, "🎛️commands.mjs")).href),
  oracle: await import(pathToFileURL(join(browserTests, "🔮️oracle.mjs")).href),
  canvas: load("@napi-rs/canvas"),
};
const launch = () => load("playwright").chromium.launch({ headless: true, ...(process.env.WALK_CHANNEL && { channel: process.env.WALK_CHANNEL }), args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
let browser = await launch(), relaunches = 0;
const parent = () => { try { return execSync(`ps -o pid=,lstart=,command= -p ${process.ppid}`).toString().trim().slice(0, 300); } catch { return "gone"; } };
const stop = signal => { console.log(`[accept] stopped by ${signal} at ${new Date().toISOString()}, age ${Math.round(process.uptime())} s, parent ${process.ppid}: ${parent()}`); process.exitCode = 1; void browser.close().catch(() => undefined).then(() => process.exit()); };
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
process.once("SIGHUP", stop);
let unbooted = 0;
try {
  for (const entry of journeys.filter(entry => (wanted ? wanted.includes(entry.id) : !entry.onDemand) && !entry.unreachable?.() && !entry.later)) {
    const queue = flag("--locale") ? [flag("--locale")] : [...locales];
    for (const locale of queue) {
      if (process.env.WALK_RESUME && state[locale]?.[entry.id]) continue;
      if (!browser.isConnected()) browser = await launch();
      const folder = join(out, locale, entry.id);
      let retry = false;
      mkdirSync(folder, { recursive: true });
      const s = await session(runtime, browser, url, locale, folder).catch(async () => { await delay(3000); browser = await launch(); return session(runtime, browser, url, locale, folder); }), result = { passed: false, at: new Date().toISOString() };
      s.runtime = runtime;
      let timer;
      try {
        await Promise.race([
          (async () => {
            await s.goto();
            unbooted = 0;
            if (!entry.bare) {
              await s.blank();
              await s.expect("an empty drawing", document => document.layers.length === 0);
              await s.panel("inspection");
              await s.panel("artifact");
            }
            await entry.run(s);
          })(),
          new Promise((_, reject) => { timer = setTimeout(() => reject(Error("Journey exceeded its time budget")), entry.budget ?? 240000); }),
        ]);
        result.passed = true;
      } catch (error) {
        result.failure = String(error.message ?? error).split("\n")[0].slice(0, 400);
        result.lastStep = s.last;
        const held = s.warnings.find(text => /command stalled|completion-unconfirmed/.test(text));
        if (held) result.failure = `${result.failure} [${held.slice(0, 200)}]`.slice(0, 600);
        const trap = s.consoleErrors.find(text => text.includes("plugin.actor-trapped"));
        if (trap) result.failure = `PLUGIN STOPPED (${trap.split("native-return-refused: ")[1]?.slice(0, 120) ?? "trap"}); ${s.facts.length ? `after "${s.facts.at(-1)}"; ` : ""}then: ${result.failure}`.slice(0, 400);
        if (!await s.canvas.isVisible().catch(() => false)) unbooted++;
      } finally {
        clearTimeout(timer);
        const shot = join(folder, "end.png"), log = join(folder, "log.json");
        await s.page.screenshot({ path: shot, timeout: 15000 }).catch(() => undefined);
        Object.assign(result, { pickers: s.pickersOff ?? "real", facts: s.facts, history: s.history, warnings: s.warnings.slice(-60), consoleErrors: s.consoleErrors, failedRequests: s.failedRequests, shot: relative(dirname(table), shot), log: relative(dirname(table), log), samples: s.times.length, ms: s.times.length ? median(s.times) : undefined });
        if (!browser.isConnected() && relaunches++ < 8) {
          console.log(`[accept] ${locale} ${entry.id} browser went away, walked again`);
          clearTimeout(timer);
          browser = await launch();
          retry = true;
        }
        writeFileSync(log, JSON.stringify(result, null, 2));
        (state[locale] ??= {})[entry.id] = result;
        writeFileSync(stateFile, JSON.stringify(state));
        writeTable();
        await s.context.close().catch(() => undefined);
        console.log(`[accept] ${locale} ${entry.id} ${result.passed ? "pass" : `FAIL ${result.failure}`} ${result.ms ?? "-"} ms, console ${result.consoleErrors.length}, requests ${result.failedRequests.length}${s.pickersOff ? `, ${s.pickersOff}` : ""}`);
        if (!result.passed) process.exitCode = 1;
      }
      if (retry) queue.push(locale);
      assert(unbooted < 2, "The editor did not come up twice in a row; stopping");
    }
  }
} finally {
  await browser.close().catch(() => undefined);
}
