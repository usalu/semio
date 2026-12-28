/** 🧊️ Headless user journeys of the lowpoly editor against an already served static site of the lowpoly playground: boot, primitives, picking, gumball, extrude, history, paint, UV, mesh export and import, reload.
 * Usage: `bun lowpoly-journeys.ts [--lang=en|de] [--only=name,name …] [name …] [--site=/path/to/candidate | --url=http://127.0.0.1:6079/] [--run-id=release] [--timeout=300] [--list]`; `en` unless `--lang` says otherwise; one browser for the run, a fresh context per journey, one journey at a time.
 * Screenshots, downloads and `results.json` (merged by journey name) go to `🗑️generated/journeys/<lang>`.
 * Every journey fails on a guest crash, on an input refusal it did not announce in `seat.expected`, on a page error, console error, failed request or HTTP status from 400.
 * @see ./lowpoly-journeys.md */
import assert from "node:assert/strict";
import { calibrateGumball } from "./gumball-calibration";
import { startLowpolyStatic } from "./lowpoly-static.ts";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { launchChromium } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { join, resolve } from "node:path";
import type { Browser, Locator, Page, Request } from "playwright";

type Lang = "en" | "de";
type Vector = [number, number, number];
type Labelled = Record<Lang, string>;
type Latency = { name: string; ms: number };
type Instance = { id: string; meshId: string; position: Vector; rotation: [number, number, number, number]; scale: Vector };
type Mesh = {
  positions: number[];
  indices: number[];
  faceIds?: number[];
  vertexIds?: number[];
  uvs?: number[];
  edgePositions?: number[];
  edgeIds?: number[];
  edgeVertexIds?: number[];
  paintTextureBase64?: string;
};
type Scene = { instances: Instance[]; meshes: Map<string, Mesh> };
type Selection = { selectedIds: string[]; activeObjectId: string | null; componentIds: number[]; gumballActive: boolean; gumballTarget: Vector | null; activeUtility: string; transformMode?: string; selectionMode?: string; gumballFrame?: [number, number, number, number] };
type Camera = { position: Vector; target: Vector; up: Vector | null; fov: number | null; zoom: number };
type Result = { name: string; lang: Lang; status: "pass" | "fail"; ms: number; latencies: Latency[]; summary: { name: string; count: number; median: number; max: number }[]; notes: string[]; errors: string[] };
type Seat = { page: Page; lang: Lang; out: string; latencies: Latency[]; notes: string[]; picker: { name: string; bytes: Buffer } | null; scratch: Page; expected: RegExp[]; fatal: string | null; committed?: number };
type Journey = (seat: Seat) => Promise<void>;

const args = process.argv.slice(2);
const option = (name: string) => args.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3);
const siteOption = option("site");
const site = siteOption === undefined ? undefined : resolve(siteOption);
assert(site === undefined || option("url") === undefined, "supply either --site or --url");
let url = option("url") ?? process.env.LOWPOLY_URL ?? "http://127.0.0.1:6079/";
const timeoutMs = Number(option("timeout") ?? 300) * 1000;
const ticket = import.meta.dir;
const root = resolve(ticket, "../../../../../../..");
const runId = option("run-id");
assert(runId === undefined || /^[a-z0-9][a-z0-9-]{0,31}$/u.test(runId), "--run-id uses 1–32 lowercase letters, digits or hyphens");
const generated = join(ticket, "🗑️generated", "journeys", runId ?? "");
const osDev = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const matrix = await import(join(osDev, "🧪️tests/🧮️program-matrix/🟦️.ts"));
const { repoPlaywrightBrowsersPath } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(root);

const APP = "s.lowpoly.lowpoly@1/*#editor";
const MODEL = '[data-surface-id="window:lowpoly-main"]';
const UV = '[data-surface-id="window:lowpoly-uv"]';
const VIEWER = '[data-surface-id="window:framework.window.mesh"]';
const CRASH = /The editor was restarted|Der Editor wurde neu gestartet/u;
const OVERLAYS = '[data-slot="panel"],[data-semio-transient-notice],[data-slot="engagement"],[data-slot="window-action-pane"]{visibility:hidden!important}';
const PRIMITIVES: Record<string, Labelled> = {
  box: { en: "Cube", de: "Würfel" },
  plane: { en: "Plane", de: "Ebene" },
  cylinder: { en: "Cylinder", de: "Zylinder" },
  cone: { en: "Cone", de: "Kegel" },
  ico_sphere: { en: "Ico Sphere", de: "Ikosphäre" },
  sphere: { en: "UV Sphere", de: "UV-Kugel" },
  torus: { en: "Torus", de: "Torus" },
  pyramid: { en: "Pyramid", de: "Pyramide" },
  wedge: { en: "Wedge", de: "Keil" },
  stairs: { en: "Stairs", de: "Treppe" },
  tube: { en: "Tube", de: "Rohr" },
};
const CUBE = [[-1, -1, -1], [1, -1, -1], [1, 1, -1], [-1, 1, -1], [-1, -1, 1], [1, -1, 1], [1, 1, 1], [-1, 1, 1]] as Vector[];
const CUBE_QUADS = [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]];
const cubeObj = () => Buffer.from(["o cube", ...CUBE.map(point => `v ${point.join(" ")}`), ...CUBE_QUADS.map(quad => `f ${quad.join(" ")}`), ""].join("\n"));

const sleep = (ms: number) => new Promise(done => setTimeout(done, ms));
const add = (a: Vector, b: Vector): Vector => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: Vector, b: Vector): Vector => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const times = (a: Vector, s: number): Vector => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: Vector, b: Vector) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Vector, b: Vector): Vector => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const length = (a: Vector) => Math.hypot(...a);
const unit = (a: Vector) => times(a, 1 / length(a));
let running: Seat | null = null;
let polling = 100;

/** ⏳️ Polls `probe` until it answers something truthy, else throws naming what was awaited. */
async function until<T>(what: string, probe: () => Promise<T | false | null | undefined>, ms = 60_000): Promise<T> {
  const end = Date.now() + ms;
  let last: unknown;
  for (;;) {
    assert(!running?.fatal, `guest crashed while waiting for ${what}: ${running?.fatal}`);
    try {
      const value = await probe();
      if (value) return value;
    } catch (error) { last = error; }
    assert(Date.now() < end, `timed out after ${ms} ms waiting for ${what}${last ? `: ${String(last).slice(0, 200)}` : ""}`);
    await sleep(polling);
  }
}

/** 🏁️ Restarts the running latency clock at the input that commits the interaction, so the harness's own panel opening and settling waits are not measured. */
const committing = (seat: Seat) => () => void (seat.committed = performance.now());

/** ⏱️ Runs one user interaction and records the time from its committing input (else from its start) until its visible effect. */
async function timed<T>(seat: Seat, name: string, act: () => Promise<unknown>, effect: () => Promise<T>): Promise<T> {
  seat.committed = undefined;
  const started = performance.now();
  await act();
  polling = 10;
  const value = await effect().finally(() => void (polling = 100));
  seat.latencies.push({ name, ms: Math.round(performance.now() - (seat.committed ?? started)) });
  return value;
}

async function press(seat: Seat, selector: string, beforePress?: () => void) {
  await until(`control ${selector}`, async () => (await seat.page.locator(selector).count()) > 0, 30_000);
  const outcome = await matrix.clickUncovered(seat.page, selector, beforePress);
  assert.equal(outcome, "ok", `click ${selector}: ${outcome}`);
}

async function closePanels(seat: Seat) {
  const open: string[] = await seat.page.evaluate(() => [...document.querySelectorAll('[data-slot="panel"]')].filter(panel => panel instanceof HTMLElement && panel.offsetParent !== null).map(panel => panel.id.replace(/^framework\.panelTab\./u, "")).filter(Boolean));
  for (const id of open) await matrix.click(seat.page, `[data-slot="panel-tab-button"][id="${id}"], [id="${id}"]`);
  const drawer = seat.page.locator('[id^="command.category."]').first();
  if (await drawer.isVisible().catch(() => false)) await matrix.click(seat.page, '[id="framework.category.command"]');
  if (open.length) await sleep(500);
}

/** 🎛️ Runs a command from the footer Command panel, seating `values` in its staged form and executing it when it has one. */
async function command(seat: Seat, verb: string, values: Record<string, string> = {}) {
  const staged = Object.keys(values).length > 0;
  const outcome = await matrix.clickCommandRow(seat.page, verb, staged ? undefined : committing(seat));
  assert.equal(outcome, "ok", `command ${verb}: ${outcome}`);
  for (const [key, value] of Object.entries(values)) {
    const seated = await matrix.fillStagedArgument(seat.page, key, value, "");
    assert.equal(seated, `${key}=${value}`, `command ${verb} argument`);
  }
  if (!staged) return;
  committing(seat)();
  assert.equal(await matrix.submitStagedVerb(seat.page, verb), "ok", `execute ${verb}`);
}

async function paintFill(seat: Seat) {
  await matrix.unfoldActionsRail(seat.page);
  const row = '[data-slot="window-action-pane"] [id="action.paintFill"]';
  if (await seat.page.locator(row).count()) await press(seat, row, committing(seat));
  else await command(seat, "paintFill");
  if (await seat.page.locator('[data-slot="window-action-pane"]').first().isVisible().catch(() => false)) await matrix.click(seat.page, '[id$="lowpolyMain.engagement.toggle"]');
}

async function engagement(seat: Seat, id: string) {
  await press(seat, `[id="lowpoly.opt.${id}"]`);
  const mode = /^select-(mesh|vertex|edge|face)$/u.exec(id)?.[1];
  if (mode) await until(`selection mode ${mode}`, async () => (await selection(seat)).selectionMode === mode, 30_000);
}

const UTILITY_SHORTCUTS = { move: "g", rotate: "r", scale: "s" };
const TOOL_SHORTCUTS = { brush: "Shift+B", eraser: "Shift+E", eyedropper: "Shift+I", fill: "Shift+K" };

async function armShortcut(seat: Seat, chord: string, description: string, active: (state: Selection) => boolean, target = MODEL) {
  if (!active(await selection(seat))) {
    await seat.page.locator(target).first().focus();
    await seat.page.keyboard.press(chord);
  }
  await until(description, async () => active(await selection(seat)), 15_000);
}

/** 🧰️ Arms a modeling utility in the 3D window. */
const utility = (seat: Seat, id: keyof typeof UTILITY_SHORTCUTS) =>
  armShortcut(seat, UTILITY_SHORTCUTS[id], `3D utility ${id} to be active`, state => state.activeUtility === id && state.transformMode === id);

/** 🖌️ Arms an app-wide paint tool and waits to see it reach the 3D scene. */
const tool = (seat: Seat, id: keyof typeof TOOL_SHORTCUTS, target = MODEL) =>
  armShortcut(seat, TOOL_SHORTCUTS[id], `paint tool ${id} to be active`, state => state.transformMode === id, target);

async function scene(seat: Seat): Promise<Scene> {
  const raw = await seat.page.locator(MODEL).first().evaluate(host => ({ instances: host.getAttribute("data-instances-json"), meshes: host.getAttribute("data-meshes-json") }));
  const instances = JSON.parse(raw.instances ?? "[]") as Instance[];
  const meshes = new Map((JSON.parse(raw.meshes ?? "[]") as { id: string; data: Mesh }[]).map(entry => [entry.id, entry.data]));
  return { instances, meshes };
}

const selection = async (seat: Seat) => JSON.parse((await seat.page.locator(MODEL).first().getAttribute("data-selection-json")) ?? "{}") as Selection;
const camera = async (seat: Seat) => JSON.parse((await seat.page.locator(MODEL).first().getAttribute("data-viewport-camera-json")) ?? "{}") as Camera;

function rotateByQuaternion(point: Vector, [x, y, z, w]: Instance["rotation"]): Vector {
  const axis: Vector = [x, y, z];
  const t = times(cross(axis, point), 2);
  return add(add(point, times(t, w)), cross(axis, t));
}

function toWorld(instance: Instance, point: Vector): Vector {
  const scaled: Vector = [point[0] * instance.scale[0], point[1] * instance.scale[1], point[2] * instance.scale[2]];
  return add(rotateByQuaternion(scaled, instance.rotation), instance.position);
}

const worldPoints = (instance: Instance, flat: number[]): Vector[] => Array.from({ length: flat.length / 3 }, (_, at) => toWorld(instance, [flat[at * 3]!, flat[at * 3 + 1]!, flat[at * 3 + 2]!]));
const triangleCount = (state: Scene) => state.instances.reduce((sum, instance) => sum + (state.meshes.get(instance.meshId)?.indices.length ?? 0) / 3, 0);
const textures = (state: Scene) => [...state.meshes.values()].map(mesh => mesh.paintTextureBase64 ?? "").join("|");

function bounds(state: Scene) {
  const points = state.instances.flatMap(instance => worldPoints(instance, state.meshes.get(instance.meshId)?.positions ?? []));
  const low = [0, 1, 2].map(axis => Math.min(...points.map(point => point[axis]!))) as Vector;
  const high = [0, 1, 2].map(axis => Math.max(...points.map(point => point[axis]!))) as Vector;
  return { low, high, size: sub(high, low), centre: times(add(low, high), 0.5) };
}

/** 📐️ Client coordinates of a world point, from the perspective camera the surface publishes. */
function projectPoint(view: Camera, box: { x: number; y: number; width: number; height: number }, point: Vector): { x: number; y: number } {
  const forward = unit(sub(view.target, view.position));
  const right = unit(cross(forward, view.up ?? [0, 0, 1]));
  const up = cross(right, forward);
  const relative = sub(point, view.position);
  const half = Math.tan(((view.fov ?? 45) * Math.PI) / 360) / (view.zoom || 1);
  const depth = dot(relative, forward);
  return { x: box.x + (box.width * (1 + dot(relative, right) / (depth * half * (box.width / box.height)))) / 2, y: box.y + (box.height * (1 - dot(relative, up) / (depth * half))) / 2 };
}

async function project(seat: Seat, point: Vector): Promise<{ x: number; y: number }> {
  return projectPoint(await camera(seat), (await seat.page.locator(`${MODEL} canvas`).first().boundingBox())!, point);
}

/** 🎯️ The largest-looking unoccluded triangle of the scene, with the face, a real mesh edge and a vertex on it. */
async function visibleTriangle(seat: Seat, instanceId?: string) {
  const state = await scene(seat);
  const eye = (await camera(seat)).position;
  const all = state.instances.flatMap(instance => {
    const mesh = state.meshes.get(instance.meshId);
    if (!mesh) return [];
    const points = worldPoints(instance, mesh.positions);
    const edges = worldPoints(instance, mesh.edgePositions ?? []);
    return Array.from({ length: mesh.indices.length / 3 }, (_, at) => ({ instance, edges, corners: [0, 1, 2].map(corner => points[mesh.indices[at * 3 + corner]!]!) as [Vector, Vector, Vector], face: mesh.faceIds?.[at] }));
  });
  const hit = (direction: Vector, [a, b, c]: [Vector, Vector, Vector]) => {
    const first = sub(b, a), second = sub(c, a), p = cross(direction, second), determinant = dot(first, p);
    if (Math.abs(determinant) < 1e-9) return null;
    const s = sub(eye, a), u = dot(s, p) / determinant, q = cross(s, first), v = dot(direction, q) / determinant;
    return u >= 0 && v >= 0 && u + v <= 1 ? dot(second, q) / determinant : null;
  };
  const centre = ([a, b, c]: [Vector, Vector, Vector]) => times(add(add(a, b), c), 1 / 3);
  const apparent = ([a, b, c]: [Vector, Vector, Vector]) => Math.abs(dot(cross(sub(b, a), sub(c, a)), unit(sub(eye, a)))) / length(sub(centre([a, b, c]), eye)) ** 2;
  const same = (a: Vector, b: Vector) => length(sub(a, b)) < 1e-4;
  const candidates = instanceId === undefined ? [...all] : all.filter(triangle => triangle.instance.id === instanceId);
  for (const triangle of candidates.sort((left, right) => apparent(right.corners) - apparent(left.corners)).slice(0, 200)) {
    const middle = centre(triangle.corners);
    const distance = length(sub(middle, eye)), direction = unit(sub(middle, eye));
    if (all.some(other => other !== triangle && (hit(direction, other.corners) ?? Infinity) < distance - 1e-3)) continue;
    const pairs = [[0, 1], [1, 2], [2, 0]].map(([a, b]) => [triangle.corners[a!]!, triangle.corners[b!]!] as const);
    const real = pairs.find(([a, b]) => triangle.edges.some((start, at) => at % 2 === 0 && ((same(start, a) && same(triangle.edges[at + 1]!, b)) || (same(start, b) && same(triangle.edges[at + 1]!, a)))));
    if (!real) continue;
    return { ...triangle, centre: middle, edge: times(add(real[0], real[1]), 0.5), vertex: real[0] };
  }
  throw new Error("no unoccluded triangle with a mesh edge is published");
}

async function clickWorld(seat: Seat, point: Vector) {
  const at = await project(seat, point);
  const top = await seat.page.evaluate(({ x, y, host }) => { const element = document.elementFromPoint(x, y); return element?.closest(host) ? null : (element?.outerHTML.slice(0, 160) ?? "nothing"); }, { ...at, host: MODEL });
  assert.equal(top, null, `the model surface is covered at ${Math.round(at.x)},${Math.round(at.y)}`);
  await seat.page.mouse.click(at.x, at.y);
}

const grab = (seat: Seat, host: string): Promise<Buffer> => until(`a screenshot of ${host}`, () => seat.page.locator(`${host} canvas`).first().screenshot({ style: OVERLAYS, animations: "disabled", timeout: 10_000 }), 60_000);

/** 🖼️ Decodes screenshots outside the app: pixels unlike the dominant background colour, and pixels differing from `before`. */
async function pixels(seat: Seat, after: Buffer, before: Buffer = after) {
  return seat.scratch.evaluate(async ([next, previous]) => {
    const decode = async (base64: string) => {
      const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${base64}`)).blob());
      const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
      context.drawImage(bitmap, 0, 0);
      return context.getImageData(0, 0, bitmap.width, bitmap.height).data;
    };
    const a = await decode(next!), b = await decode(previous!);
    const colours = new Map<number, number>();
    const key = (at: number) => ((a[at]! >> 3) << 10) | ((a[at + 1]! >> 3) << 5) | (a[at + 2]! >> 3);
    for (let at = 0; at < a.length; at += 4) colours.set(key(at), (colours.get(key(at)) ?? 0) + 1);
    const background = [...colours].sort((left, right) => right[1] - left[1])[0]![0];
    let content = 0, changed = a.length === b.length ? 0 : a.length / 4;
    for (let at = 0; at < a.length; at += 4) {
      if (key(at) !== background) content += 1;
      if (a.length === b.length && Math.abs(a[at]! - b[at]!) + Math.abs(a[at + 1]! - b[at + 1]!) + Math.abs(a[at + 2]! - b[at + 2]!) > 24) changed += 1;
    }
    return { content, changed };
  }, [after.toString("base64"), before.toString("base64")]);
}

async function settled(seat: Seat, host = MODEL) {
  let previous = await grab(seat, host);
  return until(`${host} to stop repainting`, async () => {
    await sleep(250);
    const next = await grab(seat, host);
    const still = (await pixels(seat, next, previous)).changed < 20;
    previous = next;
    return still && next;
  });
}

const rendered = (seat: Seat, host = MODEL, minimum = 500) => until(`rendered content in ${host}`, async () => (await pixels(seat, await grab(seat, host))).content >= minimum, 120_000);
const repainted = (seat: Seat, before: Buffer, minimum = 150, host = MODEL) => until(`at least ${minimum} changed pixels in ${host}`, async () => (await pixels(seat, await grab(seat, host), before)).changed >= minimum);
const shot = (seat: Seat, name: string) => seat.page.screenshot({ path: join(seat.out, `${name}.png`) });

/** ✋️ Page coordinates on the gumball's X handle of `mode`, confirmed by the surface naming that handle under the pointer;
 * `centre` and `axis` are the drawn origin and the screen vector of one gumball unit along +X, both read off `data-gumball-hits`. */
async function grip(seat: Seat, mode: "move" | "rotate" | "scale") {
  const surface = seat.page.locator(MODEL).first();
  return until(`the ${mode}X handle under the pointer`, async () => {
    const hits = JSON.parse((await surface.getAttribute("data-gumball-hits")) ?? "[]") as { kind: string; sx: number; sy: number }[];
    const box = (await seat.page.locator(`${MODEL} canvas`).first().boundingBox())!;
    const hit = (kind: string) => { const found = hits.find(entry => entry.kind === kind); return found && { x: box.x + found.sx, y: box.y + found.sy }; };
    const { gumballTarget: pivot, gumballFrame = [0, 0, 0, 1] } = await selection(seat);
    const centre = hit("origin"), tip = hit("moveX");
    if (!centre || !tip || !pivot) return null;
    const axis = { x: (tip.x - centre.x) / 0.85, y: (tip.y - centre.y) / 0.85 };
    const view = await camera(seat);
    const estimate = length(sub(view.position, pivot)) / 8;
    const projectAt = (offset: Vector, scale: number) => projectPoint(view, box, add(pivot, times(rotateByQuaternion(offset, gumballFrame), scale)));
    const unitLength = calibrateGumball(distance => projectAt([distance, 0, 0], 1), centre, tip, estimate);
    const along = async (offset: Vector) => projectAt(offset, unitLength);
    const candidates = mode === "move" ? [0.4, 0.3, 0.5, 0.2].map(reach => ({ x: centre.x + axis.x * reach, y: centre.y + axis.y * reach }))
      : mode === "scale" ? [await along([1.45, 0, 0])]
      : await Promise.all([45, 135, 225, 315, 20, 70].map(degrees => along([0, 1.06 * Math.cos((degrees * Math.PI) / 180), 1.06 * Math.sin((degrees * Math.PI) / 180)])));
    for (const candidate of candidates) {
      const span = Math.hypot(candidate.x - centre.x, candidate.y - centre.y) || 1;
      const across = { x: (centre.y - candidate.y) / span, y: (candidate.x - centre.x) / span };
      for (const offset of [0, 2, -2, 4, -4]) {
        const from = { x: candidate.x + across.x * offset, y: candidate.y + across.y * offset };
        await seat.page.mouse.move(from.x, from.y);
        if ((await surface.getAttribute("data-gumball-handle-hit")) === `${mode}X`) return { from, centre, axis };
      }
    }
    return null;
  }, 30_000);
}

/** 🚀️ Loads the shell, seats the language and waits until the editor draws a non-empty scene; returns the time to the first drawn canvas. */
async function boot(seat: Seat, navigate: () => Promise<unknown> = () => seat.page.goto(url, { waitUntil: "commit" })) {
  const started = performance.now();
  await navigate();
  const beacon = await matrix.awaitBeacon(seat.page, Date.now() + 300_000);
  assert(beacon?.startsWith("ready"), `shell beacon: ${beacon}`);
  await matrix.dismissIntroduction(seat.page);
  const model = seat.page.locator(MODEL).first();
  await model.waitFor({ timeout: 120_000 }).catch(async () => {
    seat.notes.push("editor spawned from the palette");
    await seat.page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    await seat.page.locator("[role='dialog'] [data-slot='command-input']").first().fill("lowpoly");
    await seat.page.locator(`[data-command-item-id="spawn.lowpoly"], [data-command-item-id="spawn.lowpoly.${APP}"]`).first().click();
    await model.waitFor({ timeout: 120_000 });
  });
  await until("a published mesh", async () => (await scene(seat)).meshes.size > 0, 180_000);
  await rendered(seat);
  const elapsed = Math.round(performance.now() - started);
  if (!(await seat.page.evaluate(() => document.documentElement.lang)).startsWith(seat.lang)) await matrix.seatLocale(seat.page, seat.lang);
  assert((await seat.page.evaluate(() => document.documentElement.lang)).startsWith(seat.lang), `document language is not ${seat.lang}`);
  await closePanels(seat);
  await settled(seat);
  return elapsed;
}

async function addPrimitiveFromCatalogue(seat: Seat, kind: string) {
  await press(seat, '[data-slot="panel-tab-button"][id="framework.panel.catalogue"], [id="framework.panel.catalogue"]');
  const row = `[data-ui-node-key="lowpoly-play-catalogue.${kind}"], [id$="/lowpoly-play-catalogue.${kind}"]`;
  await until(`catalogue row ${kind}`, async () => (await seat.page.locator(row).count()) > 0);
  assert((await seat.page.locator(row).first().innerText()).includes(PRIMITIVES[kind]![seat.lang]), `catalogue row ${kind} is not labelled ${PRIMITIVES[kind]![seat.lang]}`);
  const objects = (await scene(seat)).instances.length;
  await timed(seat, `add ${kind}`, () => press(seat, row), () => until("one more object", async () => (await scene(seat)).instances.length === objects + 1));
  await closePanels(seat);
}

const addPrimitive = (kind: string): Journey => async seat => {
  await boot(seat);
  const triangles = triangleCount(await scene(seat));
  await addPrimitiveFromCatalogue(seat, kind);
  assert(triangleCount(await scene(seat)) > triangles, "no new triangles");
  await until("the canvas to draw the new mesh", async () => (await seat.page.locator(`${MODEL} canvas`).first().getAttribute("data-world-geometry-drawn"))?.includes((await scene(seat)).instances.at(-1)!.meshId));
  await shot(seat, `add-${kind}`);
};

const pick = (granularity: "object" | "vertex" | "edge" | "face"): Journey => async seat => {
  await boot(seat);
  await engagement(seat, `select-${granularity === "object" ? "mesh" : granularity}`);
  await closePanels(seat);
  const before = await settled(seat);
  const triangle = await visibleTriangle(seat);
  const target = granularity === "vertex" ? triangle.vertex : granularity === "edge" ? triangle.edge : triangle.centre;
  const chosen = await timed(seat, `pick ${granularity}`, () => clickWorld(seat, target), () => until(`a picked ${granularity}`, async () => {
    const now = await selection(seat);
    return (granularity === "object" ? now.selectedIds.length > 0 : now.componentIds.length > 0) && now;
  })).catch(async error => {
    seat.notes.push(`selection after the click: ${await seat.page.locator(MODEL).first().getAttribute("data-selection-json")}`);
    throw error;
  });
  if (granularity === "face" && triangle.face !== undefined) assert(chosen.componentIds.includes(triangle.face), `picked ${chosen.componentIds}, aimed at face ${triangle.face}`);
  await repainted(seat, before, granularity === "vertex" ? 10 : 30);
  await shot(seat, `pick-${granularity}`);
};

async function pickObject(seat: Seat) {
  await engagement(seat, "select-mesh");
  await closePanels(seat);
  await clickWorld(seat, (await visibleTriangle(seat)).centre);
  return until("a selected object with a gumball", async () => {
    const now = await selection(seat);
    return now.gumballActive && now.gumballTarget && now;
  });
}

const gumballMove: Journey = async seat => {
  await boot(seat);
  await importCube(seat);
  await utility(seat, "move");
  const chosen = await pickObject(seat);
  const before = await settled(seat);
  const state = await scene(seat);
  const pivot = chosen.gumballTarget!;
  const scale = length(sub((await camera(seat)).position, pivot)) / 8;
  const { from, axis } = await grip(seat, "move");
  const to = { x: from.x + axis.x * 1.8, y: from.y + axis.y * 1.8 };
  const moved = async () => {
    const next = bounds(await scene(seat));
    return next.centre[0] - bounds(state).centre[0] > 0.2 * scale && next;
  };
  const after = await timed(seat, "gumball drag", async () => {
    await seat.page.mouse.move(from.x, from.y);
    await seat.page.mouse.down();
    await seat.page.mouse.move(to.x, to.y, { steps: 20 });
    await seat.page.mouse.up();
  }, () => until("the object to move along +X", moved));
  assert(Math.abs(after.centre[1] - bounds(state).centre[1]) < 1e-3 && Math.abs(after.centre[2] - bounds(state).centre[2]) < 1e-3, "the X handle moved another axis");
  await repainted(seat, before);
  await shot(seat, "gumball-move");
};

const extrude: Journey = async seat => {
  await boot(seat);
  await importCube(seat);
  await engagement(seat, "select-face");
  await closePanels(seat);
  await clickWorld(seat, (await visibleTriangle(seat)).centre);
  await until("a picked face", async () => (await selection(seat)).componentIds.length > 0);
  const before = await settled(seat);
  const triangles = triangleCount(await scene(seat));
  await timed(seat, "extrude", () => seat.page.keyboard.press("e"), () => until("side faces", async () => triangleCount(await scene(seat)) > triangles));
  await repainted(seat, before);
  await shot(seat, "extrude");
};

const undoRedo: Journey = async seat => {
  await boot(seat);
  await settled(seat);
  const objects = (await scene(seat)).instances.length;
  await addPrimitiveFromCatalogue(seat, "box");
  await settled(seat);
  const mod = process.platform === "darwin" ? "Meta" : "Control";
  await seat.page.locator(MODEL).first().focus();
  await timed(seat, "undo", () => seat.page.keyboard.press(`${mod}+z`), () => until("the undone object count", async () => (await scene(seat)).instances.length === objects));
  await settled(seat);
  await shot(seat, "undo");
  await timed(seat, "redo", () => seat.page.keyboard.press(`${mod}+Shift+z`), () => until("the redone object count", async () => (await scene(seat)).instances.length === objects + 1));
  await shot(seat, "redo");
};

const paintStroke: Journey = async seat => {
  await boot(seat);
  await press(seat, '[id="playground.navbar.modes.paint"]');
  await closePanels(seat);
  await rendered(seat);
  await tool(seat, "brush");
  const before = await settled(seat);
  const paint = textures(await scene(seat));
  const triangle = await visibleTriangle(seat);
  const towards = (corner: Vector) => add(triangle.centre, times(sub(corner, triangle.centre), 0.6));
  const from = await project(seat, towards(triangle.corners[0]));
  const to = await project(seat, towards(triangle.corners[1]));
  await timed(seat, "paint stroke", async () => {
    await seat.page.mouse.move(from.x, from.y);
    await seat.page.mouse.down();
    await seat.page.mouse.move(to.x, to.y, { steps: 20 });
    await seat.page.mouse.up();
  }, () => until("a changed paint texture", async () => textures(await scene(seat)) !== paint));
  await repainted(seat, before, 30);
  await shot(seat, "paint-stroke");
};

const fill: Journey = async seat => {
  await boot(seat);
  const before = await settled(seat);
  const paint = textures(await scene(seat));
  await timed(seat, "fill", () => paintFill(seat), () => until("a changed paint texture", async () => textures(await scene(seat)) !== paint));
  await repainted(seat, before);
  await shot(seat, "fill");
};

const uvWindow: Journey = async seat => {
  await boot(seat);
  await timed(seat, "open paint mode", () => press(seat, '[id="playground.navbar.modes.paint"]'), () => seat.page.locator(`${UV} canvas`).first().waitFor({ timeout: 60_000 }));
  await closePanels(seat);
  await rendered(seat, UV, 200);
  await rendered(seat, MODEL);
  const model = await settled(seat);
  const uv = await settled(seat, UV);
  await timed(seat, "fill in paint mode", () => paintFill(seat), () => repainted(seat, model));
  seat.notes.push(`UV pixels changed by fill: ${(await pixels(seat, await grab(seat, UV), uv)).changed}`);
  await shot(seat, "uv-window");
};

/** 📥️ Picks the reference cube through the host file picker and waits until it is the whole document. */
async function importCube(seat: Seat) {
  const before = await settled(seat);
  seat.picker = { name: "cube.obj", bytes: cubeObj() };
  await timed(seat, "import obj", () => command(seat, "loadMeshRequest", { mode: "replace" }), () => until("the imported cube", async () => {
    const state = await scene(seat);
    return state.instances.length === 1 && triangleCount(state) === 12 && bounds(state).size.every(side => Math.abs(side - 2) < 1e-4);
  }));
  await closePanels(seat);
  await repainted(seat, before);
  await rendered(seat, MODEL, 200);
}

const importMesh: Journey = async seat => {
  await boot(seat);
  await importCube(seat);
  await shot(seat, "import");
};

const exportMesh = (format: "obj" | "ply" | "stl"): Journey => async seat => {
  await boot(seat);
  await importCube(seat);
  await shot(seat, `export-${format}`);
  const file = join(seat.out, `export.${format}`);
  const expect = join(seat.out, "export-expect.json");
  writeFileSync(expect, JSON.stringify({ corners: CUBE, area: 24, tolerance: 0.0001 }));
  const waiting = seat.page.waitForEvent("download", { timeout: 90_000 });
  waiting.catch(() => undefined);
  const download = await timed(seat, `export ${format}`, () => command(seat, "exportMesh", { format }), () => waiting);
  assert(download.suggestedFilename().endsWith(`.${format}`), `download is named ${download.suggestedFilename()}`);
  await download.saveAs(file);
  const { verifyExport } = await import("./download-geometry-oracle.mjs");
  seat.notes.push(JSON.stringify(verifyExport({ file, format, expect })));
};

const reload: Journey = async seat => {
  await boot(seat);
  const initial = await settled(seat);
  await addPrimitiveFromCatalogue(seat, "box");
  await paintFill(seat);
  await repainted(seat, initial);
  await settled(seat);
  await sleep(3_000);
  const state = await scene(seat);
  await shot(seat, "reload-before");
  seat.latencies.push({ name: "reload", ms: await boot(seat, () => seat.page.reload({ waitUntil: "commit" })) });
  const next = await scene(seat);
  await shot(seat, "reload-after");
  assert.equal(next.instances.length, state.instances.length, "object count after reload");
  assert.equal(triangleCount(next), triangleCount(state), "triangle count after reload");
  assert.equal(textures(next), textures(state), "paint after reload");
};

export const kit = { grip, VIEWER, args, option, get url() { return url; }, timeoutMs, ticket, root, generated, osDev, matrix, APP, MODEL, UV, OVERLAYS, PRIMITIVES, CUBE, CUBE_QUADS, cubeObj, sleep, add, sub, times, dot, cross, length, unit, until, timed, press, closePanels, command, paintFill, engagement, utility, tool, scene, selection, camera, toWorld, worldPoints, triangleCount, textures, bounds, project, visibleTriangle, clickWorld, grab, pixels, settled, rendered, repainted, shot, boot, addPrimitiveFromCatalogue, addPrimitive, pick, pickObject, gumballMove, extrude, undoRedo, paintStroke, fill, uvWindow, importCube, importMesh, exportMesh, reload };
export type Kit = typeof kit;
export type { Camera, Instance, Journey, Labelled, Lang, Mesh, Scene, Seat, Selection, Vector };

const journeys: Record<string, Journey> = {
  boot: async seat => {
    const context = seat.page.context();
    const completed: Request[] = [];
    const record = (request: Request) => { completed.push(request); };
    context.on("requestfinished", record);
    try {
      await seat.page.addInitScript(() => performance.setResourceTimingBufferSize(2_000));
      seat.latencies.push({ name: "boot to first drawn canvas", ms: await boot(seat) });
    } finally {
      context.off("requestfinished", record);
    }
    const network = await seat.page.evaluate(() => {
      const resources = performance.getEntriesByType("resource") as PerformanceResourceTiming[];
      const navigation = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined;
      const local = resources.filter(resource => new URL(resource.name).origin === location.origin);
      const measured = navigation ? [navigation, ...local] : local;
      const largest = [...measured].sort((a, b) => b.transferSize - a.transferSize).slice(0, 5);
      return {
        navigationResponseMs: navigation ? Math.round(navigation.responseEnd) : null,
        localResourceCount: local.length,
        otherResourceCount: resources.length - local.length,
        transferBytes: measured.reduce((total, entry) => total + entry.transferSize, 0),
        encodedBytes: measured.reduce((total, entry) => total + entry.encodedBodySize, 0),
        decodedBytes: measured.reduce((total, entry) => total + entry.decodedBodySize, 0),
        largestTransfers: largest.map(entry => ({ path: new URL(entry.name).pathname, bytes: entry.transferSize })),
      };
    });
    const origin = new URL(seat.page.url()).origin;
    const served = await Promise.all(completed.filter(request => new URL(request.url()).origin === origin).map(async request => {
      const sizes = await request.sizes().catch(() => undefined);
      return { path: decodeURIComponent(new URL(request.url()).pathname), bodyBytes: sizes?.responseBodySize ?? null };
    }));
    const largestContextResponses = [...served].sort((a, b) => (b.bodyBytes ?? 0) - (a.bodyBytes ?? 0)).slice(0, 10);
    const browserContext = {
      completedLocalRequests: served.length,
      unmeasuredResponses: served.filter(entry => entry.bodyBytes === null).length,
      completedResponseBodyBytes: served.reduce((total, entry) => total + (entry.bodyBytes ?? 0), 0),
      largestResponses: largestContextResponses,
    };
    writeFileSync(join(seat.out, "boot-network.json"), JSON.stringify({ ...network, browserContext }, null, 2) + "\n");
    await shot(seat, "boot");
  },
  ...Object.fromEntries(Object.keys(PRIMITIVES).map(kind => [`add-${kind}`, addPrimitive(kind)])),
  "pick-object": pick("object"),
  "pick-vertex": pick("vertex"),
  "pick-edge": pick("edge"),
  "pick-face": pick("face"),
  "gumball-move": gumballMove,
  extrude,
  "undo-redo": undoRedo,
  "paint-stroke": paintStroke,
  fill,
  "uv-window": uvWindow,
  "export-obj": exportMesh("obj"),
  "export-ply": exportMesh("ply"),
  "export-stl": exportMesh("stl"),
  import: importMesh,
  reload,
};
for (const file of new Bun.Glob("journeys/*.ts").scanSync(ticket)) Object.assign(journeys, (await import(join(ticket, file))).default(kit));


let shared: Browser | undefined;

/** 🌐️ The run's one browser, launched again when the previous one is gone. */
async function browse(): Promise<Browser> {
  if (!shared?.isConnected()) shared = await launchChromium({ args: ["--js-flags=--experimental-wasm-jspi", "--use-angle=swiftshader", "--in-process-gpu"] });
  return shared;
}

const touchViewports = new Map([
  ["phone-touch", { width: 375, height: 812 }],
  ["tablet-touch", { width: 820, height: 1180 }],
  ["touch-drag-vertex", { width: 1200, height: 900 }],
]);

/** 🧪️ One journey in fresh browser contexts; any console error, page error, failed request or HTTP status from 400 fails it. */
async function run(name: string, lang: Lang, out: string): Promise<Result> {
  const result: Result = { name, lang, status: "fail", ms: 0, latencies: [], summary: [], notes: [], errors: [] };
  const record = (error: string) => { if (result.errors.length < 200) result.errors.push(error.slice(0, 2000)); };
  const started = performance.now();
  let seat: Seat | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    await Promise.race([
      (async () => {
        const browser = await browse();
        const viewport = touchViewports.get(name);
        const context = await browser.newContext({
          acceptDownloads: true,
          locale: lang === "de" ? "de-DE" : "en-US",
          ...(viewport ? { viewport, hasTouch: true, isMobile: true, deviceScaleFactor: 2 } : { viewport: { width: 1600, height: 1000 } }),
        });
        const scratch = await (await browser.newContext()).newPage();
        const page = await context.newPage();
        const live: Seat = (seat = { page, lang, out, scratch, latencies: result.latencies, notes: result.notes, picker: null, expected: [], fatal: null });
        running = live;
        page.on("console", message => {
          const text = message.text();
          if (text.includes("plugin.actor-instance-lost")) live.fatal ??= text.slice(0, 300);
          if (/input #\d+ \S+ refused/u.test(text)) { if (!live.expected.some(pattern => pattern.test(text))) record(`refused: ${text}`); }
          else if (message.type() === "error") record(`console: ${text}`);
        });
        page.on("pageerror", error => record(`pageerror: ${error.stack ?? error.message}`));
        page.on("crash", () => record("page crashed"));
        page.on("requestfailed", request => record(`requestfailed: ${request.url()} ${request.failure()?.errorText}`));
        page.on("response", response => { if (response.status() >= 400) record(`http ${response.status()}: ${response.url()}`); });
        page.on("filechooser", chooser => {
          const file = live.picker;
          live.picker = null;
          void chooser.setFiles(file ? [{ name: file.name, mimeType: "application/octet-stream", buffer: file.bytes }] : []);
        });
        await journeys[name]!(live);
        const restarted = await page.locator("body").innerText().then(text => CRASH.test(text)).catch(() => false);
        if (restarted || live.fatal) record(`guest crash: ${live.fatal ?? "the restart notice is shown"}`);
        await page.screenshot({ path: join(out, `${name}-end.png`) });
      })(),
      new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error(`journey exceeded ${timeoutMs} ms`)), timeoutMs); }),
    ]);
    result.status = result.errors.length ? "fail" : "pass";
  } catch (error) {
    if (seat?.fatal) result.errors.unshift(`guest crash: ${seat.fatal}`);
    record(`journey: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}`);
    if (seat) await seat.page.screenshot({ path: join(out, `${name}-failed.png`), timeout: 10_000 }).catch(() => undefined);
  } finally {
    clearTimeout(timer);
    for (const context of shared?.contexts() ?? []) await context.close().catch(() => undefined);
    if (result.errors.some(error => error.includes("journey exceeded") || error.includes("guest crash") || error.includes("page crashed"))) await shared?.close().catch(() => undefined);
  }
  result.ms = Math.round(performance.now() - started);
  result.summary = [...Map.groupBy(result.latencies, entry => entry.name)].map(([label, entries]) => {
    const sorted = entries.map(entry => entry.ms).sort((left, right) => left - right);
    return { name: label, count: sorted.length, median: sorted[sorted.length >> 1]!, max: sorted.at(-1)! };
  });
  return result;
}

if (args.includes("--list")) {
  console.log(Object.keys(journeys).join("\n"));
  process.exit(0);
}
const wanted = option("lang");
assert(wanted === undefined || wanted === "en" || wanted === "de", "--lang is en or de");
const picked = args.flatMap(arg => (arg.startsWith("--only=") ? arg.slice(7).split(",") : arg.startsWith("--") ? [] : [arg])).filter(Boolean);
const names = picked.length ? picked : Object.keys(journeys);
for (const name of names) assert(journeys[name], `unknown journey ${name}; see --list`);
process.chdir(root);
process.env.TMPDIR = process.env.TEMP = process.env.TMP = join(generated, "t");
mkdirSync(process.env.TMPDIR, { recursive: true });
let failed = 0;
const lang = (wanted ?? "en") as Lang;
const out = join(generated, lang);
mkdirSync(out, { recursive: true });
const file = join(out, "results.json");
const results = new Map<string, Result>(existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as Result[]).map(entry => [entry.name, entry]) : []);
const done: Result[] = [];
const siteReceiptFile = join(out, "site-receipt.sha256");
assert(site !== undefined || !existsSync(siteReceiptFile), "this run ID belongs to an exact site candidate");
if (site !== undefined) {
  const receipt = createHash("sha256").update(readFileSync(join(site, ".semio-site.json"))).digest("hex") + "\n";
  if (existsSync(siteReceiptFile)) {
    assert.equal(readFileSync(siteReceiptFile, "utf8"), receipt, "choose a new run ID for a different site receipt");
  } else {
    assert(results.size === 0, "choose a new run ID for the site candidate");
    writeFileSync(siteReceiptFile, receipt, { flag: "wx" });
  }
}
const localServer = site === undefined ? undefined : startLowpolyStatic(site, 0);
if (localServer) url = localServer.url.href;
try {
  for (const name of names) {
    const result = await run(name, lang, out);
    done.push(result);
    results.set(name, result);
    if (result.status === "fail") failed += 1;
    writeFileSync(file, JSON.stringify([...results.values()], null, 2) + "\n");
    console.log(`[${lang}] ${result.status.toUpperCase()} ${name} ${result.ms} ms${result.errors.length ? ` :: ${result.errors[0]!.split("\n")[0]!.slice(0, 240)}` : ""}`);
    for (const entry of result.summary) console.log(`    ${entry.name}: median ${entry.median} ms, max ${entry.max} ms, n=${entry.count}`);
  }
} finally {
  await shared?.close().catch(() => undefined);
  localServer?.stop(true);
}
console.log(`[${lang}] ${done.length - failed} passed, ${failed} failed: ${file}`);
process.exit(failed ? 1 : 0);
