/** 🧪️ Extended Layout acceptance journey against a served page: one JSON line `{step,status,detail,screenshot}` per step,
 * status `pass | fail | missing | blocked | unverified`; only `pass` everywhere exits 0.
 * Usage: bun acceptance.mjs <url>
 * Env: SEMIO_PROBE_BROWSERS, SEMIO_ACCEPT_STEPS=boot,latency, SEMIO_ACCEPT_PEER_URL (second participant), SEMIO_ACCEPT_OUT.
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { validateMedia } from "../../../../../../../🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/media.mjs";

const require = createRequire(import.meta.url);
const url = process.argv[2];
if (!url) { console.error("usage: bun acceptance.mjs <url>"); process.exit(2); }
const ticket = dirname(fileURLToPath(import.meta.url));
const out = process.env.SEMIO_ACCEPT_OUT ?? join(ticket, "🗑️generated", `acceptance-${new Date().toISOString().replace(/[:.]/g, "-")}`);
const wanted = process.env.SEMIO_ACCEPT_STEPS?.split(",");
mkdirSync(out, { recursive: true });

const ARTIFACT = "framework.panel.artifact", INSPECT = "framework.panel.inspection", CATALOGUE = "framework.panel.catalogue", COMMAND = "framework.category.command";
const KINDS = ["rect", "text", "card-image", "card-model", "card-text", "card-vector", "card-shape"];
const EXPORTS = { exportPng: "png", exportSvg: "svg", exportPdf: "pdf", exportStep: "step", exportIdml: "idml", exportDxf: "dxf", exportDwg: "dwg", exportPackage: "package" };

class Missing extends Error {}
class Blocked extends Error {}
class Unverified extends Error {}
const must = (condition, message) => { if (!condition) throw new Error(message); };
const have = (condition, message) => { if (!condition) throw new Missing(message); };

/** 🎨️ Counts canvas draws, records painted strings and, while armed, times every pointer move to the frame that shows its draw. */
function instrument() {
  const probe = (window.__accept = { texts: new Set(), draws: 0, armed: false, pending: null, samples: [], moves: 0 });
  const frame = window.requestAnimationFrame.bind(window);
  let inside = false;
  window.requestAnimationFrame = (callback) => frame((time) => { inside = true; try { callback(time); } finally { inside = false; } });
  const afterPaint = (done) => { const channel = new MessageChannel(); channel.port1.onmessage = done; channel.port2.postMessage(0); };
  const drew = () => {
    probe.draws++;
    const move = probe.pending;
    if (move === null || move.taken) return;
    move.taken = true;
    const record = () => afterPaint(() => probe.samples.push(performance.now() - move.at));
    if (inside) record(); else window.requestAnimationFrame(record);
  };
  const wrap = (type, name) => {
    const original = type?.prototype?.[name];
    if (original) type.prototype[name] = function (...args) { if (name === "fillText") probe.texts.add(String(args[0])); drew(); return original.apply(this, args); };
  };
  for (const name of ["fill", "stroke", "fillRect", "strokeRect", "drawImage", "fillText", "putImageData"]) wrap(window.CanvasRenderingContext2D, name);
  wrap(window.GPUQueue, "submit");
  for (const name of ["drawArrays", "drawElements"]) wrap(window.WebGL2RenderingContext, name);
  window.addEventListener("pointermove", () => { if (probe.armed) { probe.moves++; probe.pending = { at: performance.now(), taken: false }; } }, true);
}

let browser, page, errors = [];
const sleep = (ms) => page.waitForTimeout(ms);
const watch = (target, tag) => {
  target.on("console", (message) => { if (message.type() === "error") errors.push(`${tag}${message.text().slice(0, 600)}`); });
  target.on("pageerror", (error) => errors.push(`${tag}pageerror ${String(error).slice(0, 600)}`));
};
const open = async (address, locale, tag = "") => {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, acceptDownloads: true, locale });
  await context.addInitScript(instrument);
  const target = await context.newPage();
  watch(target, tag);
  await target.goto(address, { waitUntil: "domcontentloaded" });
  await target.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, null, { timeout: 180000 });
  const fault = await target.evaluate(() => document.documentElement.dataset.semioOsError ?? null);
  must(!fault, `data-semio-os-error=${fault}`);
  await target.waitForTimeout(2000);
  return target;
};

const settle = () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
const until = async (read, accept, seconds = 10) => {
  let value;
  for (let i = 0; i <= seconds * 5; i++) { value = await read(); if (accept(value)) return value; await sleep(200); }
  return value;
};
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

const panel = async (id, on) => {
  const tab = page.locator(`[data-tab-id="${id}"]:visible`).first();
  have(await tab.count(), `panel tab ${id}`);
  for (let attempt = 0; attempt < 4 && ((await tab.getAttribute("aria-pressed")) === "true") !== on; attempt++) { await tab.click({ force: true }); await sleep(600); }
};
const surface = () => page.locator('[data-surface-id*="blueprint"]').first();
const box = async () => { const found = await surface().boundingBox(); have(found, "blueprint surface"); return found; };
const shot = async (target = page) => createHash("sha256").update(await target.locator('[data-surface-id*="blueprint"]').first().screenshot()).digest("hex").slice(0, 16);
const blur = () => page.evaluate(() => { if (document.activeElement !== document.body) document.activeElement?.blur?.(); });
const press = async (chord) => { await blur(); await page.keyboard.press(chord); await sleep(900); };
const undo = () => press("Control+z");
const redo = () => press("Control+Shift+z");

const outline = () => page.evaluate(() => {
  const rows = [...document.querySelectorAll('[data-surface-id*="blueprint"] [data-canvas-outline] [role="option"]')];
  return { total: Number(rows[0]?.getAttribute("aria-setsize") ?? 0), selected: rows.filter((row) => row.getAttribute("aria-selected") === "true").length, labels: rows.map((row) => row.textContent) };
});
const rows = async () => {
  await panel(ARTIFACT, true);
  return page.evaluate(() => [...document.querySelectorAll('[role="treeitem"]')].map((element) => ({ id: element.id.replace(/^panel:[^/]+\//, ""), selected: element.getAttribute("aria-selected") === "true" })));
};
const frames = async () => (await rows()).filter((row) => /^frame-/.test(row.id) && !/inherited/.test(row.id)).map((row) => row.id);
const pages = async () => (await rows()).filter((row) => row.id.startsWith("layout-document.page.")).map((row) => row.id.slice("layout-document.page.".length));
const selected = async () => (await rows()).filter((row) => row.selected && /^frame-/.test(row.id)).map((row) => row.id);
const pick = async (id) => {
  await panel(ARTIFACT, true);
  const row = page.locator(`[role="treeitem"][id$="${id}"]`).first();
  have(await row.count(), `tree row ${id}`);
  await row.click({ force: true });
  await sleep(600);
};

const field = (key) => page.locator(`[id="layout-play-inspector.patchFrame.${key}.input"], [id$="/layout-play-inspector.patchFrame.${key}.input"]`).first();
const value = async (key) => { await panel(INSPECT, true); have(await field(key).count(), `inspector field ${key}`); return field(key).inputValue(); };
const geometry = async (id) => {
  await pick(id);
  const result = {};
  for (const key of ["x", "y", "width", "height", "rotation"]) result[key] = Number(await value(key));
  return result;
};
const setField = async (key, next) => { await panel(INSPECT, true); have(await field(key).count(), `inspector field ${key}`); await field(key).fill(String(next)); await field(key).press("Enter"); await sleep(900); };

/** 🧭️ Page units to screen pixels, measured from the gumball body box of one unrotated frame against its inspector numbers. */
const calibrate = async () => {
  await press("Shift+1");
  const id = (await frames())[0];
  have(id, "a frame to calibrate on");
  const at = await geometry(id);
  if (at.rotation !== 0) await setField("rotation", 0);
  await press("t");
  const body = surface().locator("svg rect.cursor-move").first();
  if (!(await body.waitFor({ timeout: 8000 }).then(() => true, () => false))) throw new Blocked("no gumball body box: page to screen mapping unknown");
  const screen = await body.boundingBox();
  await press("v");
  const zoom = screen.width / at.width;
  return { zoom, at: (x, y) => ({ x: screen.x + (x - at.x) * zoom, y: screen.y + (y - at.y) * zoom }) };
};

/** 🎞️ One held drag through `points`; every step must change the canvas before the next move. */
const gesture = async (points) => {
  await page.mouse.move(points[0].x, points[0].y);
  await page.mouse.down();
  let previous = await shot(), shown = 0;
  for (const point of points.slice(1)) {
    await page.mouse.move(point.x, point.y);
    await settle();
    const next = await until(() => shot(), (hash) => hash !== previous, 2);
    if (next !== previous) shown++;
    previous = next;
  }
  await page.mouse.up();
  await sleep(1200);
  return `${shown}/${points.length - 1}`;
};
const line = (from, to, count = 5) => Array.from({ length: count + 1 }, (_, i) => ({ x: from.x + ((to.x - from.x) * i) / count, y: from.y + ((to.y - from.y) * i) / count }));
const complete = (ratio) => { const [shown, total] = ratio.split("/"); return shown === total; };

/** ⏪️ `act` must change what `read` answers; undo restores it and redo repeats it. */
const reversible = async (label, read, act) => {
  const before = await read();
  await act();
  const after = await until(read, (next) => !same(next, before), 8);
  must(!same(after, before), `${label}: no change (${JSON.stringify(before).slice(0, 120)})`);
  await undo();
  const undone = await until(read, (next) => same(next, before), 8);
  must(same(undone, before), `${label}: undo gave ${JSON.stringify(undone).slice(0, 120)}`);
  await redo();
  const redone = await until(read, (next) => same(next, after), 8);
  must(same(redone, after), `${label}: redo gave ${JSON.stringify(redone).slice(0, 120)}`);
  return after;
};

/** 🎮️ Runs one palette command from whichever command category holds it. */
const command = async (id, args = {}) => {
  await panel(ARTIFACT, false).catch(() => {});
  await panel(COMMAND, true);
  const row = page.locator(`[role="treeitem"][id^="command.app."][id$=".${id}"]`).first();
  for (const tab of await page.locator('[data-tab-id^="command.category."]').all()) {
    if (await row.count()) break;
    await tab.click({ force: true }).catch(() => {});
    await sleep(500);
  }
  have(await row.count(), `command ${id}`);
  const execute = page.locator(`[id^="command-app."][id$=".${id}-execute"]`).first();
  if (!(await execute.count())) { await row.click({ force: true }); await sleep(700); }
  if (await execute.count()) {
    for (const [key, text] of Object.entries(args)) {
      const control = page.locator(`[role="combobox"][id$="${key}.input"], [role="combobox"][id="${key}"], input[id$="${key}.input"], input[id="${key}"]`).first();
      have(await control.count(), `argument ${key} of ${id}`);
      if ((await control.getAttribute("role")) === "combobox") {
        await control.click({ force: true });
        await page.getByRole("option", { name: text, exact: true }).click();
      } else await control.fill(String(text));
    }
    await execute.click({ force: true });
  }
  await sleep(900);
  const confirm = page.locator('[role="alertdialog"] button, [role="dialog"] button').filter({ hasText: /confirm|ok|yes|export|execute|delete|bestätigen|ja|löschen|exportieren/i }).first();
  if (await confirm.count()) await confirm.click();
  await panel(COMMAND, false);
};

const catalogueDrag = async (kind, to) => {
  await panel(CATALOGUE, true);
  const row = page.locator(`[role="treeitem"][id$="layout-catalogue.${kind}"]`).first();
  have(await row.count(), `catalogue row ${kind}`);
  await row.scrollIntoViewIfNeeded();
  const from = await row.boundingBox();
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(to.x - 20, to.y - 20, { steps: 8 });
  await page.mouse.move(to.x, to.y, { steps: 4 });
  await page.mouse.up();
  await sleep(1500);
};
const added = async (before) => { const after = await until(frames, (ids) => ids.length > before.length); return after.filter((id) => !before.includes(id)); };
const drop = async (name, type, bytes, to) => {
  const data = await page.evaluateHandle(({ name, type, base64 }) => {
    const transfer = new DataTransfer();
    transfer.items.add(new File([Uint8Array.from(atob(base64), (c) => c.charCodeAt(0))], name, { type }));
    return transfer;
  }, { name, type, base64: Buffer.from(bytes).toString("base64") });
  for (const event of ["dragenter", "dragover", "drop"]) await surface().dispatchEvent(event, { dataTransfer: data, clientX: to.x, clientY: to.y });
  await sleep(2500);
};
const download = async (id) => {
  const pending = page.waitForEvent("download", { timeout: 90000 }).catch(() => null);
  await command(id);
  const file = await pending;
  must(file, `${id}: no download within 90s`);
  const path = join(out, `${id}-${file.suggestedFilename()}`);
  await file.saveAs(path);
  return path;
};
const exported = new Map();
const oracle = (kind, path) => JSON.parse(execFileSync("python3", ["-I", join(ticket, "acceptance-oracle.py"), kind, path]).toString());
const percentile = (sorted, share) => sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * share) - 1)];

let mapping = null;
const map = async () => (mapping ??= await calibrate());
/** 🆕️ A fresh rectangle at a known place, selected, for steps that need their own subject. */
const subject = async (x, y) => {
  const before = await frames();
  await command("addFrame", { kind: "Rectangle", x, y });
  const [id] = await added(before);
  have(id, "addFrame made no frame");
  await pick(id);
  return id;
};

const steps = {
  async boot() {
    const hosts = await page.evaluate(() => [...document.querySelectorAll("[data-surface-id]")].map((element) => element.dataset.surfaceId));
    must(hosts.some((id) => /blueprint/i.test(id)) && hosts.some((id) => /preview/i.test(id)), `surfaces ${hosts}`);
    return `surfaces ${hosts.join(", ")}`;
  },
  ...Object.fromEntries(KINDS.map((kind, index) => [`place-${kind}`, async () => {
    const at = (await map()).at(60 + (index % 3) * 110, 60 + Math.floor(index / 3) * 120);
    let id;
    await reversible(`place ${kind}`, frames, async () => { const before = await frames(); await catalogueDrag(kind, at); [id] = await added(before); });
    const { zoom } = await map();
    const moved = await reversible("drag", () => geometry(id), async () => {
      const g = await geometry(id), from = (await map()).at(g.x + g.width / 2, g.y + g.height / 2);
      const seen = await gesture(line(from, { x: from.x + 40 * zoom, y: from.y + 30 * zoom }));
      must(complete(seen), `drag preview visible in ${seen} frames`);
    });
    await reversible("resize", () => geometry(id), async () => {
      const from = (await map()).at(moved.x + moved.width, moved.y + moved.height);
      const seen = await gesture(line(from, { x: from.x + 30 * zoom, y: from.y + 20 * zoom }));
      must(complete(seen), `resize preview visible in ${seen} frames`);
    });
    await reversible("rotate", () => geometry(id), async () => {
      await pick(id);
      await press("t");
      const ring = surface().locator("svg circle.cursor-grab").first();
      have(await ring.count(), "gumball rotate ring");
      const r = await ring.boundingBox(), c = { x: r.x + r.width / 2, y: r.y + r.height / 2 }, radius = r.width / 2;
      const seen = await gesture(Array.from({ length: 6 }, (_, i) => ({ x: c.x + radius * Math.cos(i * 0.15), y: c.y + radius * Math.sin(i * 0.15) })));
      await press("v");
      must(complete(seen), `rotate preview visible in ${seen} frames`);
    });
    return `${id}: placed, dragged, resized, rotated; preview in every frame; undo and redo of each`;
  }])),
  async "drop-files"() {
    const png = await require("sharp")({ create: { width: 64, height: 48, channels: 3, background: "#c81e3c" } }).png().toBuffer();
    const files = [
      ["a.png", "image/png", png, "fit"],
      ["a.obj", "model/obj", "v 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n", "projection"],
      ["a.svg", "image/svg+xml", '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="4" fill="#1e90ff"/></svg>', "recolor"],
    ];
    for (const [index, [name, type, bytes, marker]] of files.entries()) {
      const to = (await map()).at(100 + index * 90, 380);
      await reversible(`drop ${name}`, frames, async () => {
        const before = await frames();
        await drop(name, type, bytes, to);
        const [id] = await added(before);
        must(id, `drop ${name}: no frame`);
        await pick(id);
        await value(`card.${marker}`);
      });
    }
    return "png, obj and svg became image, model and vector cards";
  },
  async "scrub-fields"() {
    const before = await frames();
    await catalogueDrag("card-shape", (await map()).at(200, 200));
    const [id] = await added(before);
    have(id, "shape card");
    for (const key of ["card.corners", "card.radius", "card.strokeWidth", "card.fill.alpha"]) {
      await pick(id);
      await reversible(key, async () => { await pick(id); return value(key); }, async () => {
        const picture = await shot();
        await field(key).focus();
        const arrow = key.endsWith("alpha") ? "ArrowDown" : "ArrowUp";
        for (let i = 0; i < 4; i++) await page.keyboard.press(arrow);
        const live = await until(() => shot(), (hash) => hash !== picture, 3);
        await page.keyboard.press("Enter");
        await sleep(900);
        must(live !== picture, `${key}: no preview before release`);
      });
    }
    await reversible("card.fill", async () => { await pick(id); return value("card.fill"); }, () => setField("card.fill", "#00ff88"));
    return "four numbers and one colour: preview before release, one undo step each";
  },
  async marquee() {
    const m = await map();
    await press("Escape");
    const seen = await gesture(line(m.at(-15, -15), m.at(380, 500)));
    const chosen = await selected();
    must(chosen.length >= 2, `marquee selected ${chosen.length}`);
    must(complete(seen), `marquee visible in ${seen} frames`);
    return `${chosen.length} frames selected`;
  },
  async "snapping-guides-rulers"() {
    const m = await map();
    const toggle = async (name) => { const button = page.locator(`[id$="layout-window-option-${name}"]`).first(); have(await button.count(), `window option ${name}`); await button.click(); await sleep(900); };
    const picture = await shot();
    await toggle("rulers");
    must((await shot()) !== picture, "rulers toggle changed nothing");
    await toggle("rulers");
    const a = await subject(101, 420), b = await subject(200, 480);
    const near = async () => {
      await pick(b);
      const g = await geometry(b), from = m.at(g.x + g.width / 2, g.y + g.height / 2);
      await gesture(line(from, { x: from.x + (101 - g.x) * m.zoom + 3, y: from.y }));
      return (await geometry(b)).x;
    };
    const snapped = await near();
    must(Math.abs(snapped - 101) < 0.01, `snapping: edge at ${snapped}, wanted 101 (frame ${a})`);
    await toggle("snapping");
    await setField("x", 200);
    const free = await near();
    await toggle("snapping");
    must(Math.abs(free - 101) > 0.5, `snapping off still landed on ${free}`);
    const s = await box(), target = m.at(313, 200);
    const unguided = await shot();
    await gesture(line({ x: s.x + 8, y: target.y }, target));
    must((await shot()) !== unguided, "no guide pulled from the left ruler");
    const g = await geometry(b), from = m.at(g.x + g.width / 2, g.y + g.height / 2);
    await gesture(line(from, { x: from.x + (313 - g.x) * m.zoom + 3, y: from.y }));
    const onGuide = (await geometry(b)).x;
    must(Math.abs(onGuide - 313) < 0.01, `guide: edge at ${onGuide}, wanted 313`);
    return "rulers toggle, snap to edge, snap off, guide from ruler";
  },
  async "nudge-duplicate"() {
    const id = await subject(60, 60);
    const x = async () => (await geometry(id)).x;
    await reversible("nudge", x, async () => { await pick(id); await press("ArrowRight"); });
    await reversible("large nudge", x, async () => { await pick(id); await press("Shift+ArrowRight"); });
    await pick(id);
    await reversible("duplicate", async () => (await outline()).total, () => press("Control+d"));
    return "arrow, shift+arrow, mod+d";
  },
  async "align-distribute"() {
    const ids = [await subject(30, 40), await subject(90, 140), await subject(250, 250)];
    const all = async () => { const result = []; for (const id of ids) { const g = await geometry(id); result.push([g.x, g.y]); } return result; };
    const choose = async () => { await press("Escape"); await panel(ARTIFACT, true); for (const [i, id] of ids.entries()) await page.locator(`[role="treeitem"][id$="${id}"]`).first().click({ modifiers: i ? ["Control"] : [] }); };
    await reversible("align left", all, async () => { await choose(); await command("alignSelection", { edge: "Align Left" }); });
    await reversible("distribute", all, async () => { await choose(); await command("distributeSelection", { axis: "Distribute Vertically" }); });
    return "align left, distribute vertically";
  },
  async "z-order"() {
    const first = await subject(40, 300);
    await subject(50, 310);
    for (const [name, chord] of [["front", "Control+Shift+]"], ["back", "Control+Shift+["], ["forward", "Control+]"], ["backward", "Control+["]]) {
      const picture = await shot();
      await pick(first);
      await press(chord);
      await press("Escape");
      must((await shot()) !== picture || name !== "front", `${name}: canvas unchanged`);
      if (name === "front") { await undo(); const back = await shot(); await redo(); must(back === picture && (await shot()) !== picture, "front: undo or redo did not restore the picture"); }
    }
    return "four chords; front checked with pixels, undo and redo";
  },
  async lock() {
    const id = await subject(150, 300);
    await reversible("lock", async () => { await pick(id); return value("locked"); }, async () => { await pick(id); await command("flagSelection", { flag: "Lock" }); });
    const before = await geometry(id);
    await press("ArrowRight");
    must(same(await geometry(id), before), "a locked frame moved");
    return "lock holds against nudge; undo, redo";
  },
  async groups() {
    const a = await subject(20, 20), b = await subject(80, 20);
    await page.locator(`[role="treeitem"][id$="${a}"]`).first().click();
    await page.locator(`[role="treeitem"][id$="${b}"]`).first().click({ modifiers: ["Control"] });
    await reversible("group", async () => (await rows()).map((row) => row.id), () => command("groupSelection"));
    return "grouped";
  },
  async pages() {
    await reversible("add page", pages, () => command("addPage"));
    for (const operation of ["Duplicate Page", "Move Page Up", "Delete Page"]) await reversible(operation, pages, () => command("arrangePage", { operation }));
    await panel(ARTIFACT, true);
    await page.locator('[role="treeitem"][id$="layout-document.page.page-1"]').first().click({ force: true });
    mapping = null;
    return "add, duplicate, reorder, delete; undo and redo of each";
  },
  async "canvas-text"() {
    const before = await frames();
    const at = (await map()).at(250, 60);
    await catalogueDrag("text", at);
    have((await added(before)).length, "text frame");
    const g = await geometry((await frames()).at(-1)), centre = (await map()).at(g.x + g.width / 2, g.y + g.height / 2);
    const editor = surface().locator("textarea[data-canvas-text-overlay], textarea[data-text-edit]").first();
    const enter = async () => { await page.mouse.dblclick(centre.x, centre.y); have(await editor.waitFor({ state: "attached", timeout: 8000 }).then(() => true, () => false), "no text field opens on double click"); };
    const read = async () => { await enter(); const text = await editor.inputValue(); await page.keyboard.press("Escape"); await sleep(600); return text; };
    await reversible("typing", read, async () => { await enter(); await page.keyboard.type("Grüezi 42"); await sleep(1500); await page.keyboard.press("Escape"); });
    must((await read()).includes("Grüezi 42"), "typed text is not in the frame");
    return "typed on the canvas, one undo step";
  },
  async "keyboard-selection"() {
    await press("Escape");
    await blur();
    const list = '[data-surface-id*="blueprint"] [data-canvas-outline] [role="listbox"]';
    have(await page.locator(list).count(), "canvas outline listbox");
    let tabs = 0;
    while (tabs < 300 && !(await page.evaluate((selector) => document.activeElement?.matches(selector), list))) { await page.keyboard.press("Tab"); tabs++; }
    must(tabs < 300, "outline not reachable with Tab");
    await page.keyboard.press("Home");
    await page.keyboard.press("Space");
    const one = await until(outline, (o) => o.selected === 1);
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Space");
    const two = await until(outline, (o) => o.selected === 2);
    must(one.selected === 1 && two.selected === 2, `selected ${one.selected} then ${two.selected}`);
    await page.keyboard.press("Escape");
    return `${tabs} tabs to the outline; Space selected one, then two`;
  },
  async "two-participants"() {
    const mine = page, peer = await open(process.env.SEMIO_ACCEPT_PEER_URL ?? url, "en-US", "peer:");
    try {
      const marks = () => peer.locator("[data-peer-actor]").count();
      const at = await box();
      await mine.mouse.move(at.x + at.width / 2, at.y + at.height / 2, { steps: 5 });
      have(await until(marks, (count) => count > 0, 15), "the second context shows no peer at all (shared document and presence needed)");
      await press("Escape");
      const idle = await shot(peer);
      const id = (await frames())[0];
      await pick(id);
      must((await until(() => shot(peer), (hash) => hash !== idle, 10)) !== idle, "peer does not show the selection");
      const g = await geometry(id), m = await map(), from = m.at(g.x + g.width / 2, g.y + g.height / 2);
      await mine.mouse.move(from.x, from.y);
      await mine.mouse.down();
      let previous = await shot(peer), seen = 0;
      for (let i = 1; i <= 4; i++) {
        await mine.mouse.move(from.x + i * 15, from.y + i * 10);
        const next = await until(() => shot(peer), (hash) => hash !== previous, 4);
        if (next !== previous) seen++;
        previous = next;
      }
      await mine.mouse.up();
      must(seen === 4, `peer saw the running drag in ${seen}/4 moves`);
      const viewport = () => peer.locator("[data-peer-viewport], [data-peer-cursor]").evaluateAll((list) => list.map((e) => e.getAttribute("style")).join());
      const onFirst = await viewport();
      const before = await pages();
      await command("addPage");
      const [next] = (await pages()).filter((page_) => !before.includes(page_));
      await panel(ARTIFACT, true);
      await mine.locator(`[role="treeitem"][id$="layout-document.page.${next}"]`).first().click({ force: true });
      must((await until(viewport, (marks_) => marks_ !== onFirst, 10)) !== onFirst, "peer does not notice the other active page");
      await mine.locator('[role="treeitem"][id$="layout-document.page.page-1"]').first().click({ force: true });
      return "peer shows selection, running drag and active page change";
    } finally { await peer.context().close(); }
  },
  async reload() {
    const read = async () => ({ frames: await frames(), pages: await pages(), first: await geometry((await frames())[0]) });
    const before = await read();
    await sleep(4000);
    await page.reload({ waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady, null, { timeout: 180000 });
    const after = await until(read, (next) => same(next, before), 30);
    must(same(after, before), `before ${JSON.stringify(before)} after ${JSON.stringify(after)}`);
    mapping = null;
    return `${before.frames.length} frames and ${before.pages.length} pages kept`;
  },
  ...Object.fromEntries(Object.entries(EXPORTS).map(([id, kind]) => [`export-${kind}`, async () => {
    const path = await download(id);
    exported.set(kind, path);
    if (["png", "svg", "pdf"].includes(kind)) {
      const result = await validateMedia(kind, readFileSync(path), kind === "pdf" ? (await pages()).length : undefined, { text: "" });
      return `${result.bytes} bytes read by ${{ png: "sharp", svg: "jsdom and sharp", pdf: "pdf.js" }[kind]}`;
    }
    const { verdict, detail } = oracle(kind, path);
    if (verdict === "unverified") throw new Unverified(detail);
    must(verdict === "pass", detail);
    return detail;
  }])),
  async "export-warning"() {
    if ((await pages()).length < 2) await command("addPage");
    const texts = () => page.evaluate(() => [...window.__accept.texts, ...[...document.querySelectorAll('[role="alert"],[role="status"]')].map((e) => e.textContent)].filter(Boolean));
    await press("Shift+1");
    const before = new Set(await texts()), picture = await shot();
    await download("exportPng");
    const fresh = await until(async () => (await texts()).filter((text) => !before.has(text)), (list) => list.some((text) => /page|seite/i.test(text)), 10);
    must(fresh.some((text) => /page|seite/i.test(text)), `no warning about the omitted pages; new text: ${JSON.stringify(fresh).slice(0, 200)}`);
    must((await shot()) !== picture, "warning is not visible on the Blueprint");
    return fresh.filter((text) => /page|seite/i.test(text)).join(" | ").slice(0, 200);
  },
  ...Object.fromEntries(["png", "svg", "pdf", "step", "idml", "dxf", "dwg"].map((kind) => [`import-${kind}`, async () => {
    const path = exported.get(kind);
    if (!path) throw new Blocked(`no ${kind} export to import`);
    const type = { png: "image/png", svg: "image/svg+xml", pdf: "application/pdf", step: "model/step", idml: "application/vnd.adobe.indesign-idml-package", dxf: "image/vnd.dxf", dwg: "image/vnd.dwg" }[kind];
    const state = async () => ({ total: (await outline()).total, pages: (await pages()).length });
    const to = (await map()).at(200, 250);
    await reversible(`import ${kind}`, state, () => drop(`back.${kind === "step" ? "stp" : kind}`, type, readFileSync(path), to));
    return "the dropped file changed the document; undo and redo";
  }])),
  ...Object.fromEntries([["en", "en-US", ["Rectangle", "Text Frame", "Add Frame"], /Rechteck|Textrahmen/], ["de", "de-DE", ["Rechteck", "Textrahmen", "Rahmen hinzufügen"], /\bRectangle\b|Text Frame|Add Frame/]].map(([language, locale, expected, foreign]) => [`language-${language}`, async () => {
    const mine = page;
    page = await open(url, locale, `${language}:`);
    try {
      must((await page.evaluate(() => document.documentElement.lang)).startsWith(language), "html lang");
      await panel(CATALOGUE, true);
      let text = await page.locator("body").innerText();
      await panel(CATALOGUE, false);
      await panel(COMMAND, true);
      for (const tab of await page.locator('[data-tab-id^="command.category."]').all()) { await tab.click({ force: true }); await sleep(400); text += await page.locator("body").innerText(); }
      const absent = expected.filter((word) => !text.includes(word));
      must(!absent.length, `not shown: ${absent}`);
      must(!foreign.test(text), `other language shown: ${text.match(foreign)?.[0]}`);
      return `catalogue and commands in ${language}`;
    } finally { await page.context().close(); page = mine; }
  }])),
  async latency() {
    await command("addPage");
    await panel(ARTIFACT, true);
    await page.locator('[role="treeitem"][id*="layout-document.page."]').last().click({ force: true });
    await subject(10, 10);
    mapping = null;
    for (let round = 0; round < 10 && (await outline()).total < 200; round++) { await press("Control+a"); await press("Control+d"); }
    const total = (await outline()).total;
    must(total >= 200, `only ${total} frames on the page`);
    await press("Escape");
    const top = await geometry((await frames()).at(-1));
    const from = (await map()).at(top.x + top.width / 2, top.y + top.height / 2);
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.evaluate(() => { Object.assign(window.__accept, { armed: true, samples: [], moves: 0, pending: null }); });
    for (let i = 1; i <= 100; i++) { await page.mouse.move(from.x + i, from.y + (i % 20)); await sleep(50); }
    await sleep(1000);
    const { samples, moves } = await page.evaluate(() => { window.__accept.armed = false; return { samples: window.__accept.samples, moves: window.__accept.moves }; });
    await page.mouse.up();
    must(samples.length >= moves * 0.9, `only ${samples.length} of ${moves} moves reached the canvas`);
    const sorted = [...samples].sort((a, b) => a - b);
    return `${total} frames, ${sorted.length}/${moves} moves painted: median ${percentile(sorted, 0.5).toFixed(1)} ms, p95 ${percentile(sorted, 0.95).toFixed(1)} ms`;
  },
};

process.env.PLAYWRIGHT_BROWSERS_PATH = process.env.SEMIO_PROBE_BROWSERS ?? repoToolCacheEnv(resolve(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const tally = {};
const report = (step, status, detail, screenshot) => {
  const row = JSON.stringify({ step, status, detail, screenshot });
  tally[status] = (tally[status] ?? 0) + 1;
  console.log(row);
  appendFileSync(join(out, "results.jsonl"), `${row}\n`);
};
const consoleErrors = [];
try {
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
  page = await open(url, "en-US");
  page.setDefaultTimeout(15000);
  for (const [name, run] of Object.entries(steps)) {
    if (wanted && !wanted.includes(name)) continue;
    errors = [];
    let status = "pass", detail;
    try { detail = await run(); } catch (error) {
      status = error instanceof Missing ? "missing" : error instanceof Blocked ? "blocked" : error instanceof Unverified ? "unverified" : "fail";
      detail = String(error.message ?? error).slice(0, 500);
    }
    if (errors.length) { if (status === "pass") status = "fail"; detail += ` | console errors=${errors.length}: ${errors[0].slice(0, 200)}`; consoleErrors.push(...errors.map((text) => `${name}: ${text}`)); }
    const screenshot = join(out, `${name}.png`);
    await page.screenshot({ path: screenshot }).catch(() => {});
    report(name, status, detail, screenshot);
    await page.mouse.up().catch(() => {});
    await page.keyboard.press("Escape").catch(() => {});
  }
  report("console", consoleErrors.length ? "fail" : "pass", consoleErrors.length ? `${consoleErrors.length} errors; first: ${consoleErrors[0].slice(0, 300)}` : "no console errors", null);
} catch (error) {
  report("harness", "fail", String(error.message ?? error).slice(0, 500), null);
}
console.log(JSON.stringify({ summary: tally, out }));
await browser?.close();
process.exit(Object.keys(tally).every((status) => status === "pass") ? 0 : 1);
