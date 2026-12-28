/** 🛠️ Modeling and viewport journeys: modal operations, typed values, snapping, axis lock, views, keyboard-only use, German UI.
 * @see ./modeling.md */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Journey, Kit, Lang, Scene, Seat, Vector } from "../lowpoly-journeys.ts";

type Pair = Record<Lang, string>;
type View = { position: Vector; target: Vector; up: Vector | null; fov: number | null; projection: "perspective" | "orthographic" | null };
type Published = { selectedIds: string[]; componentIds: number[]; componentSelectionIds?: string[]; selectionMode: string | null; shading: string | null; showEdges: boolean | null; gumballConfig: Record<string, unknown> | null };
type Base = { boot: string; base: string };

export default (kit: Kit): Record<string, Journey> => {
  const { MODEL, until, sleep, add, sub, cross, length, unit } = kit;
  const editor = join(kit.root, "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any");
  const host = join(kit.root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
  const source = (path: string) => readFileSync(path, "utf8");
  const pairs = (path: string, pattern: RegExp) => new Map([...source(path).matchAll(pattern)].map(match => [match[1]!, { en: match[2]!, de: match[3]! }]));
  const labels = pairs(join(editor, "✏️editor/🗣️terminology/🦀️.rs"), /^\s*(\w+): native_en "([^"]*)", native_de "([^"]*)"/gmu);
  const faults = pairs(join(editor, "🧬️schema/⚠️faults/🦀️.rs"), /(\w+) => "lowpoly\.[^"]+", "([^"]*)", "([^"]*)";/gu);
  const readoutRow = (lang: Lang) => new Map([...(source(join(host, "🔐️gumball-lock/🟦️.ts")).match(new RegExp(`^ {2}${lang}: \\{ (numbers: .*) \\},$`, "mu"))?.[1] ?? "").matchAll(/(\w+): "([^"]*)"/gu)].map(match => [match[1]!, match[2]!]));
  const readoutRows = { en: readoutRow("en"), de: readoutRow("de") };
  const readoutWords = new Map([...readoutRows.en].map(([key, en]) => [key, { en, de: readoutRows.de.get(key)! }]));
  const resolve = (table: Map<string, Pair>, key: string, lang: Lang) => {
    const pair = table.get(key);
    assert(pair, `no authored label ${key}`);
    return pair[lang];
  };
  const label = (seat: Seat, key: string) => resolve(labels, key, seat.lang);
  const chipText = (text: string) => text.replace(/[^\p{L}\p{N}]+/gu, " ").trim().split(/\s+/u).flatMap(word => word.split(/(?=\p{Lu})/u)).map(word => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase()).join("");

  const mod = process.platform === "darwin" ? "Meta" : "Control";
  const surface = (seat: Seat) => seat.page.locator(MODEL).first();
  const published = async (seat: Seat) => (await kit.selection(seat)) as unknown as Published;
  const view = async (seat: Seat) => (await kit.camera(seat)) as unknown as View;
  const line = (seat: Seat) => seat.page.locator('[data-slot="window"][data-active="true"] [data-slot="search"] [data-slot="input"]').first();
  const near = (actual: number, expected: number, tolerance: number, what: string) => assert(Math.abs(actual - expected) <= tolerance, `${what}: ${actual}, expected ${expected}`);
  const nearVector = (actual: Vector, expected: Vector, tolerance: number, what: string) => assert(length(sub(actual, expected)) <= tolerance, `${what}: ${actual.join(",")}, expected ${expected.join(",")}`);

  const points = (state: Scene) => state.instances.flatMap(instance => kit.worldPoints(instance, state.meshes.get(instance.meshId)?.positions ?? []));
  const signature = (state: Scene) => JSON.stringify([kit.triangleCount(state), [...new Set(points(state).map(point => point.map(value => Math.round(value * 1000) / 1000 + 0).join(",")))].sort()]);
  const area = (state: Scene) => state.instances.reduce((total, instance) => {
    const mesh = state.meshes.get(instance.meshId);
    if (!mesh) return total;
    const world = kit.worldPoints(instance, mesh.positions);
    let sum = 0;
    for (let at = 0; at < mesh.indices.length; at += 3) {
      const [a, b, c] = [world[mesh.indices[at]!]!, world[mesh.indices[at + 1]!]!, world[mesh.indices[at + 2]!]!];
      sum += length(cross(sub(b, a), sub(c, a))) / 2;
    }
    return total + sum;
  }, 0);
  const model = (seat: Seat, what: string, probe: (state: Scene) => boolean) => until(what, async () => {
    const state = await kit.scene(seat);
    return probe(state) && state;
  }, 30_000);
  const shows = (seat: Seat, expected: string, what: string) => model(seat, what, state => signature(state) === expected);

  async function key(seat: Seat, chord: string) {
    await surface(seat).focus();
    await seat.page.keyboard.press(chord);
  }

  async function cube(seat: Seat): Promise<Base> {
    await kit.boot(seat);
    const boot = signature(await kit.scene(seat));
    const before = await kit.settled(seat);
    seat.picker = { name: "cube.obj", bytes: kit.cubeObj() };
    await kit.command(seat, "loadMeshRequest", { mode: "replace" });
    const state = await model(seat, "the reference cube alone", next => next.instances.length === 1 && kit.triangleCount(next) === 12 && kit.bounds(next).size.every(side => Math.abs(side - 2) < 1e-4));
    await kit.closePanels(seat);
    await kit.repainted(seat, before);
    await kit.settled(seat);
    return { boot, base: signature(state) };
  }

  async function history(seat: Seat, before: string, after: string) {
    let shown = await kit.settled(seat);
    await key(seat, `${mod}+z`);
    await shows(seat, before, "the model before the edit after undo");
    await kit.repainted(seat, shown, 30);
    shown = await kit.settled(seat);
    await key(seat, `${mod}+Shift+z`);
    await shows(seat, after, "the edited model after redo");
    await kit.repainted(seat, shown, 30);
  }

  async function granularity(seat: Seat, id: "mesh" | "vertex" | "edge" | "face") {
    await kit.engagement(seat, `select-${id}`);
    await kit.closePanels(seat);
    await until(`${id} granularity`, async () => (await published(seat)).selectionMode === id);
  }

  async function pickComponent(seat: Seat, kind: "vertex" | "edge" | "face") {
    await granularity(seat, kind);
    await kit.settled(seat);
    const triangle = await kit.visibleTriangle(seat);
    await kit.clickWorld(seat, kind === "face" ? triangle.centre : kind === "edge" ? triangle.edge : triangle.vertex);
    return (await until(`one picked ${kind}`, async () => {
      const now = await published(seat);
      return now.componentIds.length === 1 && now;
    })).componentIds;
  }

  async function selectAll(seat: Seat) {
    await key(seat, `${mod}+a`);
    await until("everything selected", async () => {
      const now = await published(seat);
      return now.selectionMode === "mesh" ? now.selectedIds.length > 0 : now.componentIds.length > 0;
    });
  }

  async function typeValue(seat: Seat, text: string) {
    await surface(seat).focus();
    await seat.page.keyboard.press(text[0]!);
    await until("the typed line to open", async () => (await line(seat).inputValue()) === text[0]);
    await line(seat).pressSequentially(text.slice(1));
    await until(`the typed line to hold ${text}`, async () => (await line(seat).inputValue()) === text);
    await seat.page.keyboard.press("Enter");
    await until("the typed line to be taken", async () => (await line(seat).inputValue()) === "");
  }

  async function typeCommand(seat: Seat, text: string) {
    await surface(seat).focus();
    await seat.page.keyboard.press("0");
    await until("the typed line to open", async () => (await line(seat).inputValue()) === "0");
    await line(seat).fill(text);
    await line(seat).press("Enter");
  }

  async function status(seat: Seat, expected: string) {
    await kit.matrix.unfoldActionsRail(seat.page);
    await until(`status "${expected}"`, async () => (await seat.page.locator('[data-slot="engagement-status-item"]').allInnerTexts()).some(text => text.includes(expected)), 20_000);
  }

  const readout = (seat: Seat) => seat.page.locator('[data-slot="gumball-readout"]').first().innerText();

  const closed = (seat: Seat) => until("the operation to close", async () => (await seat.page.locator('[data-slot="engagement-control"][data-control-kind="slider"]').count()) === 0);

  async function open(seat: Seat, chord: string, base: string) {
    const shown = await kit.settled(seat);
    await key(seat, chord);
    const state = await model(seat, `a live preview after ${chord}`, next => signature(next) !== base);
    await kit.repainted(seat, shown, 30);
    return state;
  }

  async function reselect(seat: Seat, kind: "vertex" | "edge" | "face") {
    await key(seat, "Alt+a");
    await until("an empty selection", async () => (await published(seat)).componentIds.length === 0);
    return pickComponent(seat, kind);
  }

  async function cancel(seat: Seat, run: Base, selected: number[], kind: "edge" | "face") {
    await key(seat, "Escape");
    await shows(seat, run.base, "the untouched model after Escape");
    await until("the selection to survive Escape", async () => JSON.stringify((await published(seat)).componentIds) === JSON.stringify(selected));
    await history(seat, run.boot, run.base);
    await reselect(seat, kind);
  }

  async function confirm(seat: Seat, run: Pick<Base, "base">) {
    const preview = signature(await kit.scene(seat));
    assert.notEqual(preview, run.base, "nothing to confirm");
    await key(seat, "Enter");
    await closed(seat);
    await shows(seat, preview, "the confirmed preview");
    await history(seat, run.base, preview);
  }

  const extrude: Journey = async seat => {
    const run = await cube(seat);
    const face = await pickComponent(seat, "face");
    const first = await open(seat, "e", run.base);
    assert.equal(kit.triangleCount(first), 20, "one extruded quad has ten faces");
    near(area(first), 24 + 8 * 0.25, 0.01, "area at the default distance");
    await status(seat, `${label(seat, "extrude")} · 0.25`);
    await cancel(seat, run, face, "face");
    await open(seat, "e", run.base);
    await key(seat, "]");
    await model(seat, "one step further", state => Math.abs(area(state) - (24 + 8 * 0.3)) < 0.01);
    await kit.shot(seat, "modal-extrude-preview");
    await confirm(seat, run);
  };

  const inset: Journey = async seat => {
    const run = await cube(seat);
    const face = await pickComponent(seat, "face");
    const first = await open(seat, "i", run.base);
    assert.equal(kit.triangleCount(first), 20, "one inset quad has ten faces");
    near(area(first), 24, 0.01, "an inset keeps the surface area");
    await cancel(seat, run, face, "face");
    const again = await open(seat, "i", run.base);
    await typeValue(seat, "0.3");
    const typed = await model(seat, "the typed inset", state => signature(state) !== signature(again) && kit.triangleCount(state) === 20);
    near(area(typed), 24, 0.01, "an inset keeps the surface area");
    await confirm(seat, run);
  };

  const bevel: Journey = async seat => {
    const run = await cube(seat);
    const edge = await pickComponent(seat, "edge");
    const first = await open(seat, "b", run.base);
    assert.equal(kit.triangleCount(first), 16, "one bevelled edge");
    assert(area(first) < 24, "a bevel removes surface");
    await cancel(seat, run, edge, "edge");
    const again = await open(seat, "b", run.base);
    await typeValue(seat, "0.4");
    await model(seat, "a wider bevel", state => area(state) < area(again) - 0.1);
    await confirm(seat, run);
  };

  const subdivide: Journey = async seat => {
    const run = await cube(seat);
    const face = await pickComponent(seat, "face");
    const first = await open(seat, "u", run.base);
    assert(kit.triangleCount(first) > 12, "no new triangles");
    near(area(first), 24, 0.01, "midpoint subdivision keeps the surface area");
    await cancel(seat, run, face, "face");
    await open(seat, "u", run.base);
    await typeValue(seat, "2");
    await model(seat, "two levels", state => kit.triangleCount(state) > kit.triangleCount(first) && Math.abs(area(state) - 24) < 0.01);
    await confirm(seat, run);
  };

  const loopCut: Journey = async seat => {
    const run = await cube(seat);
    const edge = await pickComponent(seat, "edge");
    const segments = async (count: number) => until(`${count} preview segments`, async () => JSON.parse((await surface(seat).getAttribute("data-engagement-preview-json")) ?? "[]").length === count);
    let shown = await kit.settled(seat);
    await key(seat, "c");
    await segments(4);
    await kit.repainted(seat, shown, 30);
    assert.equal(signature(await kit.scene(seat)), run.base, "a loop cut preview must keep the base mesh pickable");
    await key(seat, "Escape");
    await segments(0);
    assert.deepEqual((await published(seat)).componentIds, edge, "the selection survives Escape");
    await history(seat, run.boot, run.base);
    await reselect(seat, "edge");
    shown = await kit.settled(seat);
    await key(seat, "c");
    await segments(4);
    await typeValue(seat, "2");
    await segments(12);
    await kit.repainted(seat, shown, 30);
    await key(seat, "Enter");
    const cut = await model(seat, "two cuts around the cube", state => kit.triangleCount(state) === 28);
    near(area(cut), 24, 0.01, "a loop cut keeps the surface area");
    await history(seat, run.base, signature(cut));
  };

  const mirror: Journey = async seat => {
    const run = await cube(seat);
    await granularity(seat, "vertex");
    await selectAll(seat);
    await typeCommand(seat, "move x 0.5");
    const moved = await model(seat, "vertices moved by half", state => Math.abs(kit.bounds(state).centre[0] - 0.5) < 1e-3);
    const shifted = { boot: run.base, base: signature(moved) };
    const first = await open(seat, "m", shifted.base);
    near(kit.bounds(first).centre[0], 0, 1e-3, "a mirrored model is symmetric about x = 0");
    await key(seat, "Escape");
    await shows(seat, shifted.base, "the untouched model after Escape");
    await open(seat, "m", shifted.base);
    await confirm(seat, shifted);
  };

  const cancelExtrudeDrag: Journey = async seat => {
    const run = await cube(seat);
    await pickComponent(seat, "face");
    const openValue = signature(await open(seat, "e", run.base));
    const box = await seat.page.locator(`${MODEL} canvas`).first().boundingBox();
    assert(box, "the modeling canvas is visible");
    const start = { x: box.x + box.width * 0.3, y: box.y + box.height * 0.65 };
    const session = await seat.page.context().newCDPSession(seat.page);
    try {
      await session.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 1 });
      await session.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ ...start, id: 1 }] });
      for (const offset of [15, 40, 80]) {
        await session.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: start.x + offset, y: start.y, id: 1 }] });
      }
      await model(seat, "the preview to follow the held touch", state => signature(state) !== openValue && signature(state) !== run.base);
      await session.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
      await shows(seat, openValue, "the preview at its value before the interrupted drag");
      assert(await seat.page.locator('[data-slot="engagement-control"][data-control-kind="slider"]').count() > 0, "pointer cancellation keeps the operation open");
    } finally {
      await session.send("Emulation.setTouchEmulationEnabled", { enabled: false }).catch(() => undefined);
      await session.detach();
    }
    await key(seat, "Enter");
    await closed(seat);
    await shows(seat, openValue, "the explicitly confirmed operation");
    await history(seat, run.base, openValue);
  };

  const extrudeDrag: Journey = async seat => {
    const run = await cube(seat);
    await pickComponent(seat, "face");
    await open(seat, "e", run.base);
    const box = (await seat.page.locator(`${MODEL} canvas`).first().boundingBox())!;
    const from = { x: box.x + box.width * 0.3, y: box.y + box.height * 0.65 };
    await seat.page.mouse.move(from.x, from.y);
    await seat.page.mouse.down();
    await seat.page.mouse.move(from.x + 40, from.y, { steps: 10 });
    const early = area(await model(seat, "a preview following the held pointer", state => area(state) > 26.2));
    await seat.page.mouse.move(from.x + 120, from.y, { steps: 10 });
    await model(seat, "a preview growing with the pointer", state => area(state) > early + 1);
    await seat.page.mouse.up();
    let previous = "";
    const late = await until("the preview to come to rest after the release", async () => {
      await sleep(500);
      const state = await kit.scene(seat), now = signature(state), rest = now === previous;
      previous = now;
      return rest && state;
    }, 30_000);
    assert(area(late) > early + 1, "releasing a drag lost its value");
    await sleep(1_000);
    assert.equal(signature(await kit.scene(seat)), signature(late), "releasing a drag keeps the operation open at its value");
    await seat.page.mouse.click(from.x + 120, from.y);
    await closed(seat);
    await shows(seat, signature(late), "the confirmed drag");
    await history(seat, run.base, signature(late));
  };

  const typedOperation: Journey = async seat => {
    const run = await cube(seat);
    await pickComponent(seat, "face");
    const canvas = seat.page.locator(`${MODEL} canvas`).first();
    await canvas.evaluate(element => element.setAttribute("data-first-canvas", ""));
    await open(seat, "e", run.base);
    await typeValue(seat, "0.5");
    await model(seat, "distance 0.5", state => Math.abs(area(state) - 28) < 0.01);
    await status(seat, `${label(seat, "extrude")} · 0.5`);
    await until("the slider at 0.5", async () => (await seat.page.locator('[data-slot="engagement-control"] [role="slider"]').first().getAttribute("aria-valuenow")) === "0.5");
    await typeValue(seat, "1,5");
    await model(seat, "distance with a decimal comma", state => Math.abs(area(state) - 36) < 0.01);
    await typeValue(seat, "-0.5");
    await model(seat, "a negative distance", state => Math.abs(area(state) - 28) < 0.01 && kit.bounds(state).size.every(side => Math.abs(side - 2) < 1e-3));
    await confirm(seat, run);
    assert(await canvas.evaluate(element => element.hasAttribute("data-first-canvas")), "the 3D canvas was replaced while an operation ran");
  };

  const typedTransforms: Journey = async seat => {
    const run = await cube(seat);
    await selectAll(seat);
    let previous = run.base;
    const steps: [string, (state: Scene) => boolean][] = [
      ["move x 0.5", state => Math.abs(kit.bounds(state).centre[0] - 0.5) < 1e-3],
      ["scale x 2", state => Math.abs(kit.bounds(state).size[0] - 4) < 1e-3 && Math.abs(kit.bounds(state).size[1] - 2) < 1e-3],
      ["rotate z 90", state => Math.abs(kit.bounds(state).size[0] - 2) < 1e-3 && Math.abs(kit.bounds(state).size[1] - 4) < 1e-3],
    ];
    for (const [text, expected] of steps) {
      const shown = await kit.settled(seat);
      await typeCommand(seat, text);
      const next = signature(await model(seat, text, expected));
      await kit.repainted(seat, shown, 30);
      await history(seat, previous, next);
      previous = next;
    }
  };

  const snapOperation: Journey = async seat => {
    await cube(seat);
    await granularity(seat, "vertex");
    await selectAll(seat);
    const selected = (await published(seat)).componentIds;
    await typeCommand(seat, "move x 0.1");
    const off = await model(seat, "vertices off the grid", state => Math.abs(kit.bounds(state).low[0] + 0.9) < 1e-3);
    const first = await open(seat, "Shift+g", signature(off));
    nearVector([kit.bounds(first).low[0], kit.bounds(first).high[0], 0], [-1, 1, 0], 1e-3, "snapped to 0.25");
    await key(seat, "Escape");
    await shows(seat, signature(off), "the untouched model after Escape");
    assert.deepEqual((await published(seat)).componentIds, selected, "the selection survives Escape");
    await open(seat, "Shift+g", signature(off));
    await typeValue(seat, "0.3");
    await model(seat, "snapped to 0.3", state => Math.abs(kit.bounds(state).low[0] + 0.9) < 1e-3 && Math.abs(kit.bounds(state).high[0] - 1.2) < 1e-3);
    await confirm(seat, { base: signature(off) });
  };

  async function gumball(seat: Seat) {
    const run = await cube(seat);
    await kit.utility(seat, "move");
    await granularity(seat, "mesh");
    const chosen = await kit.pickObject(seat);
    await kit.settled(seat);
    assert(chosen.gumballTarget, "the cube has no gumball");
    const grabHandle = async () => {
      const { from, axis } = await kit.grip(seat, "move");
      const to = { x: from.x + axis.x * 1.5, y: from.y + axis.y * 1.5 };
      await seat.page.mouse.down();
      await seat.page.mouse.move(to.x, to.y, { steps: 20 });
    };
    const centre = kit.bounds(await kit.scene(seat)).centre;
    return { run, grabHandle, centre };
  }

  const gridSteps = (delta: Vector, what: string) => assert(delta.every(value => Math.abs(value / 0.25 - Math.round(value / 0.25)) < 4e-3), `${what} left the 0.25 grid: ${delta.join(",")}`);

  const snapGumball: Journey = async seat => {
    const { run, grabHandle, centre } = await gumball(seat);
    await key(seat, "Shift+s");
    await until("grid snapping on", async () => (await published(seat)).gumballConfig?.translationSnap === 0.25);
    const shown = await kit.settled(seat);
    await grabHandle();
    await seat.page.mouse.up();
    const moved = await model(seat, "a snapped move", state => kit.bounds(state).centre[0] > centre[0] + 0.2);
    gridSteps(sub(kit.bounds(moved).centre, centre), "the snapped drag");
    await kit.repainted(seat, shown, 30);
    await history(seat, run.base, signature(moved));
    await key(seat, "Shift+s");
    await until("grid snapping off", async () => (await published(seat)).gumballConfig?.translationSnap === undefined);
  };

  const snapShift: Journey = async seat => {
    const { run, grabHandle, centre } = await gumball(seat);
    await grabHandle();
    await seat.page.keyboard.down("Shift");
    await seat.page.mouse.up();
    await seat.page.keyboard.up("Shift");
    const moved = await model(seat, "a Shift-snapped move", state => kit.bounds(state).centre[0] > centre[0] + 0.2);
    gridSteps(sub(kit.bounds(moved).centre, centre), "the Shift drag");
    await history(seat, run.base, signature(moved));
  };

  const axisLock: Journey = async seat => {
    const { run, grabHandle, centre } = await gumball(seat);
    const word = (name: string) => resolve(readoutWords, name, seat.lang);
    const value = seat.lang === "de" ? "1,5" : "1.5";
    const expected = `${word("translate")} ${word("along")} Y: ${value}`;
    const drive = async () => {
      await grabHandle();
      for (const press of ["y", "1", ".", "5"]) await seat.page.keyboard.press(press);
      await until(`readout "${expected}"`, async () => (await readout(seat)) === expected, 10_000);
    };
    await drive();
    await seat.page.keyboard.press("Escape");
    await seat.page.mouse.up();
    await shows(seat, run.base, "the untouched model after Escape");
    await until("an empty readout", async () => (await readout(seat)) === "");
    await history(seat, run.boot, run.base);
    await key(seat, "Alt+a");
    await kit.pickObject(seat);
    const shown = await kit.settled(seat);
    await drive();
    await seat.page.keyboard.press("Enter");
    await seat.page.mouse.up();
    const moved = await model(seat, "the typed move along Y", state => Math.abs(kit.bounds(state).centre[1] - centre[1] - 1.5) < 1e-3);
    nearVector(sub(kit.bounds(moved).centre, centre), [0, 1.5, 0], 1e-3, "locked move");
    await kit.repainted(seat, shown, 30);
    await history(seat, run.base, signature(moved));
  };

  const transformComponent = (kind: "face" | "edge" | "vertex", mode: "move" | "rotate" | "scale" = "move", input: "typed" | "pointer" | "touch" = "typed", placed: boolean | "local" = false): Journey => async seat => {
    let run = await cube(seat);
    const radians = 32 * Math.PI / 180;
    if (placed === "local") {
      await granularity(seat, "mesh");
      await selectAll(seat);
      const [x, y, z, w] = (await kit.scene(seat)).instances[0]!.rotation;
      const sine = Math.sin(radians / 2), cosine = Math.cos(radians / 2);
      const turn = [cosine * x - sine * y, cosine * y + sine * x, cosine * z + sine * w, cosine * w - sine * z];
      await typeCommand(seat, "rotate z 32");
      const turned = await model(seat, "a cube turned 32° about view Z", state => state.instances.length === 1 &&
        Math.abs(state.instances[0]!.rotation.reduce((dot, part, index) => dot + part * turn[index]!, 0)) > 1 - 1e-6 && signature(state) !== run.base);
      run = { boot: run.base, base: signature(turned) };
      await key(seat, "Alt+a");
    } else if (placed) {
      await granularity(seat, "mesh");
      await selectAll(seat);
      await typeCommand(seat, "scale x 2");
      const first = await model(seat, "a cube placed with twice the X scale", state => Math.abs((state.instances[0]?.scale[0] ?? 0) - 2) < 1e-3);
      await typeCommand(seat, "scale y 3");
      const scaled = await model(seat, "a cube with three distinct instance scale factors", state =>
        state.instances.length === 1 && state.instances[0]!.scale.every((value, index) => Math.abs(value - [2, 3, 1][index]!) < 1e-3),
      );
      run = { boot: signature(first), base: signature(scaled) };
      await key(seat, "Alt+a");
    }
    await kit.utility(seat, mode);
    if (placed === "local") await kit.engagement(seat, "axes-local");
    await granularity(seat, kind);
    await kit.settled(seat);
    const triangle = await kit.visibleTriangle(seat);
    const instance = triangle.instance;
    const before = await kit.scene(seat);
    const mesh = before.meshes.get(instance.meshId)!;
    const world = kit.worldPoints(instance, mesh.positions);
    const same = (left: Vector, right: Vector) => length(sub(left, right)) < 1e-3;
    const distinct = (vectors: Vector[]) => vectors.filter((point, index) => !vectors.slice(0, index).some(other => same(point, other)));
    const faceCorners = mesh.indices.filter((_, index) => mesh.faceIds?.[Math.floor(index / 3)] === triangle.face).map(index => world[index]!);
    const vertexPair = kind === "vertex" && mode !== "move";
    const edgeEnds = [triangle.vertex, sub(kit.times(triangle.edge, 2), triangle.vertex)];
    const selected = kind === "face" ? distinct(faceCorners) : kind === "edge" || vertexPair ? edgeEnds : [triangle.vertex];
    const original = distinct(world);
    assert.equal(original.length, 8, "eight reference cube corners");
    assert.equal(selected.length, vertexPair ? 2 : { face: 4, edge: 2, vertex: 1 }[kind], "reference selection size");
    const vertexId = (point: Vector) => {
      assert(mesh.vertexIds && mesh.vertexIds.length === world.length, "each draw vertex has a topology ID");
      const ids = new Set(mesh.vertexIds.filter((_, index) => same(point, world[index]!)));
      assert.equal(ids.size, 1, "each reference corner identifies one topology vertex");
      return [...ids][0]!;
    };
    let expectedId = triangle.face;
    if (kind === "vertex") expectedId = vertexId(selected[0]!);
    if (kind === "edge") {
      assert(mesh.edgePositions && mesh.edgeIds && mesh.edgeVertexIds, "each edge has its topology ID and endpoints");
      const endpoints = kit.worldPoints(instance, mesh.edgePositions);
      assert.equal(endpoints.length, mesh.edgeIds.length * 2);
      assert.equal(mesh.edgeVertexIds.length, endpoints.length);
      const matching = mesh.edgeIds.flatMap((id, index) => {
        const first = endpoints[index * 2]!, second = endpoints[index * 2 + 1]!;
        if (!selected.every(point => same(point, first) || same(point, second))) return [];
        assert.deepEqual(mesh.edgeVertexIds!.slice(index * 2, index * 2 + 2), [vertexId(first), vertexId(second)]);
        return [id];
      });
      assert.equal(matching.length, 1, "the reference edge identifies one topology edge");
      expectedId = matching[0]!;
    }
    const expectedIds = vertexPair ? selected.map(vertexId) : [expectedId];
    const expectedPivot = kit.times(selected.reduce(add, [0, 0, 0] as Vector), 1 / selected.length);
    const untouched = original.filter(point => !selected.some(other => same(point, other)));
    const basis: [Vector, Vector, Vector] = placed === "local"
      ? [[Math.cos(radians), Math.sin(radians), 0], [-Math.sin(radians), Math.cos(radians), 0], [0, 0, 1]]
      : [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    const spans = basis.map(axis => Math.max(...selected.map(point => kit.dot(point, axis))) - Math.min(...selected.map(point => kit.dot(point, axis))));
    const axisIndex = placed === "local" ? (spans[0]! > 1e-3 ? 0 : 1)
      : mode === "move" ? 1 : spans.indexOf(mode === "scale" ? Math.max(...spans) : Math.min(...spans));
    const axisName = "xyz"[axisIndex]!;
    const gauge = basis[axisIndex]!;
    const value = { move: 0.5, rotate: 35, scale: 1.4 }[mode];
    const expectedPoint = (point: Vector, pivot: Vector): Vector => {
      if (mode === "move") return add(point, kit.times(gauge, value));
      const offset = sub(point, pivot);
      if (mode === "scale") return add(point, kit.times(gauge, (value - 1) * kit.dot(offset, gauge)));
      const radians = value * Math.PI / 180;
      return add(pivot, add(kit.times(offset, Math.cos(radians)), add(kit.times(cross(gauge, offset), Math.sin(radians)),
        kit.times(gauge, kit.dot(gauge, offset) * (1 - Math.cos(radians))))));
    };
    const pick = async () => {
      const point = { face: triangle.centre, edge: triangle.edge, vertex: triangle.vertex }[kind];
      if (input === "touch") {
        const at = await kit.project(seat, point);
        await seat.page.touchscreen.tap(at.x, at.y);
      } else await kit.clickWorld(seat, point);
      if (vertexPair) {
        await until("one reference vertex before adding its neighbour", async () =>
          (await kit.selection(seat)).componentIds.includes(expectedIds[0]!));
        await seat.page.keyboard.down("Shift");
        try { await kit.clickWorld(seat, selected[1]!); }
        finally { await seat.page.keyboard.up("Shift"); }
      }
      const choice = await until(`${expectedIds.length} ${kind} selection with a gumball`, async () => {
        const state = await kit.selection(seat);
        return state.componentIds.length === expectedIds.length && state.gumballTarget && state;
      });
      assert.deepEqual(new Set(choice.componentIds), new Set(expectedIds), `picked the reference ${kind} selection`);
      if (placed === "local") {
        assert(choice.gumballFrame, "the local gumball frame is published");
        const alignment = Math.abs(choice.gumballFrame[2] * Math.sin(radians / 2) + choice.gumballFrame[3] * Math.cos(radians / 2));
        near(alignment, 1, 1e-5, "the local frame follows the turned cube");
      }
      assert(same(choice.gumballTarget!, expectedPivot), `the ${kind} pivot is centred on its selected vertices`);
      return choice.gumballTarget!;
    };
    const drag = async () => {
      const shown = await kit.settled(seat);
      const { from, axis } = await kit.grip(seat, mode);
      const reach = input === "typed" ? 1 : 1.8;
      const to = mode === "rotate" ? { x: from.x, y: from.y + 80 } : { x: from.x + axis.x * reach, y: from.y + axis.y * reach };
      const touch = input === "touch" ? await seat.page.context().newCDPSession(seat.page) : null;
      if (touch) {
        await touch.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ ...from, id: 1 }] });
        for (let step = 1; step <= 12; step++) {
          const x = from.x + (to.x - from.x) * step / 12;
          const y = from.y + (to.y - from.y) * step / 12;
          await touch.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x, y, id: 1 }] });
        }
      } else {
        await seat.page.mouse.down();
        await seat.page.mouse.move(to.x, to.y, { steps: 12 });
      }
      if (input === "typed") {
        for (const press of [axisName, ...String(value)]) await seat.page.keyboard.press(press);
        const amount = new Intl.NumberFormat(seat.lang).format(value);
        const name = resolve(readoutWords, mode === "move" ? "translate" : mode, seat.lang);
        const qualifier = resolve(readoutWords, mode === "rotate" ? "about" : "along", seat.lang);
        const text = `${name} ${qualifier} ${axisName.toUpperCase()}: ${amount}${mode === "rotate" ? "°" : ""}`;
        await until(`component drag readout ${text}`, async () => (await readout(seat)) === text);
      }
      await kit.repainted(seat, shown, 30);
      const preview = await kit.settled(seat);
      return {
        preview,
        async finish(cancel: boolean) {
          if (touch) {
            try { await touch.send("Input.dispatchTouchEvent", { type: cancel ? "touchCancel" : "touchEnd", touchPoints: [] }); }
            finally { await touch.detach(); }
          } else {
            if (cancel) await seat.page.keyboard.press("Escape");
            else if (input === "typed") await seat.page.keyboard.press("Enter");
            await seat.page.mouse.up();
          }
        },
      };
    };
    const pivot = await pick();
    const expected = [...untouched, ...selected.map(point => expectedPoint(point, pivot))];
    await (await drag()).finish(true);
    await shows(seat, run.base, `the ${kind} drag canceled without editing the cube`);
    assert.deepEqual(new Set((await kit.selection(seat)).componentIds), new Set(expectedIds), "cancel keeps the component selection");
    const { preview, finish } = await drag();
    await finish(false);
    const moved = await model(seat, `only the selected ${kind} corners changed by the ${input} ${mode}`, state => {
      const actual = distinct(points(state));
      const object = state.instances[0];
      const has = (point: Vector) => actual.some(other => same(point, other));
      const matches = input === "typed" ? expected.every(has) : untouched.every(has) && selected.every(point =>
        actual.some(other => other[0] > point[0] + 0.02 && same(other, [other[0], point[1], point[2]]) &&
          !untouched.some(fixed => same(other, fixed))));
      return state.instances.length === 1 && kit.triangleCount(state) === 12 &&
        actual.length === expected.length && matches &&
        object?.id === instance.id && same(object.position, instance.position) && same(object.scale, instance.scale) &&
        object.rotation.every((part, axis) => Math.abs(part - instance.rotation[axis]!) < 1e-6);
    });
    const committed = await kit.settled(seat);
    const previewDifference = (await kit.pixels(seat, preview, committed)).changed;
    await history(seat, run.base, signature(moved));
    await key(seat, `${mod}+z`);
    await shows(seat, run.base, "exact cube before the gesture");
    const restored = await kit.settled(seat);
    const deformation = (await kit.pixels(seat, committed, restored)).changed;
    assert(deformation >= 30 && previewDifference < deformation * 0.65,
      `the live ${kind} preview should match the committed deformation (${previewDifference} versus ${deformation} changed pixels)`);
    await key(seat, `${mod}+z`);
    await shows(seat, run.boot, placed === "local" ? "the previous undo step is object rotation" : placed ? "the previous undo step is the second object scale" : "the previous undo step is cube import");
  };

  const direction = (now: View) => unit(sub(now.position, now.target));
  const cameraIs = (seat: Seat, what: string, probe: (now: View) => boolean) => until(what, async () => {
    const now = await view(seat);
    return probe(now) && now;
  }, 20_000);

  const standardViews: Journey = async seat => {
    const run = await cube(seat);
    const start = await view(seat);
    const radius = length(sub(start.position, start.target));
    const views: [string, Vector, Vector][] = [
      ["Alt+1", [0, -1, 0], [0, 0, 1]],
      ["Alt+Shift+1", [0, 1, 0], [0, 0, 1]],
      ["Alt+3", [1, 0, 0], [0, 0, 1]],
      ["Alt+Shift+3", [-1, 0, 0], [0, 0, 1]],
      ["Alt+7", [0, 0, 1], [0, 1, 0]],
      ["Alt+Shift+7", [0, 0, -1], [0, -1, 0]],
    ];
    for (const [chord, towards, up] of views) {
      const shown = await kit.settled(seat);
      await key(seat, chord);
      const now = await cameraIs(seat, `the view of ${chord}`, next => length(sub(direction(next), towards)) < 1e-2);
      near(length(sub(now.position, now.target)), radius, 0.01, `${chord} keeps the distance`);
      nearVector(now.up ?? [0, 0, 1], up, 1e-3, `${chord} screen up`);
      await kit.repainted(seat, shown, 30);
    }
    const perspective = await kit.settled(seat);
    await key(seat, "Alt+5");
    await cameraIs(seat, "an orthographic camera", now => now.projection === "orthographic");
    await kit.repainted(seat, perspective, 30);
    await history(seat, run.boot, run.base);
    assert.equal((await view(seat)).projection, "orthographic", "history must not change the view");
  };

  const projectionList: Journey = async seat => {
    const run = await cube(seat);
    const toggle = async (kind: string) => {
      const shown = await kit.settled(seat);
      await surface(seat).focus();
      await seat.page.keyboard.press("0");
      await until("the typed line to open", async () => (await line(seat).inputValue()) === "0");
      await line(seat).press("Backspace");
      await seat.page.locator('[data-slot="window"][data-active="true"] [data-slot="search-possibles-toggle"]').first().click();
      await seat.page.locator('[data-slot="search-autocomplete"]').getByText(chipText(label(seat, "toggle_projection")), { exact: true }).click();
      await cameraIs(seat, `a ${kind} camera`, now => now.projection === kind);
      await kit.repainted(seat, shown, 30);
    };
    await toggle("orthographic");
    await history(seat, run.boot, run.base);
    assert.equal((await view(seat)).projection, "orthographic", "history must not change the view");
    await toggle("perspective");
  };

  const framing: Journey = async seat => {
    const run = await cube(seat);
    await pickComponent(seat, "face");
    const face = (await kit.visibleTriangle(seat)).centre;
    const disturb = async () => {
      for (const chord of ["-", "-", "Shift+ArrowLeft", "Shift+ArrowUp"]) await key(seat, chord);
      await cameraIs(seat, "a panned camera", now => length(now.target) > 1);
      await sleep(1_500);
    };
    const framed = async (chord: string, centre: Vector, radius: number) => {
      await disturb();
      const before = await view(seat);
      const shown = await kit.settled(seat);
      await key(seat, chord);
      const expectedDistance = (radius / Math.sin(((before.fov ?? 45) * Math.PI) / 360)) * 1.1;
      const now = await cameraIs(seat, `framing by ${chord}`, next => length(sub(next.target, centre)) < 0.01 && Math.abs(length(sub(next.position, next.target)) - expectedDistance) < 0.02).catch(async error => {
        seat.notes.push(`framing ${chord}: ${JSON.stringify({ before, after: await view(seat), expectedCentre: centre, expectedDistance, selection: await published(seat), activeElement: await seat.page.evaluate(() => document.activeElement?.outerHTML.slice(0, 300)) })}`);
        throw error;
      });
      nearVector(direction(now), direction(before), 0.01, `${chord} keeps the viewing direction`);
      await kit.repainted(seat, shown, 150);
    };
    const axis = face.map(Math.abs).indexOf(Math.max(...face.map(Math.abs)));
    await framed("f", [0, 1, 2].map(at => (at === axis ? Math.sign(face[at]!) : 0)) as Vector, Math.SQRT2);
    await framed("Shift+f", [0, 0, 0], Math.sqrt(3));
    const framedView = await view(seat);
    await history(seat, run.boot, run.base);
    nearVector((await view(seat)).position, framedView.position, 1e-3, "history must not move the camera");
  };

  const selectLinkedAcrossMeshes: Journey = async seat => {
    await kit.boot(seat);
    const objects = [-2, 2].flatMap((offset, index) => [
      `o cube-${index + 1}`,
      ...kit.CUBE.map(([x, y, z]) => `v ${x + offset} ${y} ${z}`),
      ...kit.CUBE_QUADS.map(quad => `f ${quad.map(vertex => vertex + index * kit.CUBE.length).join(" ")}`),
    ]);
    seat.picker = { name: "two-cubes.obj", bytes: Buffer.from(objects.join("\n") + "\n") };
    await kit.command(seat, "loadMeshRequest", { mode: "replace" });
    const pair = await model(seat, "two reference cubes", state => state.instances.length === 2 && kit.triangleCount(state) === 24);
    const before = signature(pair);
    const frame = kit.bounds(pair);
    await kit.closePanels(seat);
    const start = await view(seat);
    await key(seat, "Shift+f");
    const distance = length(frame.size) / 2 / Math.sin(((start.fov ?? 45) * Math.PI) / 360) * 1.1;
    await cameraIs(seat, "both cubes in view", next => length(sub(next.target, frame.centre)) < 0.01 && Math.abs(length(sub(next.position, next.target)) - distance) < 0.02);
    await granularity(seat, "face");
    const ids = pair.instances.map(instance => instance.id);
    const [first, second] = await Promise.all(ids.map(id => kit.visibleTriangle(seat, id)));
    const active = async () => (JSON.parse((await surface(seat).getAttribute("data-guest-selection-json")) ?? "{}") as { activeObjectId?: string }).activeObjectId;
    const target = (id: string, face: number) => `lowpoly-document.${id}.face.${face}`;
    const faces = (state: Scene) => ids.map(id => {
      const instance = state.instances.find(candidate => candidate.id === id);
      return instance ? [...new Set(state.meshes.get(instance.meshId)?.faceIds)].map(face => target(id, face)) : [];
    });
    const faceCounts = (state: Scene) => faces(state).map(components => components.length);
    const matches = (actual: readonly string[], expected: readonly string[]) =>
      actual.length === expected.length && expected.every(id => actual.includes(id));
    assert(first?.face !== undefined && second?.face !== undefined, "the rendered triangles have authored face IDs");
    assert(faceCounts(pair).every(count => count === kit.CUBE_QUADS.length), "both imported cubes have six quad faces");
    await kit.clickWorld(seat, first!.centre);
    await until("the first guest-selected face", async () => await active() === ids[0] && (await published(seat)).componentIds.includes(first!.face!));
    await seat.page.keyboard.down("Shift");
    try {
      await kit.clickWorld(seat, second!.centre);
    } finally {
      await seat.page.keyboard.up("Shift");
    }
    const picks = [target(ids[0]!, first.face), target(ids[1]!, second.face)];
    await until("the two selected faces", async () => await active() === ids[1] && matches((await published(seat)).componentSelectionIds ?? [], picks));
    const linked = faces(pair).flat();
    await kit.timed(seat, "select linked faces", () => key(seat, "l"), () => until("the linked faces of both cubes", async () =>
      matches((await published(seat)).componentSelectionIds ?? [], linked),
    ));
    assert.equal(signature(await kit.scene(seat)), before, "selection changed the geometry");
    await kit.shot(seat, "select-linked-across-meshes");
    await kit.timed(seat, "triangulate the linked faces", () => kit.command(seat, "triangulate"), () => model(seat, "every linked quad split on both cubes", state =>
      faceCounts(state).every(count => count === kit.CUBE_QUADS.length * 2),
    ));
    await kit.closePanels(seat);
    await key(seat, `${mod}+z`);
    await model(seat, "one undo restores the quads on both cubes", state =>
      faceCounts(state).every(count => count === kit.CUBE_QUADS.length) && signature(state) === before,
    );
  };

  const shading: Journey = async seat => {
    const run = await cube(seat);
    for (const [chord, word] of [["Shift+t", "solid"], ["w", "wireframe"], ["Alt+z", "xray"], ["Alt+f", "orientation"], ["t", "textured"]] as const) {
      const shown = await kit.settled(seat);
      await key(seat, chord);
      await until(`${word} shading`, async () => (await published(seat)).shading === word, 20_000);
      await kit.repainted(seat, shown, 150);
      assert.equal(signature(await kit.scene(seat)), run.base, `${word} shading changed the model`);
      await kit.shot(seat, `view-shading-${word}`);
    }
    const shown = await kit.settled(seat);
    await key(seat, "z");
    await until("edges hidden", async () => (await published(seat)).showEdges === false, 20_000);
    await kit.repainted(seat, shown, 30);
    await history(seat, run.boot, run.base);
    assert.equal((await published(seat)).showEdges, false, "history must not change the display");
  };

  async function tabTo(seat: Seat, selector: string) {
    for (let step = 0; step < 300; step += 1) {
      if (await seat.page.evaluate(wanted => document.activeElement?.matches(wanted) === true, selector)) return;
      await seat.page.keyboard.press("Tab");
    }
    assert.fail(`Tab never reaches ${selector}`);
  }

  const keyboardOnly: Journey = async seat => {
    const run = await cube(seat);
    await kit.matrix.unfoldActionsRail(seat.page);
    await kit.closePanels(seat);
    await tabTo(seat, MODEL);
    assert(await surface(seat).getAttribute("aria-label"), "the focused viewport has no accessible name");
    const press = (chord: string) => seat.page.keyboard.press(chord);
    const start = await view(seat);
    const azimuth = (now: View) => Math.atan2(direction(now)[1], direction(now)[0]);
    let shown = await kit.settled(seat);
    await press("ArrowLeft");
    await cameraIs(seat, "a 15 degree orbit", now => Math.abs(azimuth(now) - azimuth(start) - Math.PI / 12) < 1e-2);
    await kit.repainted(seat, shown, 30);
    const orbited = await view(seat);
    await press("+");
    await cameraIs(seat, "a 1.2 zoom", now => Math.abs(length(sub(now.position, now.target)) - length(sub(orbited.position, orbited.target)) / 1.2) < 1e-2);
    await tabTo(seat, '[id$="lowpoly.opt.select-face"]');
    await press("Enter");
    await until("face granularity", async () => (await published(seat)).selectionMode === "face");
    await tabTo(seat, MODEL);
    await press(`${mod}+a`);
    await until("six selected faces", async () => (await published(seat)).componentIds.length === 6);
    await press("u");
    await model(seat, "a subdivision preview", state => kit.triangleCount(state) === 48);
    await press("Escape");
    await shows(seat, run.base, "the untouched model after Escape");
    await press("u");
    await model(seat, "a subdivision preview", state => kit.triangleCount(state) === 48);
    await press("]");
    const preview = await model(seat, "two levels", state => kit.triangleCount(state) === 192);
    await press("Enter");
    await closed(seat);
    await shows(seat, signature(preview), "the confirmed subdivision");
    shown = await kit.settled(seat);
    await press(`${mod}+z`);
    await shows(seat, run.base, "the undone model");
    await kit.repainted(seat, shown, 30);
    await press(`${mod}+Shift+z`);
    await shows(seat, signature(preview), "the redone model");
  };

  const keyboardGranularity: Journey = async seat => {
    const run = await cube(seat);
    for (const [digit, mode] of [["2", "vertex"], ["3", "edge"], ["4", "face"], ["1", "mesh"]] as const) {
      await key(seat, digit);
      await until(`${mode} granularity after ${digit}`, async () => (await published(seat)).selectionMode === mode, 10_000);
      await selectAll(seat);
      const now = await published(seat);
      if (mode !== "mesh") assert.equal(now.componentIds.length, mode === "vertex" ? 8 : mode === "edge" ? 12 : 6, `all of ${mode}`);
    }
    await history(seat, run.boot, run.base);
  };

  const germanModel: Journey = async seat => {
    const run = await cube(seat);
    const names = ["textured", "solid", "wireframe", "xray", "face_orientation", "snap_drag", "lasso_select", "select_through", "global_axes", "local_axes"];
    await kit.matrix.unfoldActionsRail(seat.page);
    const chips = async () => seat.page.locator('[data-slot="engagement-options"] [aria-label]').evaluateAll(elements => elements.map(element => element.getAttribute("aria-label")!));
    await until("translated options", async () => {
      const shown = await chips();
      return names.every(name => shown.includes(chipText(label(seat, name))));
    }, 20_000);
    if (seat.lang === "de") {
      const shown = await chips();
      for (const name of names) {
        const english = chipText(resolve(labels, name, "en"));
        if (english !== chipText(label(seat, name))) assert(!shown.includes(english), `English option ${english} in the German interface`);
      }
    }
    await granularity(seat, "face");
    seat.expected.push(/startOperation refused/u);
    await key(seat, "Alt+a");
    await until("an empty selection", async () => (await published(seat)).componentIds.length === 0);
    await key(seat, "e");
    await until("the localized refusal", async () => (await seat.page.locator("[data-semio-transient-notice]").allInnerTexts()).some(text => text.includes(resolve(faults, "OperationSelection", seat.lang))), 20_000);
    assert.equal(signature(await kit.scene(seat)), run.base, "a refused operation changed the model");
    await pickComponent(seat, "face");
    await open(seat, "e", run.base);
    await status(seat, `${label(seat, "extrude")} · 0.25`);
    await until("a translated slider label", async () => (await seat.page.locator('[data-slot="engagement-control"]').first().innerText()).includes(label(seat, "extrude")));
    await typeValue(seat, seat.lang === "de" ? "0,5" : "0.5");
    await model(seat, "distance 0.5", state => Math.abs(area(state) - 28) < 0.01);
    await kit.shot(seat, "german-modeling");
    await confirm(seat, run);
  };

  const germanTyped: Journey = async seat => {
    const run = await cube(seat);
    await selectAll(seat);
    const german = seat.lang === "de";
    let previous = run.base;
    for (const [text, expected] of [
      [german ? "verschieben y 0,5" : "move y 0.5", (state: Scene) => Math.abs(kit.bounds(state).centre[1] - 0.5) < 1e-3],
      [german ? "skalieren z 1,5" : "scale z 1.5", (state: Scene) => Math.abs(kit.bounds(state).size[2] - 3) < 1e-3],
      [german ? "drehen z 45" : "rotate z 45", (state: Scene) => Math.abs(kit.bounds(state).size[0] - 2 * Math.SQRT2) < 1e-3],
    ] as const) {
      const shown = await kit.settled(seat);
      await typeCommand(seat, text);
      const next = signature(await model(seat, text, expected));
      await kit.repainted(seat, shown, 30);
      await history(seat, previous, next);
      previous = next;
    }
  };

  return {
    "modal-extrude": extrude,
    "modal-inset": inset,
    "modal-bevel": bevel,
    "modal-subdivide": subdivide,
    "modal-loop-cut": loopCut,
    "modal-mirror": mirror,
    "modal-extrude-drag": extrudeDrag,
    "modal-extrude-cancel": cancelExtrudeDrag,
    "typed-operation-value": typedOperation,
    "typed-transforms": typedTransforms,
    "snap-operation": snapOperation,
    "snap-gumball-grid": snapGumball,
    "snap-gumball-shift": snapShift,
    "axis-lock-typed": axisLock,
    "transform-face": transformComponent("face"),
    "transform-edge": transformComponent("edge"),
    "transform-vertex": transformComponent("vertex"),
    "drag-vertex": transformComponent("vertex", "move", "pointer"),
    "touch-drag-vertex": transformComponent("vertex", "move", "touch"),
    "rotate-face": transformComponent("face", "rotate"),
    "rotate-edge": transformComponent("edge", "rotate"),
    "rotate-vertices": transformComponent("vertex", "rotate"),
    "rotate-face-on-scaled-object": transformComponent("face", "rotate", "typed", true),
    "scale-face": transformComponent("face", "scale"),
    "scale-edge": transformComponent("edge", "scale"),
    "scale-vertices": transformComponent("vertex", "scale"),
    "scale-face-local-frame": transformComponent("face", "scale", "typed", "local"),
    "view-standard": standardViews,
    "view-projection-list": projectionList,
    "view-framing": framing,
    "view-shading": shading,
    "select-linked-across-meshes": selectLinkedAcrossMeshes,
    "keyboard-only": keyboardOnly,
    "keyboard-granularity": keyboardGranularity,
    "german-modeling": germanModel,
    "german-typed": germanTyped,
  };
};
