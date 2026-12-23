/** 🧭️ Draws, edits, undoes and exports through the served Draw editor, one isolated page per user journey. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { setTimeout as delay } from "node:timers/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import { openCommandForm, openCommandRow } from "./🎛️commands.mjs";

const root = dirname(fileURLToPath(import.meta.url));
const read = name => JSON.parse(readFileSync(join(root, name), "utf8"));
const shared = read("🔣️.json"), fixture = read("🧭️journeys.json");
const args = process.argv.slice(2);
const flag = name => { const index = args.indexOf(name); assert(index >= 0 && args[index + 1] && !args[index + 1].startsWith("--"), `${name} required`); return args[index + 1]; };
const url = new URL(flag("--serve")), locale = flag("--locale"), output = resolve(flag("--output"));
const only = args.includes("--journey") ? flag("--journey") : undefined;
assert(fixture.locales.includes(locale), "Explicit supported locale required");
url.searchParams.set("plugin", "draw");
mkdirSync(output, { recursive: true });
const labels = fixture.labels[locale];
const mod = process.platform === "darwin" ? "Meta" : "Control";
const report = { url: url.href, locale, journeys: [] };
const save = () => writeFileSync(join(output, "journeys-report.json"), JSON.stringify(report, null, 2));

const open = async (browser, errors) => {
  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1000 }, acceptDownloads: true });
  const page = await context.newPage();
  await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
  page.on("pageerror", error => errors.push(String(error)));
  page.on("console", message => { if (message.type() === "error" || message.type() === "warning" && message.text().includes("refused: dispatch-failed")) errors.push(message.text()); });
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  assert.equal(await page.evaluate(() => document.documentElement.dataset.semioOsReady), shared.ready);
  const surface = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
  const canvas = surface.locator("canvas").first();
  await canvas.waitFor({ state: "visible", timeout: 30000 });
  await page.locator('[id="playground.navbar.fixture"]').first().click({ timeout: 60000 });
  await page.getByRole("option", { name: shared.blankExample.labels[locale], exact: true }).click({ timeout: 15000 });
  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
  const counts = async (layers, selected) => {
    if (!await status.isVisible()) await engagement.click({ timeout: 15000 });
    await page.waitForFunction(({ layers, selected }) => {
      const match = document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);
      return match && Number(match[1]) === layers && (selected === undefined || Number(match[2]) === selected);
    }, { layers, selected }, { timeout: 30000 });
  };
  const at = async ([x, y]) => { const box = await canvas.boundingBox(); assert(box, "Visible canvas required"); return [box.x + box.width * x, box.y + box.height * y]; };
  const click = async (point, options) => page.mouse.click(...await at(point), options);
  const drag = async (from, to, offset = [0, 0]) => {
    const start = await at(from), end = await at(to);
    await page.mouse.move(...start);
    await page.mouse.down();
    await page.mouse.move(end[0] + offset[0], end[1] + offset[1], { steps: 12 });
    await page.mouse.up();
  };
  const key = async value => { await surface.focus(); await page.keyboard.press(value); };
  const picture = async () => {
    await key(`${mod}+Shift+a`);
    await page.mouse.move(2, 2);
    let previous = await canvas.screenshot();
    for (let attempt = 0; attempt < 40; attempt++) {
      await delay(150);
      const next = await canvas.screenshot();
      if (next.equals(previous)) return next;
      previous = next;
    }
    throw Error("The canvas never settled");
  };
  const reversible = async (name, act) => {
    const before = await picture();
    await act();
    const after = await picture();
    assert(!after.equals(before), `${name}: nothing changed on the canvas`);
    await key(`${mod}+z`);
    assert((await picture()).equals(before), `${name}: one undo must restore the picture`);
    await key(`${mod}+Shift+z`);
    assert((await picture()).equals(after), `${name}: redo must restore the picture`);
  };
  const layersPanel = async () => {
    const panel = page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"]').first();
    if (!await panel.isVisible()) await page.locator('button[id="framework.panel.artifact"]').first().click({ timeout: 15000 });
    return panel.locator('[role="treeitem"][id^="panel:framework.panel.artifact/drawing-play-layers␟"]');
  };
  const inspector = async () => {
    const panel = page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.inspection"]').first();
    if (!await panel.isVisible()) await page.locator('button[id="framework.panel.inspection"]').first().click({ timeout: 15000 });
    return panel;
  };
  const recolour = async () => {
    const panel = await inspector();
    const field = panel.locator('[id="drawing-inspector.fillColor.input"]').first();
    await field.fill(fixture.colour);
    await field.blur();
  };
  const rectangle = async ([from, to], layers) => { await key("r"); await drag(from, to); await counts(layers, 1); };
  const exportPng = async name => {
    const form = await openCommandForm(page, shared.exportCommand);
    await form.arg("format").click({ timeout: 15000 });
    await page.getByRole("option", { name: labels.format, exact: true }).click({ timeout: 15000 });
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), form.execute.click({ timeout: 15000 })]);
    const path = join(output, name);
    await download.saveAs(path);
    assert.equal(await download.failure(), null);
    const image = await loadImage(readFileSync(path));
    const target = createCanvas(image.width, image.height).getContext("2d");
    target.drawImage(image, 0, 0);
    return target.getImageData(0, 0, image.width, image.height).data;
  };
  const saved = async () => {
    const form = await openCommandForm(page, shared.exportCommand);
    await form.arg("format").click({ timeout: 15000 });
    await page.getByRole("option", { name: labels.documentFormat, exact: true }).click({ timeout: 15000 });
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), form.execute.click({ timeout: 15000 })]);
    assert.equal(await download.failure(), null);
    return readFileSync(await download.path(), "utf8");
  };
  const changes = async (name, act) => {
    const document = await saved();
    await reversible(name, act);
    const edited = await saved();
    assert.notEqual(edited, document, `${name}: the saved document must change`);
    return edited;
  };
  const field = async (id, value) => {
    const input = (await inspector()).locator(`[id="drawing-inspector.${id}"]`).first();
    await input.fill(value);
    await input.blur();
  };
  const row = async id => (await inspector()).locator(`[id="drawing-inspector.${id}"]`).first().click({ timeout: 15000 });
  const centre = ([[x0, y0], [x1, y1]]) => [(x0 + x1) / 2, (y0 + y1) / 2];
  const selectAll = async () => key(`${mod}+a`);
  return { context, saved, changes, field, row, centre, selectAll, page, canvas, counts, at, click, drag, key, picture, reversible, layersPanel, inspector, recolour, rectangle, exportPng };
};

const journeys = {
  async rectangleRecolour(draw) {
    await draw.reversible("rectangle", () => draw.rectangle(fixture.shapes.first, 1));
    await (await draw.layersPanel()).first().click();
    await draw.reversible("recolour", async () => { await (await draw.layersPanel()).first().click(); await draw.recolour(); });
  },
  async penPath(draw) {
    const { anchors, pull, nodeDrag } = fixture.pen;
    await draw.reversible("pen", async () => {
      await draw.key("p");
      await draw.click(anchors[0]);
      await draw.drag(anchors[1], [anchors[1][0] + pull[0], anchors[1][1] + pull[1]]);
      await draw.click(anchors[2]);
      await draw.click(anchors[0]);
      await draw.counts(1);
    });
    await (await draw.layersPanel()).first().click();
    await draw.reversible("node", async () => {
      await (await draw.layersPanel()).first().click();
      await draw.key("n");
      await draw.drag(anchors[2], [anchors[2][0] + nodeDrag[0], anchors[2][1] + nodeDrag[1]]);
    });
  },
  async pencilStroke(draw) {
    const [first, ...rest] = fixture.pencil;
    await draw.reversible("pencil", async () => {
      await draw.key("b");
      await draw.page.mouse.move(...await draw.at(first));
      await draw.page.mouse.down();
      for (const point of rest) await draw.page.mouse.move(...await draw.at(point), { steps: 6 });
      await draw.page.mouse.up();
      await draw.counts(1);
    });
  },
  async snappingDrag(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await draw.rectangle(fixture.shapes.second, 2);
    const [[x0, y0], [x1, y1]] = fixture.shapes.second;
    const centre = [(x0 + x1) / 2, (y0 + y1) / 2], to = [centre[0], centre[1] + fixture.snap.exact];
    await draw.key("a");
    await draw.reversible("move", () => draw.drag(centre, to));
    const exact = await draw.picture();
    await draw.key(`${mod}+z`);
    await draw.key("a");
    await draw.drag(centre, to, [fixture.snap.nearPixels, 0]);
    assert((await draw.picture()).equals(exact), "A move released near an alignment must land on it");
  },
  async gradientHandles(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    const panel = await draw.inspector();
    await panel.locator('[id="drawing-inspector.fill.type"]').first().click();
    await draw.page.getByRole("option").nth(1).click();
    const [[x0, y0], [x1, y1]] = fixture.shapes.first;
    await (await draw.layersPanel()).first().click();
    await draw.reversible("gradient handle", async () => {
      await (await draw.layersPanel()).first().click();
      await draw.key("a");
      await draw.drag([x0, (y0 + y1) / 2], [x0, y0]);
    });
  },
  async contextMenus(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await draw.rectangle(fixture.shapes.second, 2);
    const rows = await draw.layersPanel();
    await rows.first().click();
    await rows.nth(1).click({ modifiers: [mod] });
    await draw.counts(2, 2);
    const [[x0, y0], [x1, y1]] = fixture.shapes.first;
    await draw.click([(x0 + x1) / 2, (y0 + y1) / 2], { button: "right" });
    await draw.page.getByRole("menuitem").first().waitFor();
    await draw.page.getByRole("menuitem", { name: new RegExp(labels.zoomFit) }).waitFor();
    await draw.counts(2, 2);
    await draw.page.keyboard.press("Escape");
    await (await draw.layersPanel()).first().click({ button: "right" });
    await draw.page.getByRole("menuitem").first().waitFor();
    await draw.page.keyboard.press("Escape");
  },
  async clipboard(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await (await draw.layersPanel()).first().click();
    await draw.key(`${mod}+c`);
    await draw.key(`${mod}+v`);
    await draw.counts(2, 1);
    await draw.key(`${mod}+z`);
    await draw.counts(1);
    await draw.key(`${mod}+Shift+z`);
    await draw.counts(2);
    await draw.key(`${mod}+z`);
    const before = await draw.picture();
    await draw.key(`${mod}+Shift+v`);
    await draw.counts(2, 1);
    assert((await draw.picture()).equals(before), "A copy pasted in place covers its source exactly");
    const [[x0, y0], [x1, y1]] = fixture.shapes.first;
    await draw.click([(x0 + x1) / 2, (y0 + y1) / 2], { button: "right" });
    await draw.page.getByRole("menuitem", { name: new RegExp(labels.pasteInPlace) }).click();
    await draw.counts(3, 1);
  },
  async zoomAndPan(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    const original = await draw.picture();
    await draw.page.mouse.move(...await draw.at([0.5, 0.5]));
    await draw.page.keyboard.down("Control");
    await draw.page.mouse.wheel(0, -240);
    await draw.page.keyboard.up("Control");
    const zoomed = await draw.picture();
    assert(!zoomed.equals(original), "Zoom changes the picture");
    await draw.page.mouse.move(...await draw.at([0.5, 0.5]));
    await draw.page.mouse.down({ button: "middle" });
    await draw.page.mouse.move(...await draw.at([0.6, 0.6]), { steps: 8 });
    await draw.page.mouse.up({ button: "middle" });
    assert(!(await draw.picture()).equals(zoomed), "Pan changes the picture");
    await draw.rectangle(fixture.shapes.second, 2);
    await draw.page.mouse.move(...await draw.at([0.5, 0.5]));
    await draw.page.keyboard.press("Shift+1");
    await draw.counts(2);
  },
  async importAndExport(draw) {
    const row = await openCommandRow(draw.page, { ...shared.exportCommand, command: "importDocument" });
    const [chooser] = await Promise.all([draw.page.waitForEvent("filechooser", { timeout: 30000 }), row.click()]);
    await chooser.setFiles({ name: "journey.svg", mimeType: "image/svg+xml", buffer: Buffer.from(fixture.svg) });
    await (await draw.layersPanel()).first().waitFor({ timeout: 60000 });
    const pixels = await draw.exportPng("journey.png");
    let painted = 0;
    for (let index = 0; index < pixels.length; index += 4) if (fixture.colourRgb.every((value, channel) => Math.abs(pixels[index + channel] - value) <= 8)) painted++;
    assert(painted > 100, `The exported PNG must paint the imported colour, counted ${painted}`);
  },
};

Object.assign(journeys, {
  async textInPlace(draw) {
    await draw.changes("text", async () => {
      await draw.key("t");
      await draw.click([0.4, 0.4]);
      await draw.page.keyboard.type(fixture.typed);
      await draw.page.keyboard.press("Escape");
      await draw.counts(1);
    });
    assert((await draw.saved()).includes(fixture.typed), "The typed text, umlauts included, is saved");
    await draw.key("a");
    await draw.page.mouse.dblclick(...await draw.at([0.41, 0.4]));
    await draw.page.keyboard.press(`${mod}+a`);
    await draw.page.keyboard.type("edited");
    await draw.page.keyboard.press("Escape");
    assert((await draw.saved()).includes("edited"), "A double click edits the text in place");
    await draw.counts(1);
  },
  async brushAndEraser(draw) {
    const [first, ...rest] = fixture.pencil;
    const stroke = async () => {
      await draw.page.mouse.move(...await draw.at(first));
      await draw.page.mouse.down();
      for (const point of rest) await draw.page.mouse.move(...await draw.at(point), { steps: 6 });
      await draw.page.mouse.up();
    };
    await draw.changes("brush", async () => { await draw.key("k"); await stroke(); await draw.counts(1); });
    await draw.changes("eraser", async () => { await draw.key("e"); await draw.drag([0.68, 0.55], [0.68, 0.85]); });
  },
  async effectsAndMask(draw) {
    await draw.rectangle(fixture.overlap[0], 1);
    await draw.rectangle(fixture.overlap[1], 2);
    await (await draw.layersPanel()).first().click();
    await draw.changes("blur", async () => { await (await draw.layersPanel()).first().click(); await draw.field("layerBlur.input", "8"); });
    await draw.selectAll();
    await draw.key(`${mod}+g`);
    await draw.counts(3);
    await draw.changes("mask", async () => {
      await (await draw.layersPanel()).first().click();
      await draw.row("maskMode.input");
      await draw.page.getByRole("option").nth(1).click();
    });
  },
  async pathPreview(draw) {
    await draw.rectangle(fixture.overlap[0], 1);
    await draw.rectangle(fixture.overlap[1], 2);
    await draw.selectAll();
    await draw.counts(2, 2);
    const document = await draw.saved(), before = await draw.canvas.screenshot();
    await draw.row("boolean.union");
    await delay(1000);
    assert(!(await draw.canvas.screenshot()).equals(before), "The union is previewed on the canvas");
    assert.equal(await draw.saved(), document, "A preview edits nothing");
    await draw.row("boolean.apply");
    await draw.counts(3);
    assert.notEqual(await draw.saved(), document);
  },
  async alignSelection(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await draw.rectangle(fixture.overlap[1], 2);
    await draw.changes("align", async () => {
      await draw.selectAll();
      await (await draw.inspector()).getByText(labels.alignLeft, { exact: true }).first().click();
    });
  },
  async styleTransfer(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await (await draw.layersPanel()).first().click();
    await draw.recolour();
    await draw.rectangle(fixture.shapes.second, 2);
    const source = draw.centre(fixture.shapes.first), target = draw.centre(fixture.shapes.second);
    const select = async point => { await draw.key("a"); await draw.click(point); await draw.counts(2, 1); };
    await draw.changes("paste style", async () => {
      await select(source);
      await draw.key(`${mod}+Alt+c`);
      await select(target);
      await draw.key(`${mod}+Alt+v`);
    });
    await draw.key(`${mod}+z`);
    await draw.changes("eyedropper", async () => {
      await select(target);
      await draw.key("i");
      await draw.click(source);
    });
  },
  async groupAndUngroup(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await draw.rectangle(fixture.shapes.second, 2);
    await draw.selectAll();
    await draw.key(`${mod}+g`);
    await draw.counts(3, 1);
    await (await draw.layersPanel()).first().click();
    await draw.changes("group move", async () => {
      await (await draw.layersPanel()).first().click();
      await draw.key("a");
      await draw.drag(draw.centre(fixture.shapes.first), [0.4, 0.7]);
    });
    await (await draw.layersPanel()).first().click();
    await draw.key(`${mod}+Shift+g`);
    await draw.counts(2);
  },
  async viewerRole(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    const document = await draw.saved();
    await draw.page.locator('[id="playground.navbar.roles.viewer"]').first().click({ timeout: 15000 });
    const viewing = await draw.canvas.screenshot();
    await draw.page.keyboard.press("r");
    await draw.drag(...fixture.shapes.second);
    await delay(1000);
    assert((await draw.canvas.screenshot()).equals(viewing), "A viewer cannot draw");
    await draw.page.locator('[id="playground.navbar.roles.editor"]').first().click({ timeout: 15000 });
    await draw.counts(1);
    assert.equal(await draw.saved(), document);
  },
  async keyboardDrawing(draw) {
    const press = async (...keys) => { for (const key of keys) await draw.key(key); };
    const crosshair = draw.page.locator("[data-canvas-keyboard-cursor]").first();
    await press("p", "ArrowRight");
    await crosshair.waitFor({ state: "attached", timeout: 15000 });
    await press("Enter", "Shift+ArrowRight", "Shift+ArrowRight", "Enter", "Shift+ArrowDown", "Shift+ArrowDown", "Enter", "Escape");
    await draw.counts(1);
    await press("b", "ArrowLeft", "Shift+ArrowLeft", "Enter", "Shift+ArrowDown", "Shift+ArrowRight", "Enter");
    await draw.counts(2);
    assert.equal(await crosshair.getAttribute("data-canvas-keyboard-cursor"), "up");
    await press("Escape");
    await crosshair.waitFor({ state: "detached", timeout: 15000 });
    await draw.counts(2);
  },
  async keyboardOnly(draw) {
    const surface = draw.page.locator("[data-drawing-surface]").first();
    const list = draw.page.getByRole("listbox", { name: labels.outline, exact: true }).first();
    const options = list.getByRole("option");
    await surface.focus();
    await draw.key("r");
    await draw.key("Enter");
    await draw.counts(1, 1);
    await draw.key("o");
    await draw.key("Enter");
    await draw.counts(2, 1);
    await draw.key("v");
    await list.focus();
    assert.equal(await options.count(), 2, "Every layer is an option");
    assert((await options.nth(0).textContent()).includes(labels.rectangle), "An unnamed layer is named by its kind");
    assert((await options.nth(1).textContent()).includes(labels.ellipse));
    assert((await list.boundingBox()).width > 8, "The focused outline is visible");
    await draw.page.keyboard.press("Home");
    await draw.page.keyboard.press(" ");
    await draw.counts(2, 2);
    assert.equal(await list.locator('[role="option"][aria-selected="true"]').count(), 2, "Space adds to the selection");
    await draw.page.keyboard.press("Shift+F10");
    await draw.page.getByRole("menu").first().waitFor({ timeout: 15000 });
    await draw.page.keyboard.press("Escape");
    await list.focus();
    await draw.page.keyboard.press("Escape");
    assert(await surface.evaluate(element => element === document.activeElement), "Escape returns to the canvas");
    await draw.key("Escape");
    await draw.counts(2);
    await draw.page.locator('[data-canvas-outline] [role="status"]').filter({ hasText: labels.nothingSelected }).waitFor({ state: "attached", timeout: 15000 });
    await draw.key(`${mod}+z`);
    await draw.page.locator("[data-semio-announcer]").filter({ hasText: labels.undo }).waitFor({ state: "attached", timeout: 15000 });
    await surface.focus();
    await draw.key("Tab");
    assert(!await surface.evaluate(element => element === document.activeElement), "Tab leaves a canvas without a selection");
  },
});

const activate = async (draw, tool) => {
  if (tool.key) return draw.key(tool.key);
  await draw.page.getByRole("button", { name: tool.name[locale], exact: true }).first().focus();
  await draw.page.keyboard.press("Enter");
};
const press = async (draw, keys) => { for (const key of keys) await draw.key(key); };
const twoShapes = async draw => {
  await press(draw, ["r", "Enter"]);
  await draw.counts(1);
  await press(draw, ["o", "Enter"]);
  await draw.counts(2);
};
const outline = draw => draw.page.locator("[data-canvas-outline] [role=\"listbox\"]").first();

Object.assign(journeys, Object.fromEntries(fixture.drawingTools.map(tool => [`keyboard_${tool.tool}`, async draw => {
  await activate(draw, tool);
  await press(draw, tool.keys);
  await draw.counts(1);
  await draw.key(`${mod}+z`);
  await draw.counts(0);
}])));

Object.assign(journeys, {
  async keyboard_text(draw) {
    await press(draw, ["t", "ArrowUp", "Enter"]);
    await draw.page.keyboard.type(fixture.typed);
    await draw.page.keyboard.press("Escape");
    await draw.counts(1);
    assert((await draw.saved()).includes(fixture.typed), "Typed text is saved");
  },
  async keyboard_selectMarquee(draw) {
    await twoShapes(draw);
    await press(draw, ["v", `${mod}+Shift+a`]);
    await outline(draw).focus();
    await draw.page.keyboard.press(" ");
    await draw.counts(2, 1);
  },
  async keyboard_selectLasso(draw) {
    await twoShapes(draw);
    await activate(draw, { name: fixture.toolNames.selectLasso });
    await press(draw, [`${mod}+a`]);
    await draw.counts(2, 2);
    await draw.changes("lasso nudge", async () => draw.key("Shift+ArrowRight"));
  },
  async keyboard_selectDirect(draw) {
    await twoShapes(draw);
    await draw.key("a");
    await draw.changes("direct nudge", async () => draw.key("Shift+ArrowRight"));
  },
  async keyboard_transformMove(draw) {
    await twoShapes(draw);
    await activate(draw, { name: fixture.toolNames.transformMove });
    await draw.changes("pan tool nudge", async () => draw.key("Shift+ArrowDown"));
  },
  async keyboard_editNodes(draw) {
    await press(draw, ["p", "ArrowUp", "Enter", "Shift+ArrowRight", "Shift+ArrowRight", "Enter", "Shift+ArrowDown", "Enter", "Escape", "Escape"]);
    await draw.counts(1);
    await draw.key("n");
    await outline(draw).focus();
    assert.equal(await outline(draw).getByRole("option").count(), 3, "The outline lists the anchor points");
    await draw.page.keyboard.press("Enter");
    await draw.changes("point nudge", async () => draw.key("Shift+ArrowRight"));
  },
  async keyboard_eraser(draw) {
    await press(draw, ["k", "ArrowLeft", "Shift+ArrowLeft", "Enter", "Shift+ArrowRight", "Shift+ArrowRight", "Enter", "Escape"]);
    await draw.counts(1);
    await draw.key("e");
    await draw.changes("erase", async () => press(draw, ["ArrowUp", "Shift+ArrowUp", "Enter", "Shift+ArrowDown", "Shift+ArrowDown", "Enter", "Escape"]));
  },
  async largeDrawing(draw) {
    const { columns, rows, cell } = fixture.large;
    const rects = Array.from({ length: columns * rows }, (_, index) => `<rect x="${(index % columns) * cell}" y="${Math.floor(index / columns) * cell}" width="${cell - 4}" height="${cell - 4}" fill="${fixture.colour}"/>`);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${columns * cell} ${rows * cell}">${rects.join("")}</svg>`;
    const command = await openCommandRow(draw.page, { ...shared.exportCommand, command: "importDocument" });
    const [chooser] = await Promise.all([draw.page.waitForEvent("filechooser", { timeout: 30000 }), command.click()]);
    const started = Date.now();
    await chooser.setFiles({ name: "large.svg", mimeType: "image/svg+xml", buffer: Buffer.from(svg) });
    await draw.page.waitForFunction(count => [...document.querySelectorAll("[data-canvas-outline] [role=\"option\"]")].some(option => Number(option.getAttribute("aria-setsize")) >= count), columns * rows, { timeout: 180000 });
    const measurements = { layers: columns * rows, importMs: Date.now() - started };
    const frames = async act => {
      await draw.page.evaluate(() => {
        window.__drawFrames = [];
        let last = performance.now();
        const tick = now => { window.__drawFrames.push(now - last); last = now; window.__drawFrame = requestAnimationFrame(tick); };
        window.__drawFrame = requestAnimationFrame(tick);
      });
      await act();
      return draw.page.evaluate(() => {
        cancelAnimationFrame(window.__drawFrame);
        const sorted = window.__drawFrames.slice(1).sort((left, right) => left - right);
        const quantile = share => Math.round(sorted[Math.floor((sorted.length - 1) * share)] ?? 0);
        return { frames: sorted.length, p50: quantile(0.5), p95: quantile(0.95), max: quantile(1) };
      });
    };
    await draw.page.mouse.move(...await draw.at([0.5, 0.5]));
    measurements.pan = await frames(async () => {
      await draw.page.mouse.down({ button: "middle" });
      await draw.page.mouse.move(...await draw.at([0.8, 0.7]), { steps: 60 });
      await draw.page.mouse.up({ button: "middle" });
    });
    measurements.zoom = await frames(async () => {
      await draw.page.keyboard.down("Control");
      for (let step = 0; step < 20; step++) await draw.page.mouse.wheel(0, step < 10 ? -60 : 60);
      await draw.page.keyboard.up("Control");
    });
    await draw.page.keyboard.press("Shift+1");
    await draw.key("v");
    await draw.picture();
    const before = await draw.picture();
    measurements.drag = await frames(async () => draw.drag([0.5, 0.5], [0.65, 0.65]));
    assert(!(await draw.picture()).equals(before), "The dragged layer moves");
    return measurements;
  },
});

const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const cancel = () => { process.exitCode = 1; void browser.close().catch(() => undefined); };
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  assert(!only || only in journeys, `Unknown journey ${only}`);
  for (const [name, journey] of Object.entries(journeys)) {
    if (only && name !== only) continue;
    const errors = [], row = { name, passed: false };
    report.journeys.push(row);
    let draw;
    try {
      draw = await open(browser, errors);
      row.measurements = await journey(draw);
      assert.equal(errors.length, 0, errors.join("\n"));
      row.passed = true;
    } catch (error) {
      row.failure = String(error);
      row.errors = errors;
      await draw?.page.screenshot({ path: join(output, `${name}.png`) }).catch(() => undefined);
      process.exitCode = 1;
    } finally {
      await draw?.context.close().catch(() => undefined);
      save();
      console.log(`[draw-journeys] ${name} ${row.passed ? "passed" : "FAILED"}`);
    }
  }
} finally {
  save();
  await browser.close().catch(() => undefined);
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
