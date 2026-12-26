/** 🧭️ Is a wall drawn in the 3D window stored where the clicks were? Demo House, two clicks in the 3D window on the ground storey's plane, the stored axis read from an IFC4 export (`ifc-walls.mjs`; 1223e and 1223f offer no JSON), compared with where the clicks' rays meet that
 * plane (site + building + storey elevation; the published 1223e leaves the elevations out, so it must fail there). The camera is read from the matrices the 3D canvas hands to WebGL. Under three minutes, one Chrome.
 * usage from the repository root: bun wall3d.mjs <url> <folder for pictures>; exit 0 stored as clicked, 1 stored elsewhere or not at all, 2 nothing proven. */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { placed, readHouse, unplaced } from "./ifc-walls.mjs";

const TOLERANCE = 0.3, LENGTH = 2;

/** ✖️ Column-major 4x4 product, as WebGL holds matrices. */
export const multiply = (a, b) => Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((sum, k) => sum + a[k * 4 + (i % 4)] * b[Math.floor(i / 4) * 4 + k], 0));
export const apply = (m, [x, y, z, w = 1]) => [0, 1, 2, 3].map((row) => m[row] * x + m[4 + row] * y + m[8 + row] * z + m[12 + row] * w);
export function invert(m) {
  const rows = [0, 1, 2, 3].map((r) => [...[0, 1, 2, 3].map((c) => m[c * 4 + r]), ...[0, 1, 2, 3].map((c) => (c === r ? 1 : 0))]);
  for (let column = 0; column < 4; column += 1) {
    const pivot = rows.slice(column).reduce((best, row, i) => (Math.abs(row[column]) > Math.abs(rows[best][column]) ? column + i : best), column);
    [rows[column], rows[pivot]] = [rows[pivot], rows[column]];
    const scale = rows[column][column];
    rows[column] = rows[column].map((value) => value / scale);
    rows.forEach((row, i) => { if (i !== column) rows[i] = row.map((value, j) => value - row[column] * rows[column][j]); });
  }
  return Array.from({ length: 16 }, (_, i) => rows[i % 4][4 + Math.floor(i / 4)]);
}
/** 🎯️ The world point of the plane z = `height` under a pixel of the canvas box, or null behind the camera. */
export function onPlane({ projection, view }, box, [px, py], height) {
  const back = invert(multiply(projection, view)), ndc = [((px - box.x) / box.width) * 2 - 1, 1 - ((py - box.y) / box.height) * 2];
  const [near, far] = [-1, 1].map((depth) => { const p = apply(back, [ndc[0], ndc[1], depth]); return p.slice(0, 3).map((v) => v / p[3]); });
  const t = (height - near[2]) / (far[2] - near[2]);
  return t > 0 ? [near[0] + t * (far[0] - near[0]), near[1] + t * (far[1] - near[1]), height] : null;
}
/** 📍️ The pixel a world point is painted at, or null behind the camera. */
export function toPixel({ projection, view }, box, point) {
  const [x, y, , w] = apply(multiply(projection, view), point);
  return w > 0 ? [box.x + ((x / w + 1) / 2) * box.width, box.y + ((1 - y / w) / 2) * box.height] : null;
}
/** 📸️ Remembers, per canvas, the camera of the last draw whose projection has the canvas's own proportion (not a shadow or gizmo camera): a perspective one, or a parallel one that is turned, so that a flat overlay, which looks
 * straight along z, is not taken for the scene. */
export function readCameras() {
  const names = new WeakMap(), held = new WeakMap();
  for (const proto of [WebGL2RenderingContext.prototype]) {
    const locate = proto.getUniformLocation, matrix = proto.uniformMatrix4fv, use = proto.useProgram;
    let program = null;
    proto.useProgram = function (next) { program = next; return use.call(this, next); };
    proto.getUniformLocation = function (of, name) { const location = locate.call(this, of, name); if (location && (name === "projectionMatrix" || name === "viewMatrix")) names.set(location, name); return location; };
    proto.uniformMatrix4fv = function (location, transpose, data, offset, length) {
      const name = location && names.get(location);
      if (name && program) { const at = offset ?? 0, own = held.get(program) ?? {}; own[name] = Array.from(data.slice(at, at + 16)); held.set(program, own); }
      return matrix.call(this, location, transpose, data, ...(offset === undefined ? [] : length === undefined ? [offset] : [offset, length]));
    };
    for (const draw of ["drawArrays", "drawElements", "drawArraysInstanced", "drawElementsInstanced", "drawRangeElements"]) {
      const paint = proto[draw];
      proto[draw] = function (...args) {
        const own = program && held.get(program), p = own?.projectionMatrix, canvas = this.canvas;
        if (p && own.viewMatrix && (p[11] === -1 || (p[11] === 0 && [0, 5, 10].some((i) => Math.abs(own.viewMatrix[i] - 1) > 1e-6))) && canvas?.height && Math.abs(p[5] / p[0] / (canvas.width / canvas.height) - 1) < 0.02) canvas.semioCamera = { projection: p, view: own.viewMatrix };
        return paint.apply(this, args);
      };
    }
  }
}

async function main(url, out) {
  const { createDriver } = await import("../bim-editor-driver.ts");
  const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
  const folder = resolve(out); mkdirSync(folder, { recursive: true });
  const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
  await context.addInitScript(readCameras);
  const page = await context.newPage(), errors = []; page.setDefaultTimeout(20000);
  page.on("console", (line) => line.type() === "error" && errors.push(line.text().slice(0, 160)));
  const driver = createDriver(page, url, folder, "en");
  const model = async (name) => readHouse((await driver.download(name, () => driver.action("plan", "exportModel", { format: "ifc4" }))).toString("utf8"));
  const end = async (code, text) => { console.log(text); if (errors.length) console.log("console:", JSON.stringify([...new Set(errors)].slice(0, 3))); await browser.close(); process.exit(code); };
  try {
    await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(10000);
    await driver.show("plan"); await driver.idle();
    const before = await model("before.ifc");
    await driver.idle();
    const storeys = Object.entries(before.storeys).sort(([, a], [, b]) => a.elevation - b.elevation), [ground, storey] = storeys.find(([, one]) => one.elevation > -1e-6) ?? storeys[0];
    const building = before.buildings[storey.building], site = { elevation: before.siteElevation };
    const height = site.elevation + building.elevation + storey.elevation;
    const corners = Object.values(before.walls).flatMap((wall) => wall.axis ?? []);
    const [low, high] = [Math.min, Math.max].map((pick) => [0, 1].map((axis) => pick(...corners.map((p) => p[axis]))));
    await driver.show("world"); await page.waitForTimeout(1500);
    const surface = await driver.surface("world").boundingBox();
    const view = () => page.evaluate(([x, y]) => { const canvas = [...document.querySelectorAll("canvas")].find((one) => { const b = one.getBoundingClientRect(); return b.left <= x && x <= b.right && b.top <= y && y <= b.bottom && one.semioCamera; }); if (!canvas) return null; const b = canvas.getBoundingClientRect(); return { ...canvas.semioCamera, box: { x: b.left, y: b.top, width: b.width, height: b.height } }; }, [surface.x + surface.width / 2, surface.y + surface.height / 2]);
    await page.mouse.move(surface.x + surface.width * 0.5, surface.y + surface.height * 0.6, { steps: 4 }); await page.waitForTimeout(1000);
    await driver.focus("world"); await driver.arm("w", "world"); await page.waitForTimeout(1500); await page.screenshot({ path: join(folder, "armed.png") });
    const camera = await view();
    if (!camera) await end(2, "NOTHING PROVEN: the camera of the 3D window was not read");
    const free = (pixel) => pixel && page.evaluate(([x, y]) => ((top) => { const area = top?.getBoundingClientRect(); return !!top && !top.closest("button, input, a, [role=dialog], [role=menu], [role=tree]") && area.width > 300 && area.height > 300; })(document.elementFromPoint(x, y)), pixel);
    let chosen = null;
    for (let row = 0.85; row > 0.2 && !chosen; row -= 0.05) for (let column = 0.1; column < 0.9 && !chosen; column += 0.05) {
      const hit = onPlane(camera, camera.box, [camera.box.x + camera.box.width * column, camera.box.y + camera.box.height * row], height);
      if (!hit) continue;
      const first = unplaced(building, hit).map((v) => Math.round(v * 2) / 2), second = [first[0] + LENGTH, first[1]];
      const outside = (p) => p.some((v, axis) => v < low[axis] - 1 || v > high[axis] + 1) && p.every((v, axis) => Math.abs(v - (low[axis] + high[axis]) / 2) < 30);
      if (!outside(first) || !outside(second)) continue;
      const pixels = [first, second].map((p) => toPixel(camera, camera.box, [...placed(building, p), height]));
      if ((await free(pixels[0])) && (await free(pixels[1]))) chosen = { model: [first, second], pixels };
    }
    if (!chosen) await end(2, "NOTHING PROVEN: no free ground beside the house is in the 3D view");
    for (const pixel of chosen.pixels) { await page.mouse.move(...pixel, { steps: 8 }); await page.waitForTimeout(800); await page.mouse.click(...pixel); await page.waitForTimeout(1500); }
    await page.screenshot({ path: join(folder, "3d.png") });
    await page.keyboard.press("Escape"); await page.keyboard.press("Escape"); await page.waitForTimeout(2000);
    await driver.show("plan"); await page.waitForTimeout(3000); await page.screenshot({ path: join(folder, "plan.png") });
    const after = await model("after.ifc"), drawn = Object.entries(after.walls).filter(([id]) => !before.walls[id]).map(([, wall]) => wall);
    const groundOnly = chosen.pixels.map((pixel) => { const hit = onPlane(camera, camera.box, pixel, height - site.elevation - building.elevation); return hit && unplaced(building, hit).map((v) => Math.round(v * 10) / 10); });
    const stored = drawn[0]?.axis;
    const off = stored ? Math.min(...[stored, [...stored].reverse()].map((pair) => Math.max(...pair.map((p, i) => Math.hypot(p[0] - chosen.model[i][0], p[1] - chosen.model[i][1]))))) : Infinity;
    const report = { storey: ground, storedOnStorey: drawn[0]?.storey ?? null, siteElevation: site.elevation, planeHeight: height, rotation: building.rotation, clicked: chosen.model, pixels: chosen.pixels.map((p) => p.map(Math.round)), stored: stored ?? null, newWalls: drawn.length, offMetres: Number.isFinite(off) ? Math.round(off * 100) / 100 : null, ifElevationsWereLeftOut: groundOnly };
    writeFileSync(join(folder, "wall3d.json"), JSON.stringify(report, null, 1));
    await end(drawn.length === 1 && off <= TOLERANCE ? 0 : 1, `${drawn.length === 1 && off <= TOLERANCE ? "ok" : "FAILED"} wall-drawn-in-3d: expected one wall within ${TOLERANCE} m of ${JSON.stringify(chosen.model)}, actual ${JSON.stringify(report)}`);
  } catch (error) {
    await page.screenshot({ path: join(folder, "stopped.png") }).catch(() => {});
    await end(2, `NOTHING PROVEN: ${String(error.message).split("\n")[0]}`);
  }
}

if (import.meta.main) await main(process.argv[2], process.argv[3]);
