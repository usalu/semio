import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const { writeGuestTrace } = await import(join(matrix, "guest-trace.mjs"));

if (dimension !== "2d") throw Error("The focused boundary utility is available in FEM 2D");
const fixtureRoot = join(root, "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/🖱️canvas-gesture/🧪️tests/🔬️unit");
const read = file => JSON.parse(readFileSync(join(fixtureRoot, file), "utf8"));
const topology = read("🔣️boundary-topology.json");
const drag = read("🔣️boundary-drag.json");
const origin = [-8, 7];
const translated = ([x, y]) => [x + origin[0], y + origin[1]];
const outline = topology.outline.map(translated);
const [dx, dy] = drag.modelDelta;
const moved = outline.map(([x, y], i) => i === 2 ? [x + dx, y + dy] : [x, y]);
const inserted = [...moved];
inserted.splice(topology.insertIndex, 0, translated(topology.insert));
const removed = inserted.filter((_, i) => i !== topology.removeIndex);
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receiptUrl);
  const identity = await response.json();
  if (!response.ok || !/^[0-9a-f]{64}$/.test(identity.wasmSha256)) throw Error("Missing component receipt");
  return identity.wasmSha256;
}
const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("The origin is serving an unexpected component");
const out = join(import.meta.dir, "🗑️generated", "canvas-boundary-2d-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS["2d"], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const row = /Boundary canvas fixture/;
const canvas = () => ctx.modelPanel().locator("canvas").first();

async function select() {
  const result = await ctx.selectRow(row, { group: "Regions" });
  if (!result.ok) throw Error(result.why ?? "Could not select the authored region");
  return result.sel?.id ?? (await ctx.selection()).id;
}
async function inspect(expected, step) {
  let actual;
  const wait = await ctx.until(async () => {
    const field = await ctx.field("Outline", ["region.outline"]);
    if (!field) return false;
    actual = JSON.parse(await ctx.readField(field));
    return actual.length === expected.length && actual.every((p, index) => p.length === 2 && p.every((v, axis) => Math.abs(v - expected[index][axis]) < 0.051));
  }, 20_000, 120);
  if (wait < 0) throw Error(step + " expected " + JSON.stringify(expected) + " but read " + JSON.stringify(actual));
  steps.push(step);
}
async function point([x, y]) {
  const bounds = await canvas().boundingBox();
  if (!bounds) throw Error("Model canvas is unavailable");
  const cx = bounds.x + bounds.width / 2 + (40 + x * drag.scale) * drag.zoom;
  const cy = bounds.y + (bounds.height - 32) / 2 + (40 - y * drag.scale) * drag.zoom;
  if (cx < bounds.x || cx >= bounds.x + bounds.width || cy < bounds.y || cy >= bounds.y + bounds.height) throw Error("Fixture vertex is outside the viewport");
  return [cx, cy] as const;
}
async function moveVertex(from, to, cancel = false) {
  await ctx.page.mouse.move(...await point(from));
  await ctx.page.mouse.down();
  await ctx.page.mouse.move(...await point(to), { steps: 5 });
  if (cancel) {
    if (!(await ctx.page.evaluate(() => document.activeElement?.classList.contains("semio-canvas-2d-host")))) throw Error("Canvas did not retain keyboard focus");
    await ctx.page.evaluate(() => { const e = document.activeElement as any; const k = Object.keys(e).find(key => key.startsWith("__reactProps"))!; const old = e[k].onKeyDown; e[k].onKeyDown = (...args) => { (window as any).__boundaryKeyDelivered = true; return old(...args); }; });
    await ctx.page.keyboard.press("Escape");
    console.log("key delivered", await ctx.page.evaluate(() => (window as any).__boundaryKeyDelivered));
  }
  await ctx.page.mouse.up();
}
async function shifted(at) {
  await ctx.page.keyboard.down("Shift");
  try { await ctx.page.mouse.click(...await point(at)); }
  finally { await ctx.page.keyboard.up("Shift"); }
}
async function history(action) {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.panel("Artifact", true);
  await ctx.panel("Inspection", true);
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  const material = await ctx.selectRow(APPS["2d"].rows.material, { group: "Materials" });
  const materialId = material.sel?.id ?? (await ctx.selection()).id;
  if (!materialId) throw Error("No region material available");
  const created = await ctx.runAction("addRegion", {
    name: "Boundary canvas fixture", materialId, x: origin[0], y: origin[1], width: 4, height: 4, thickness: 0.2,
  }, { win: "model" });
  if (!created.pass) throw Error(created.observed);
  const id = await select();
  if (!id) throw Error("The authored region has no inspector identity");
  await inspect(outline, "created the shared four-vertex footprint");
  if (process.argv.includes("--setup-only")) {
    console.log("PASS " + steps.join(" · "));
  } else {
    if (await ctx.util(/^Edit Boundary:/) < 0) throw Error("Edit Boundary could not be activated");
    await ctx.canvasLayout();
    console.log("canvas metrics", await canvas().evaluate(c => ({ width: c.width, height: c.height, clientWidth: c.clientWidth, clientHeight: c.clientHeight, dpr: devicePixelRatio })));
    const [hitX, hitY] = await point(outline[2]);
    if (!(await canvas().evaluate((element, [x, y]) => document.elementFromPoint(x, y) === element, [hitX, hitY]))) throw Error("The vertex is obscured by another control");
    await moveVertex(outline[2], moved[2], true);
    await moveVertex(outline[2], moved[2]);
    await inspect(moved, "moved the exact canvas vertex");
    await shifted(translated(topology.insert));
    await inspect(inserted, "inserted at the projected edge point");
    await shifted(moved[topology.removeIndex]);
    await inspect(removed, "removed the exact outline vertex");
    await history("Undo");
    await inspect(inserted, "Undo restored the removed vertex");
    await history("Undo");
    await inspect(moved, "Undo removed precisely the canvas insertion");
    await history("Undo");
    await inspect(outline, "Undo restored the original polygon and Escape created no extra edit");
    await history("Redo");
    await inspect(moved, "Redo moved the vertex again");
    if ((await ctx.selection()).id !== id) throw Error("The canvas changed the region identity");
    if (await digest() !== wasmSha256) throw Error("The component changed during verification");
    writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
    console.log("PASS " + steps.join(" · "));
  }
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("canvas-boundary-failure").catch(() => undefined);
  throw error;
} finally {
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(ctx.page, join(out, "guest-trace.json")).catch(() => undefined);
  await browser.close();
}
