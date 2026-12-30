import {example, shows, until, MOD, type Context, type Scenario} from "../lib.ts";
import {action, add, apart, camera, closeEditingPanels, command, control, cross, deselect, dot, families, host, listed, mean, pick, preview, project, redo, sub, undo, unproject, type Row, type V} from "../model.ts";

const SELF = /crosses or touches itself|kreuzt oder berührt sich selbst/u;
const OVERLAP = /Zones must not overlap|Zonen dürfen sich nicht überschneiden/u;
const OUTSIDE = /window must stay inside its wall|innerhalb seiner Wand/u;
const RATIO = /ratio must be above 0|muss über 0 und höchstens 0,95/u;
const NO_WALL = /Select a wall|Zuerst eine Wand/u;
const MATCHED = /surface pairs matched|Flächenpaare verbunden/u;

const family = (key: string) => families().find(entry => entry.family === key)!;
const zones = (context: Context) => listed(context, family("zones"));
const surfaces = (context: Context) => listed(context, family("surfaces"));
const windows = (context: Context) => listed(context, family("fenestrations"));
const reaches = (read: () => Promise<Row[]>, count: number) => until(async () => {
  const rows = await read();
  return rows.length === count ? rows : null;
}, 20_000, 100);
const fresh = (rows: Row[], before: Row[]) => rows.filter(row => !before.some(old => old.id === row.id));

const screen = async (context: Context, point: V): Promise<[number, number]> => project(await camera(context), await host(context).boundingBox(), point);
const fit = async (context: Context, points: V[]): Promise<boolean> => Boolean(await until(async () => {
  const box = await host(context).boundingBox();
  const inside = (await Promise.all(points.map(point => screen(context, point)))).every(([x, y]) => x > box.x + 40 && x < box.x + box.width - 40 && y > box.y + 40 && y < box.y + box.height - 40);
  if (inside) return true;
  await context.page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await context.page.mouse.wheel(0, 240);
  await context.page.waitForTimeout(600);
  return false;
}, 20_000, 100));
const arm = async (context: Context, key: "v" | "z" | "w") => {
  await host(context).evaluate((element: HTMLElement) => {element.tabIndex = element.tabIndex < 0 ? -1 : element.tabIndex; element.focus();});
  await context.page.keyboard.press(key);
  await context.page.waitForTimeout(800);
};
const hover = async (context: Context, point: V) => {
  const [x, y] = await screen(context, point);
  await context.page.mouse.move(x, y, {steps: 4});
  await context.page.waitForTimeout(700);
};
const tap = async (context: Context, point: V) => {
  await hover(context, point);
  await context.page.mouse.down();
  await context.page.mouse.up();
  await context.page.waitForTimeout(600);
};
const drag = async (context: Context, from: [number, number], to: [number, number], label: string) => {
  await context.page.mouse.move(from[0], from[1]);
  await context.page.mouse.down();
  await context.page.waitForTimeout(400);
  await context.page.mouse.move(to[0], to[1], {steps: 8});
  await context.page.waitForTimeout(600);
  const marks = await preview(context);
  context.check(`${label} previews while dragging`, marks.some(mark => mark.kind === "segment"), `${marks.length} marks`);
  await context.page.mouse.up();
  await context.page.waitForTimeout(600);
};
const outline = async (context: Context, surface: string): Promise<V[]> => {
  if (!await pick(context, surface)) return [];
  const ready = await until(async () => {
    const field = await control(context, "surface.vertices.input");
    if (!field) return null;
    const ring = (await field.inputValue()).split(";").map((point: string) => point.split(",").map(Number) as V);
    return ring.length >= 3 && ring.every(point => point.length === 3 && point.every(Number.isFinite)) ? ring : null;
  }, 6000, 100);
  return ready?.value ?? [];
};
const windowPoint = async (context: Context, key: string): Promise<V | null> => {
  if (!await pick(context, key)) return null;
  const coordinates = await Promise.all(["x", "y", "z"].map(async axis =>
    (await control(context, `fenestration.vertex.0.${axis}.input`))?.inputValue({timeout: 1000}).catch(() => undefined),
  ));
  if (!coordinates.every(value => value != null && value.trim() !== "" && Number.isFinite(Number(value)))) return null;
  return coordinates.map(Number) as V;
};
const facing = async (context: Context, walls: Row[]): Promise<{row: Row; ring: V[]} | null> => {
  const view = await camera(context);
  for (const row of walls) {
    const ring = await outline(context, row.key);
    if (ring.length === 4 && dot(cross(sub(ring[1]!, ring[0]!), sub(ring[3]!, ring[0]!)), sub(view.position, mean(ring))) > 0) return {row, ring};
  }
  return null;
};
const on = (ring: V[], s: number, t: number): V => add(ring[0]!, add(sub(ring[1]!, ring[0]!).map(value => value * s) as V, sub(ring[3]!, ring[0]!).map(value => value * t) as V));
const moved = async (context: Context, surface: string, before: V[]) => until(async () => {
  const ring = await outline(context, surface);
  return ring.length && ring.some((point, index) => apart(point, before[index] ?? point) > 0.05) ? ring : null;
}, 20_000, 300);
const unchanged = async (context: Context, surface: string, before: V[]) => until(async () => {
  const ring = await outline(context, surface);
  return ring.length === before.length && ring.every((point, index) => apart(point, before[index]!) < 0.001);
}, 20_000, 300);
const walls = (rows: Row[]) => rows.filter(row => /ExteriorWall|exteriorWall/u.test(row.text));

async function splitGlazedWall(context: Context): Promise<void> {
  const initialZones = await zones(context);
  const initialSurfaces = await surfaces(context);
  const first = await command(context, "draw-zone", {x: "42", y: "0", width: "4", depth: "4", height: "3", name: "Glazed split A"});
  if (!context.check("glazed split original zone", first && await reaches(() => zones(context), initialZones.length + 1))) return;
  const x = 46;
  let wall: {key: string; ring: V[]} | undefined;
  for (const candidate of walls(fresh(await surfaces(context), initialSurfaces))) {
    const ring = await outline(context, candidate.key);
    if (ring.length === 4 && ring.every(point => Math.abs(point[0] - x) < 0.001)) {
      wall = {key: candidate.key, ring};
      break;
    }
  }
  if (!context.check("glazed split original wall", wall) || !wall) return;
  const before = await windows(context);
  await pick(context, wall.key);
  const drew = await command(context, "add-window", {width: "0.6", height: "1", sill: "1"});
  const added = drew ? await reaches(() => windows(context), before.length + 1) : null;
  const pane = fresh(added?.value ?? [], before)[0];
  if (!context.check("window is authored on the split wall", pane) || !pane) return;
  const hostOfWindow = async () => {
    if (!await pick(context, pane.key)) return "";
    const host = await control(context, "fenestration.surface.select") ?? await control(context, "fenestration.surface");
    return host ? (await host.innerText({timeout: 2000}).catch(() => "")).trim() : "";
  };
  const original = await hostOfWindow();
  if (!context.check("window reports its original host", original)) return;
  const second = await command(context, "draw-zone", {x: String(x), y: "3", width: "4", depth: "2", height: "3", name: "Glazed split B"});
  if (!context.check("glazed split partial neighbour", second && await reaches(() => zones(context), initialZones.length + 2))) return;
  await deselect(context);
  const matched = await command(context, "match-zones");
  const rehosted = matched && await until(async () => {
    const current = await hostOfWindow();
    return current && current !== original ? current : null;
  }, 20_000, 200);
  if (!context.check("matching partially adjacent zones gives the same window a new host", rehosted)) return;
  await context.shot("split-glazed-wall");
  await undo(context);
  const restored = await until(async () => await hostOfWindow() === original, 20_000, 200);
  context.check("undo restores the original window host and full wall", restored && await unchanged(context, wall.key, wall.ring));
}

export const scenario: Scenario = {id: "draw", title: "Draw, move and reshape in the 3d window, typed twins, refusals and undo", async run(context) {
  if (!context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  await context.page.waitForTimeout(5000);
  await deselect(context);
  if (!context.check("camera fits the drawing area", await fit(context, [[10, 0, 0], [13, 3, 3], [18, 3, 0]]))) return;
  const startZones = await zones(context), startSurfaces = await surfaces(context);

  await arm(context, "z");
  await hover(context, [10, 0, 0]);
  const cursor = (await preview(context)).find(mark => mark.kind === "point");
  if (!context.check("key z arms draw zone", cursor, "no cursor mark in the preview")) return;
  context.check("camera projection agrees with the working plane", apart(cursor!.position!, [10, 0, 0]) < 0.3, JSON.stringify(cursor!.position));

  const began = performance.now();
  await drag(context, await screen(context, [10, 0, 0]), await screen(context, [13, 3, 0]), "rectangle");
  const drawn = await reaches(() => zones(context), startZones.length + 1);
  if (!context.check("drag draws a zone", drawn)) return;
  context.measure("draw zone to tree", performance.now() - began);
  const zone = fresh(drawn!.value!, startZones)[0]!;
  const faces = await reaches(() => surfaces(context), startSurfaces.length + 6);
  const own = fresh(faces?.value ?? await surfaces(context), startSurfaces);
  if (!context.check("zone has four walls, floor and roof", own.length === 6 && walls(own).length === 4 && own.some(row => /floor/iu.test(row.text)) && own.some(row => /roof/iu.test(row.text)), own.map(row => row.text).join(", "))) return;
  await undo(context);
  context.check("one undo removes the drawn zone", await reaches(() => zones(context), startZones.length) && await reaches(() => surfaces(context), startSurfaces.length));
  await redo(context);
  context.check("redo restores it", await reaches(() => zones(context), startZones.length + 1));
  await context.shot("rectangle");

  await arm(context, "z");
  for (const point of [[15, 0, 0], [17, 0, 0], [16, 2, 0], [15, 0, 0]] as V[]) await tap(context, point);
  context.check("clicking the first corner closes the polygon", await reaches(() => zones(context), startZones.length + 2));
  await undo(context);
  await reaches(() => zones(context), startZones.length + 1);

  await arm(context, "z");
  await tap(context, [15, 0, 0]);
  await tap(context, [17, 0, 0]);
  await context.page.keyboard.press("Escape");
  await context.page.waitForTimeout(800);
  context.check("escape drops the open footprint", (await preview(context)).filter(mark => mark.kind === "point").length <= 1, `${(await preview(context)).length} marks`);
  context.check("escape creates nothing", (await zones(context)).length === startZones.length + 1);

  await arm(context, "z");
  for (const point of [[15, 0, 0], [17, 0, 0], [17, 2, 0]] as V[]) await tap(context, point);
  await context.page.keyboard.press("Enter");
  context.check("enter finishes the footprint", await reaches(() => zones(context), startZones.length + 2));
  if ((await zones(context)).length === startZones.length + 2) await undo(context);
  await context.page.keyboard.press("Escape");

  await arm(context, "z");
  for (const point of [[15, 0, 0], [17, 2, 0], [17, 0, 0], [15, 2, 0], [15, 0, 0]] as V[]) await tap(context, point);
  context.check("crossing outline is refused", await shows(context, SELF, 10_000));
  context.check("crossing outline creates nothing", (await zones(context)).length === startZones.length + 1);
  await context.page.keyboard.press("Escape");
  await arm(context, "z");
  await drag(context, await screen(context, [11, 1, 0]), await screen(context, [12, 2, 0]), "overlap");
  context.check("overlapping zone is refused", await shows(context, OVERLAP, 10_000));
  context.check("overlapping zone creates nothing", (await zones(context)).length === startZones.length + 1);
  await context.shot("refusals");

  await arm(context, "v");
  const wall = await facing(context, walls(own));
  if (!context.check("a wall faces the camera", wall)) return;
  const windowsBefore = await windows(context);
  await pick(context, wall!.row.key);
  await arm(context, "w");
  await drag(context, await screen(context, on(wall!.ring, 0.25, 0.3)), await screen(context, on(wall!.ring, 0.75, 0.75)), "window");
  const glazed = await reaches(() => windows(context), windowsBefore.length + 1);
  let aperture: {key: string; vertex: V} | undefined;
  if (context.check("drag on the selected wall draws a window", glazed)) {
    const pane = fresh(glazed!.value!, windowsBefore)[0]!;
    const normal = cross(sub(wall!.ring[1]!, wall!.ring[0]!), sub(wall!.ring[3]!, wall!.ring[0]!));
    const at = await until(() => windowPoint(context, pane.key), 6000, 100);
    if (context.check("window lies in its wall", at && Math.abs(dot(sub(at.value!, wall!.ring[0]!), normal)) / Math.hypot(...normal) < 0.01, JSON.stringify(at?.value))) {
      aperture = {key: pane.key, vertex: at!.value!};
    }
    await undo(context);
    context.check("undo removes the window", await reaches(() => windows(context), windowsBefore.length));
    await redo(context);
    context.check("redo restores the same window", (await reaches(() => windows(context), windowsBefore.length + 1))?.value?.some(row => row.key === pane.key));
  }

  await pick(context, zone.key);
  await arm(context, "v");
  const before = await outline(context, wall!.row.key);
  await pick(context, zone.key);
  const top = Math.max(...before.map(point => point[2])), bottom = Math.min(...before.map(point => point[2]));
  const roof = own.find(row => /Roof|roof/u.test(row.text))!;
  const roofRing = await outline(context, roof.key);
  if (!context.check("grab point is above the floor", top > bottom && roofRing.length >= 3)) return;
  await pick(context, zone.key);
  const press = await screen(context, mean(roofRing));
  const grounded = unproject(await camera(context), await host(context).boundingBox(), press, bottom);
  await drag(context, press, await screen(context, add(grounded, [1, -2, 0])), "move");
  const shifted = await moved(context, wall!.row.key, before);
  if (context.check("dragging the selected zone moves it", shifted)) {
    const delta = sub(mean(shifted!.value!), mean(before));
    context.check("zone moved by the dragged distance", apart(delta, [1, -2, 0]) < 0.3, JSON.stringify(delta));
    if (aperture) {
      const {key, vertex} = aperture;
      const translated = await until(async () => {
        const point = await windowPoint(context, key);
        return point && apart(sub(point, vertex), delta) < 0.05 ? point : null;
      }, 15_000, 200);
      context.check("the hosted window moves with its wall", translated, JSON.stringify(translated?.value));
    }
    await undo(context);
    context.check("undo moves it back", await unchanged(context, wall!.row.key, before));
    if (aperture) {
      const {key, vertex} = aperture;
      const restored = await until(async () => {
        const point = await windowPoint(context, key);
        return point && apart(point, vertex) < 0.001 ? point : null;
      }, 15_000, 200);
      context.check("one undo restores the wall and its window", restored, JSON.stringify(restored?.value));
    }
  }

  await pick(context, wall!.row.key);
  await arm(context, "v");
  const [cx, cy] = await screen(context, before[0]!), [mx, my] = await screen(context, mean(before)), length = Math.hypot(mx - cx, my - cy);
  const inward: [number, number] = [cx + (mx - cx) / length * 4, cy + (my - cy) / length * 4];
  const along = sub(before[1]!, before[0]!).map(value => value / apart(before[1]!, before[0]!) * -0.5) as V;
  await drag(context, inward, await screen(context, add(before[0]!, along)), "corner");
  const reshaped = await moved(context, wall!.row.key, before);
  if (context.check("dragging a corner reshapes", reshaped)) {
    context.check("the other corner stays", apart(reshaped!.value![1]!, before[1]!) < 0.05, JSON.stringify(reshaped!.value!));
    await undo(context);
    context.check("undo restores the shape", await unchanged(context, wall!.row.key, before));
  }

  const typedZones = await zones(context), typedSurfaces = await surfaces(context);
  context.check("typed draw-zone", await command(context, "draw-zone", {x: "20", y: "0", width: "3", depth: "3", height: "3", name: "Typed A"}));
  const typed = await reaches(() => zones(context), typedZones.length + 1);
  if (context.check("typed zone appears", typed)) {
    const faces = fresh(await surfaces(context), typedSurfaces);
    const side = walls(faces)[0]!;
    await pick(context, side.key);
    const glass = await windows(context);
    context.check("typed add-window", await command(context, "add-window", {width: "1", height: "1", sill: "1"}) && await reaches(() => windows(context), glass.length + 1));
    await pick(context, side.key);
    context.check("oversized window is refused", await command(context, "add-window", {width: "10", height: "1", sill: "1"}) && await shows(context, OUTSIDE, 10_000));
    await pick(context, side.key);
    context.check("typed set-window-ratio", await command(context, "set-window-ratio", {ratio: "0.4", sill: "0.9"}) && await reaches(() => windows(context), glass.length + 1));
    await pick(context, side.key);
    context.check("ratio above 0.95 is refused", await command(context, "set-window-ratio", {ratio: "0.99"}) && await shows(context, RATIO, 10_000));
    const resting = await outline(context, side.key);
    context.check("typed move-selection", await command(context, "move-selection", {dx: "0", dy: "-1"}) && await moved(context, side.key, resting));
    await undo(context);
    context.check("undo of typed move", await unchanged(context, side.key, resting));
    await pick(context, side.key);
    context.check("typed move-corner", await command(context, "move-corner", {corner: "0", dz: "-0.5"}) && await moved(context, side.key, resting));
    await undo(context);
    await deselect(context);
    context.check("add-window without a wall is refused", await command(context, "add-window", {width: "1", height: "1"}) && await shows(context, NO_WALL, 10_000));
    context.check("adjacent zone drawn", await command(context, "draw-zone", {x: "23", y: "0", width: "3", depth: "3", height: "3", name: "Typed B"}) && await reaches(() => zones(context), typedZones.length + 2));
    context.check("typed match-zones", await command(context, "match-zones") && await shows(context, MATCHED, 10_000));
    context.check("matching creates an adjacency", (await listed(context, family("adjacency_pairs"))).length > 0);
    await undo(context);
  }

  await splitGlazedWall(context);
  await deselect(context);
  const lastZones = await zones(context), lastSurfaces = await surfaces(context);
  if (!context.check("model controls are clear", await closeEditingPanels(context))) return;
  await arm(context, "z");
  context.check("typed set-draw-height", await action(context, "set-draw-height", {height: "4"}));
  for (const [x, y] of [["30", "0"], ["32", "0"], ["32", "2"]]) await action(context, "gesture-point", {x: x!, y: y!});
  context.check("typed commit", await action(context, "gesture-commit") && await reaches(() => zones(context), lastZones.length + 1));
  const tall = walls(fresh(await surfaces(context), lastSurfaces))[0];
  const ring = tall ? await outline(context, tall.key) : [];
  context.check("typed height is used", ring.length && Math.abs(Math.max(...ring.map(point => point[2])) - 4) < 0.001, JSON.stringify(ring));
  if (!context.check("model controls are clear after inspection", await closeEditingPanels(context))) return;
  await arm(context, "z");
  await action(context, "gesture-point", {x: "40", y: "0"});
  context.check("typed cancel", await action(context, "gesture-cancel") && (await preview(context)).filter(mark => mark.kind === "point").length <= 1);
  await context.page.keyboard.press(MOD + "+Shift+z");
  await arm(context, "v");
  await context.shot("typed");
}};
