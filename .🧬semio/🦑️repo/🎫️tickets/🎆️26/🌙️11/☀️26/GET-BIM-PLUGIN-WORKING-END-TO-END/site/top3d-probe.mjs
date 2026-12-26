/** 🖱️ In the 3D window of a turned and raised Demo House, through its real camera: a door picked, a column placed, picked and moved by clicks, each judged from a glTF export. usage from the repository root: bun top3d-probe.mjs <url> <folder>. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { mkdirSync } from "node:fs";
import { createDriver } from "../bim-editor-driver.ts";
import { placed, readHouse, unplaced } from "./ifc-walls.mjs";
import { readCameras, toPixel } from "./wall3d.mjs";

const [url, out] = process.argv.slice(2), folder = resolve(out); mkdirSync(folder, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
await context.addInitScript(readCameras);
const page = await context.newPage();
page.setDefaultTimeout(10000);
/** 🧊️ The elements of a glTF binary export by id, with their world box read from the file itself (Y-up back to `x` east, `y` north, `z` up). */
const elementsOf = (bytes) => {
  const scene = JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString("utf8")), found = new Map();
  const turn = ([x, y, z, w], [a, b, c]) => { const u = 2 * (y * c - z * b), v = 2 * (z * a - x * c), t = 2 * (x * b - y * a); return [a + w * u + y * t - z * v, b + w * v + z * u - x * t, c + w * t + x * v - y * u]; };
  const walk = (index, place) => {
    const node = scene.nodes[index], here = (point) => place(turn(node.rotation ?? [0, 0, 0, 1], point).map((value, axis) => value + (node.translation?.[axis] ?? 0)));
    if (node.mesh !== undefined && node.extras?.id) {
      const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
      for (const primitive of scene.meshes[node.mesh].primitives) {
        const { min, max } = scene.accessors[primitive.attributes.POSITION];
        for (let corner = 0; corner < 8; corner += 1) {
          const [gx, gy, gz] = here([0, 1, 2].map((axis) => (corner & (1 << axis) ? max[axis] : min[axis])));
          [gx, -gz, gy].forEach((value, axis) => { low[axis] = Math.min(low[axis], value); high[axis] = Math.max(high[axis], value); });
        }
      }
      found.set(node.extras.id, { kind: node.extras.kind, storey: node.extras.storey, low, high, centre: low.map((value, axis) => (value + high[axis]) / 2), size: low.map((value, axis) => high[axis] - value) });
    }
    for (const child of node.children ?? []) walk(child, here);
  };
  for (const root of scene.scenes[scene.scene ?? 0].nodes) walk(root, (point) => point);
  return found;
};
const driver = createDriver(page, url, folder, "en"), wait = (ms) => page.waitForTimeout(ms), say = (text) => console.log(new Date().toTimeString().slice(0, 8), text);
const open = async () => { await driver.panel("Properties", "Inspection"); await wait(800); }, height = async () => { await open(); return driver.inferred("height"); };
const value = async (key) => { await open(); return driver.node(`bim-properties.${key}.input`).inputValue(); };
const set = async (key, text) => { await driver.properties(); await driver.node(`bim-properties.${key}.input`).click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type(text); await page.keyboard.press("Tab"); await wait(2500); };
const row = async (label) => { for (let tries = 0; tries < 5; tries += 1) { const found = page.getByRole("treeitem").filter({ hasText: new RegExp(`^${label}`, "u") }).first(); if (await found.isVisible().catch(() => false)) return found; await driver.panel(driver.word("outliner"), "Artifact"); await wait(600); } throw new Error(`no outliner row ${label}`); };
try {
  await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await wait(8000);
  await (await row("Plot")).click({ position: { x: 60, y: 8 } }); await wait(1000); await set("elevation", "542");
  const site = await row("Plot"); if ((await site.getAttribute("aria-expanded")) === "false") { await site.focus(); await page.keyboard.press("ArrowRight"); await wait(800); }
  await (await row("House")).click({ position: { x: 60, y: 8 } }); await wait(1000); await set("origin", "6, 9"); await set("rotation", "30"); await wait(4000);
  const text = async (name, window, format) => driver.download(name, () => driver.action(window, "exportModel", { format }));
  const house = readHouse((await text("house.ifc", "plan", "ifc4")).toString("utf8")), storey = Object.values(house.storeys).sort((a, b) => a.elevation - b.elevation).find((one) => one.elevation > -1e-6), building = house.buildings[storey.building], floor = house.siteElevation + building.elevation + storey.elevation;
  let exported = 0;
  const elements = async () => [...elementsOf(await text(`m${(exported += 1)}.glb`, "world", "glb")).values()].map((one) => ({ kind: one.kind, at: unplaced(building, one.centre.slice(0, 2)).map((value) => Math.round(value * 100) / 100) }));
  await driver.show("world");
  const measure = page.locator('[id*="bim.measure.world.projection"]:visible').first();
  if (!(await measure.count())) await driver.byId("framework.window.bimEditWorld.measures.unfold").click();
  await measure.click(); await page.getByRole("option", { name: "Orthographic", exact: true }).first().click(); await wait(6000);
  const screen = async (x, y, up = 0) => { const [cx, cy] = await driver.within("world", 0.5, 0.5); const camera = await page.evaluate(([px, py]) => { const canvas = [...document.querySelectorAll("canvas")].find((one) => { const b = one.getBoundingClientRect(); return one.semioCamera && b.left <= px && px <= b.right && b.top <= py && py <= b.bottom; }); const b = canvas.getBoundingClientRect(); return { ...canvas.semioCamera, box: { x: b.left, y: b.top, width: b.width, height: b.height } }; }, [cx, cy]); return toPixel(camera, camera.box, [...placed(building, [x, y]), floor + up]); };
  const press = async (x, y) => { const at = await screen(x, y); await page.mouse.move(...at, { steps: 4 }); await wait(500); await page.mouse.click(...at); await wait(1800); };
  const near = (row, x, y, tolerance) => Math.hypot(row.at[0] - x, row.at[1] - y) <= tolerance;
  await driver.focus("world"); await driver.arm("d", "world");
  await press(5, 0); await driver.idle(); await wait(3000);
  const floorDoors = (await elements()).filter((row) => row.kind === "door");
  say(`${floorDoors.length === 1 && near(floorDoors[0], 5, 0, 0.15) ? "ok" : "FAILED"} door by a click on the floor under the wall at 5,0: doors at ${JSON.stringify(floorDoors.map((row) => row.at))}`);
  if (floorDoors.length) { await driver.focus("world"); await driver.undo(floorDoors.length); await wait(3000); }
  await driver.focus("world"); await driver.arm("d", "world");
  const toward = await page.evaluate(() => { const view = [...document.querySelectorAll("canvas")].find((one) => one.semioCamera && one.getBoundingClientRect().width > 300).semioCamera.view; return [-view[2], -view[6]]; });
  const normal = [-Math.sin(building.rotation), Math.cos(building.rotation)], side = toward[0] * normal[0] + toward[1] * normal[1] < 0 ? 0.15 : -0.15;
  say(`the face turned to the camera is at y = ${side}`);
  const face = await screen(5, side, 1); await page.mouse.move(...face, { steps: 4 }); await wait(500); await page.mouse.click(...face); await wait(1800); await driver.idle(); await wait(3000);
  await page.screenshot({ path: join(folder, "door.png") });
  const doors = (await elements()).filter((row) => row.kind === "door");
  say(`${doors.length === 1 && near(doors[0], 5, 0, 0.15) ? "ok" : "FAILED"} door placed by a click on the wall face at 5 m: doors at ${JSON.stringify(doors.map((row) => row.at))}`);
  if (process.env.DOOR_ONLY) { await browser.close(); process.exit(0); }
  await driver.focus("plan"); await driver.arm("c"); await driver.enter("7,3"); await driver.idle(); await wait(3000);
  await driver.focus("plan"); await driver.press("v"); await page.screenshot({ path: join(folder, "typed-column.png") });
  const plan = await driver.surface("plan").boundingBox(), columnBefore = (await elements()).filter((row) => row.kind === "column");
  say(`column typed at 7,3 stands at ${JSON.stringify(columnBefore.map((row) => row.at))}`);
  await driver.focus("world"); await driver.press("c"); await press(3, 2); await driver.idle(); await wait(3000);
  const clicked = (await elements()).filter((row) => row.kind === "column");
  say(`${clicked.some((row) => near(row, 3, 2, 0.15)) ? "ok" : "FAILED"} column by one click in 3D at 3,2: columns at ${JSON.stringify(clicked.map((row) => row.at))}`);
  await driver.focus("world"); await driver.press("v"); await press(3, 2); await driver.press("e"); await press(3, 2); await press(3, 4); await wait(4000); await driver.idle();
  const moved = (await elements()).filter((row) => row.kind === "column");
  await page.screenshot({ path: join(folder, "moved.png") });
  say(`${moved.length === clicked.length && moved.some((row) => near(row, 3, 4, 0.15)) && !moved.some((row) => near(row, 3, 2, 0.15)) ? "ok" : "FAILED"} column picked and moved by two clicks in 3D from 3,2 to 3,4: columns at ${JSON.stringify(moved.map((row) => row.at))}, walls ${JSON.stringify((await elements()).filter((row) => row.kind === "wall").map((row) => row.at))}`);
} catch (error) { say(`stopped: ${String(error.message).split("\n")[0]}`); await page.screenshot({ path: join(folder, "stopped.png") }).catch(() => {}); }
await browser.close();
