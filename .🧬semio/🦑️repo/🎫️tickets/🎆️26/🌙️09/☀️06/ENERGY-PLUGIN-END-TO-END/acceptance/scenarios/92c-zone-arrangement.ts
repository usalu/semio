/** 🧱️ Strict copy and storey arrangement of one windowed zone, with undo, redo and reload. */
import {ready, until, type Context, type Scenario} from "../lib.ts";
import {command, control, families, listed, pick, redo, undo, type Row} from "../model.ts";
import {translatedPolygon, type Point3} from "../zone-arrangement.ts";
import fixture from "../fixtures/zone-arrangement.json";
import {load} from "./90-weather.ts";

const family = (name: string) => {
  const found = families().find(row => row.family === name);
  if (!found) throw new Error(`Missing ${name} family`);
  return found;
};
const rows = (context: Context, name: string) => listed(context, family(name));
const selectRow = (context: Context, row: Row) => pick(context, row.id.replace(/^panel:framework\.panel\.artifact\//u, ""));
const keySet = (entries: Row[]) => entries.map(row => row.key).sort().join("\n");
const added = (before: Row[], after: Row[]) => after.filter(row => !before.some(old => old.key === row.key));
const currentKeys = async (context: Context) => {
  const keys: string[] = [];
  for (const name of ["zones", "surfaces", "fenestrations"]) keys.push(keySet(await rows(context, name)));
  return keys;
};
const waitCount = (context: Context, name: string, count: number) => until(async () => {
  const entries = await rows(context, name);
  return entries.length === count ? entries : null;
}, 25_000, 200);

async function polygon(context: Context, row: Row, kind: "surface" | "fenestration"): Promise<Point3[] | null> {
  if (!await selectRow(context, row)) return null;
  return (await until(async () => {
    const field = await control(context, `${kind}.vertices.input`);
    if (!field) return null;
    const parts = (await field.inputValue()).split(";").map((point: string) => point.split(",").map((value: string) => value.trim()));
    if (parts.length < 3 || parts.some((point: string[]) => point.length !== 3 || point.some(value => value === "" || !Number.isFinite(Number(value))))) return null;
    return parts.map((point: string[]) => point.map(Number) as Point3);
  }, 8_000, 200))?.value ?? null;
}

async function windowHost(context: Context, row: Row): Promise<string> {
  if (!await selectRow(context, row)) return "";
  const host = await control(context, "fenestration.surface.select") ?? await control(context, "fenestration.surface");
  return host ? (await host.innerText({timeout: 2000}).catch(() => "")).trim() : "";
}

async function copiedGeometry(context: Context, label: string, original: {row: Row; ring: Point3[]}[], window: {row: Row; ring: Point3[]; host: Row}, faces: Row[], windows: Row[], offset: number[]): Promise<boolean> {
  const matches = new Map<string, Row>();
  for (const face of faces) {
    const ring = await polygon(context, face, "surface");
    const source = ring && original.find(candidate => !matches.has(candidate.row.key) && translatedPolygon(candidate.ring, ring, offset, fixture.tolerance));
    if (source) matches.set(source.row.key, face);
  }
  if (!context.check(`${label}: six unique translated surfaces`, faces.length === 6 && matches.size === original.length, `${matches.size}/${original.length} surfaces`)) return false;
  if (!context.check(`${label}: one new window`, windows.length === 1)) return false;
  const copied = windows[0]!, ring = await polygon(context, copied, "fenestration");
  const targetHost = matches.get(window.host.key), host = await windowHost(context, copied);
  const geometry = ring !== null && translatedPolygon(window.ring, ring, offset, fixture.tolerance);
  context.check(`${label}: window translates with its wall`, geometry);
  const associated = Boolean(targetHost && host && targetHost.text.includes(host));
  context.check(`${label}: window is hosted by copied wall`, associated, `host ${host}; wall ${targetHost?.text ?? "missing"}`);
  return Boolean(geometry && associated);
}

export const scenario: Scenario = {id: "zone-arrangement", title: "Copy and stack a windowed zone with retained history", async run(context) {
  if (!await load(context)) return;
  const initialZones = await rows(context, "zones"), initialFaces = await rows(context, "surfaces"), initialWindows = await rows(context, "fenestrations");
  if (!context.check("draw zone command", await command(context, "draw-zone", fixture.zone))) return;
  const createdZones = await waitCount(context, "zones", initialZones.length + 1), createdFaces = await waitCount(context, "surfaces", initialFaces.length + 6);
  const zone = createdZones && added(initialZones, createdZones.value)[0], faceRows = createdFaces && added(initialFaces, createdFaces.value);
  if (!context.check("source zone and six surfaces created", zone && faceRows?.length === 6)) return;
  const id = zone!.key.match(/\d+$/u)?.[0];
  if (!context.check("source zone has an explicit numeric ID", id, zone!.key) || !id || !faceRows) return;
  const wall = faceRows.find(row => /wall/iu.test(row.text));
  if (!context.check("source wall found", wall) || !wall || !context.check("source wall selected", await selectRow(context, wall))) return;
  const wallId = wall.key.match(/\d+$/u)?.[0];
  if (!context.check("source wall has an explicit numeric ID", wallId, wall.key) || !wallId) return;
  if (!context.check("add window command", await command(context, "add-window", {surface: wallId, ...fixture.window}))) return;
  const createdWindows = await waitCount(context, "fenestrations", initialWindows.length + 1);
  const pane = createdWindows && added(initialWindows, createdWindows.value)[0];
  if (!context.check("source window created", pane) || !pane) return;
  const originals: {row: Row; ring: Point3[]}[] = [];
  for (const face of faceRows) {
    const ring = await polygon(context, face, "surface");
    if (!context.check(`source surface ${face.key} has a polygon`, ring)) return;
    originals.push({row: face, ring: ring!});
  }
  const paneRing = await polygon(context, pane, "fenestration"), host = await windowHost(context, pane);
  if (!context.check("source window polygon and host", paneRing && host && wall.text.includes(host), `host ${host}; wall ${wall.text}`) || !paneRing) return;
  const window = {row: pane, ring: paneRing, host: wall};
  const baseZones = await rows(context, "zones"), baseFaces = await rows(context, "surfaces"), baseWindows = await rows(context, "fenestrations");
  const baseKeys = [keySet(baseZones), keySet(baseFaces), keySet(baseWindows)];
  if (!context.check("source zone selected for copy", await selectRow(context, zone!))) return;
  if (!context.check("copy command submitted", await command(context, "copy-zones", {zone: id, dx: fixture.copy.dx, dy: fixture.copy.dy, dz: fixture.copy.dz}))) return;
  const copiedZones = await waitCount(context, "zones", baseZones.length + 1), copiedFaces = await waitCount(context, "surfaces", baseFaces.length + 6), copiedWindows = await waitCount(context, "fenestrations", baseWindows.length + 1);
  if (!context.check("copy creates distinct zone, surfaces and window", copiedZones && copiedFaces && copiedWindows)) return;
  const copiedKeys = [keySet(copiedZones!.value), keySet(copiedFaces!.value), keySet(copiedWindows!.value)];
  if (!await copiedGeometry(context, "copy", originals, window, added(baseFaces, copiedFaces!.value), added(baseWindows, copiedWindows!.value), fixture.copy.offset)) return;
  await undo(context);
  const undoCopy = await until(async () => (await currentKeys(context)).every((value, index) => value === baseKeys[index]), 25_000, 300);
  if (!context.check("one undo removes the entire copy", undoCopy)) return;
  await redo(context);
  const redoCopy = await until(async () => (await currentKeys(context)).every((value, index) => value === copiedKeys[index]), 25_000, 300);
  if (!context.check("redo restores the same copied IDs", redoCopy)) return;
  if (!context.check("source zone selected for stack", await selectRow(context, zone!))) return;
  if (!context.check("stack command submitted", await command(context, "stack-storeys", {zone: id, count: fixture.stack.count, height: fixture.stack.height}))) return;
  const stackedZones = await waitCount(context, "zones", copiedZones!.value.length + 1), stackedFaces = await waitCount(context, "surfaces", copiedFaces!.value.length + 6), stackedWindows = await waitCount(context, "fenestrations", copiedWindows!.value.length + 1);
  if (!context.check("stack creates distinct zone, surfaces and window", stackedZones && stackedFaces && stackedWindows)) return;
  const stackedKeys = [keySet(stackedZones!.value), keySet(stackedFaces!.value), keySet(stackedWindows!.value)];
  if (!await copiedGeometry(context, "stack", originals, window, added(copiedFaces!.value, stackedFaces!.value), added(copiedWindows!.value, stackedWindows!.value), fixture.stack.offset)) return;
  await undo(context);
  const undoStack = await until(async () => (await currentKeys(context)).every((value, index) => value === copiedKeys[index]), 25_000, 300);
  if (!context.check("one undo removes the entire stack", undoStack)) return;
  await redo(context);
  const redoStack = await until(async () => (await currentKeys(context)).every((value, index) => value === stackedKeys[index]), 25_000, 300);
  if (!context.check("redo restores the same stacked IDs", redoStack)) return;
  await context.page.waitForTimeout(8_000);
  await context.page.reload();
  if (!context.check("editor ready after reload", await ready(context))) return;
  const retained = await until(async () => (await currentKeys(context)).every((value, index) => value === stackedKeys[index]), 30_000, 300);
  if (!context.check("reload retains all arrangement IDs", retained)) return;
  if (!await copiedGeometry(context, "reloaded copy", originals, window, added(baseFaces, copiedFaces!.value), added(baseWindows, copiedWindows!.value), fixture.copy.offset)) return;
  if (!await copiedGeometry(context, "reloaded stack", originals, window, added(copiedFaces!.value, stackedFaces!.value), added(copiedWindows!.value, stackedWindows!.value), fixture.stack.offset)) return;
  await undo(context);
  const retainedUndo = await until(async () => (await currentKeys(context)).every((value, index) => value === copiedKeys[index]), 25_000, 300);
  context.check("retained undo removes the stack after reload", retainedUndo);
}};
