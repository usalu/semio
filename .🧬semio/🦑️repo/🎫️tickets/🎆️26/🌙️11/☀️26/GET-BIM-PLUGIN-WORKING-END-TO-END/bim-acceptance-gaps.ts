import { pagesWindowSurface, pagesWorldDrawReceipt } from "./site/window-surface.mjs";
/** 🕳️ The acceptance gaps of `acceptance-gaps-1222.md` and what came after that list, as browser checks with real pointer and key input on visible controls only. Every check starts from the
 * reference house drawn from an empty model, reports `ok`, `FAILED` or `look` (its assertions hold, a person has to look at the screenshot) with a screenshot, and the run goes on after a
 * failure, drawing the house again first.
 *
 * Usage: `repo tools exec --light bun -- <this file> --url <origin> --out <directory> [--group <name>] [--checks a,b]`, or as the runner's scenarios of the same group names. */
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { execFile } from "node:child_process";
import { isDeepStrictEqual, promisify } from "node:util";
import { fileURLToPath } from "node:url";
import { assertUnchangedElements, keyboardCancel, observeImportProgressV1 } from "./cancel-durability.mjs";
import { activeImportWorkbenchV1 } from "./bim-import-active-workbench.ts";
import { offlineEditGate } from "./offline-edit.mjs";
import { activeLibraryDocumentV1 } from "./bim-document-list.ts";
import { readBrowserLibrarySaveV1 } from "./bim-browser-library-save.mjs";
import { acceptanceRuntimeV1, ifcOracleArgsV1 } from "./bim-acceptance-runner.mjs";
import { checkWallPreviewV1, nativeGroundWallAxesV1 } from "./bim-wall-preview.ts";
import { planOutlineAcceptanceV1 } from "./bim-plan-outline-acceptance.ts";
import { sectionOutlineAcceptanceV1, watchSectionPointerV1 } from "./bim-section-outline-acceptance.ts";
import { addedOpeningV1, doorAtPointV1, measuredOpeningV1 } from "./bim-typed-distance.ts";
import { keepEvidence } from "./bim-evidence.ts";
import { createDriver, launchEditorPage, type Driver, type Language, type Window } from "./bim-editor-driver.ts";
import { writeLargeIfc } from "./bim-large-ifc.ts";
import { HOUSE, countDifferences, shownNumber, type Counts, type Point } from "./bim-model-from-scratch-plan.ts";

export const GROUPS = ["gaps-editing", "gaps-views", "gaps-groups", "gaps-annotations", "gaps-files", "gaps-offline", "gaps-large-ifc"] as const;
export type Group = (typeof GROUPS)[number];
export type Check = Readonly<{ id: string; group: Group; look?: string; german?: boolean; run(driver: Driver, context: Context): Promise<void | string> }>;
export type Context = Readonly<{ largeBytes: number; waits: number }>;
export type Result = Readonly<{ check: string; group: Group; status: "ok" | "failed" | "look"; look: string | null; screenshot: string | null; clicks: number; keys: number; ms: number; findings: readonly string[] }>;

export const EXPORT_FILE = "Groups-And-Notes.ifc";

type AxisModelV1 = { walls: Record<string, { axis: unknown }> };
type AxisPortsV1 = { read(name:string):Promise<AxisModelV1>; edit(text:string):Promise<void>; reload():Promise<void> };
/** 📐 Verifies the actual wall identity, edited coordinates and persistence from native exports. */
export async function wallAxisRoundTripV1(ports:AxisPortsV1, language:Language):Promise<void> {
  const values=(wall:{axis:unknown}|undefined):number[]=>{
    const line=(wall?.axis as {Line?:{start?:{x?:number;y?:number};end?:{x?:number;y?:number}}}|undefined)?.Line;
    return [line?.start?.x,line?.start?.y,line?.end?.x,line?.end?.y].map(value=>typeof value==="number"?value:NaN);
  };
  const equal=(actual:number[],wanted:number[])=>actual.length===wanted.length&&actual.every((value,index)=>Number.isFinite(value)&&Math.abs(value-wanted[index]!)<1e-5);
  const before=await ports.read("Wall-Axis-Before.json");
  if(!before.walls||typeof before.walls!=="object")throw Error("The native export has no walls");
  const matches=Object.entries(before.walls).filter(([,wall])=>equal(values(wall),[0,0,10,0]));
  if(matches.length!==1)throw Error("Expected one south wall with its original axis");
  const id=matches[0]![0];
  await ports.edit(language==="de"?"0; 0 → 7,5; 0":"0, 0 → 7.5, 0");
  const changed=await ports.read("Wall-Axis-Edited.json");
  if(!equal(values(changed.walls?.[id]),[0,0,7.5,0]))throw Error("The edited wall axis does not contain the requested endpoints");
  if(Object.keys(changed.walls).length!==Object.keys(before.walls).length||Object.keys(before.walls).some(key=>key!==id&&!isDeepStrictEqual(before.walls[key],changed.walls[key])))throw Error("Editing the axis changed another wall");
  await ports.reload();
  const reopened=await ports.read("Wall-Axis-Reopened.json");
  if(!isDeepStrictEqual(reopened.walls,changed.walls))throw Error("Reload changed the edited wall identity or native data");
}

type SheetModel = { views: Record<string, { name: string; kind: string; storey?: string }>; sheets: Record<string, unknown>; viewports: Record<string, { sheet: string; view: string; position: { x: number; y: number }; scale: number; crop?: { min: { x: number; y: number }; max: { x: number; y: number } } | null }>; walls: Record<string, unknown> };

/** 🖼️ Checks the persisted viewport against the created view and the same storey's floor plan. */
export function ceilingSheetViewportV1(before: SheetModel, prepared: SheetModel, placed: SheetModel, reopened: SheetModel) {
  const sheets = Object.keys(prepared.sheets).filter(id => !(id in before.sheets));
  const ceilings = Object.entries(prepared.views).filter(([id, view]) => !(id in before.views) && view.kind === "CeilingPlan" && view.name === "Acceptance ceiling plan");
  if (sheets.length !== 1 || ceilings.length !== 1) throw Error("Expected one new sheet and one named ceiling plan");
  const [viewId, view] = ceilings[0]!;
  if (!view.storey || !Object.values(prepared.views).some(row => row.kind === "Plan" && row.storey === view.storey)) throw Error("Ceiling plan has no floor plan on its storey");
  const added = Object.entries(placed.viewports).filter(([id]) => !(id in prepared.viewports));
  if (added.length !== 1 || added[0]![1].sheet !== sheets[0] || added[0]![1].view !== viewId) throw Error("Sheet Place did not persist the displayed ceiling plan");
  const [id, viewport] = added[0]!;
  if (reopened.viewports[id]?.sheet !== viewport.sheet || reopened.viewports[id]?.view !== viewId || reopened.views[viewId]?.kind !== "CeilingPlan" || reopened.views[viewId]?.storey !== view.storey) throw Error("Reopened sheet lost the ceiling-plan viewport");
  if (!viewport.position || !Number.isFinite(viewport.position.x) || !Number.isFinite(viewport.position.y) || !Number.isSafeInteger(viewport.scale) || viewport.scale < 1 || viewport.scale > 1000 || !isDeepStrictEqual(reopened.viewports[id]?.position, viewport.position) || reopened.viewports[id]?.scale !== viewport.scale || !isDeepStrictEqual(reopened.viewports[id]?.crop ?? null, viewport.crop ?? null)) throw Error("Reopened sheet lost viewport placement, scale or crop");
  return { sheetId: sheets[0]!, viewId, viewportId: id };
}

/** 🖇️ Verifies the chooser added one visible reference without replacing an existing one. */
export function importedUnderlayV1(before: { underlays?: Record<string, unknown> }, after: { underlays?: Record<string, unknown> }): string {
  if (!before.underlays || !after.underlays) throw Error("Missing underlay collection");
  const added = Object.keys(after.underlays).filter(id => !(id in before.underlays!));
  if (added.length !== 1 || Object.entries(before.underlays).some(([id, row]) => !isDeepStrictEqual(row, after.underlays![id]))) throw Error("Import did not add exactly one underlay");
  const row = after.underlays[added[0]!] as { visible?: boolean; file?: string };
  if (!row?.visible || typeof row.file !== "string" || !row.file) throw Error("Imported underlay is not visible or has no file");
  return added[0]!;
}

type UnderlaySheetModelV1 = { underlays: Record<string, { on?: { Storey?: { storey?: string } } }>; views: Record<string, { kind: string; storey?: string }>; sheets: Record<string, unknown>; viewports: Record<string, { sheet: string; view: string }> };

/** 🪟️ Relates the placed view and the imported reference through their authored storey. */
export function underlaySheetPlacementV1(before: UnderlaySheetModelV1, placed: UnderlaySheetModelV1, underlayId: string, displayedView: string): string {
  const storey = placed.underlays[underlayId]?.on?.Storey?.storey;
  const sheets = Object.keys(placed.sheets).filter(id => !(id in before.sheets));
  const viewports = Object.entries(placed.viewports).filter(([id]) => !(id in before.viewports));
  if (!storey || sheets.length !== 1 || viewports.length !== 1) throw Error("Missing storey, new sheet or placed viewport");
  const viewport = viewports[0]![1], view = placed.views[viewport.view];
  if (viewport.sheet !== sheets[0] || viewport.view !== displayedView || view?.kind !== "Plan" || view.storey !== storey) throw Error("Placed viewport does not show the underlaid plan storey");
  return sheets[0]!;
}

/** 🖋️ Inspects R12 group codes for a declared reference layer with nondegenerate paths. */
export function sheetUnderlayDxfV1(text: string): number {
  const lines = text.replace(/\r\n/g, "\n").trimEnd().split("\n");
  if (lines.length % 2) throw Error("Incomplete DXF group pair");
  const groups = [];
  for (let i = 0; i < lines.length; i += 2) {
    const code = Number(lines[i]!.trim());
    if (!Number.isInteger(code)) throw Error("Invalid DXF group code");
    groups.push({ code, value: lines[i + 1]!.trim() });
  }
  let section = "", table = "", declared = false, layer = "", points: [number, number][] = [], x: number | undefined, paths = 0, polyline = false, vertex = false;
  for (let i = 0; i < groups.length; i++) {
    const g = groups[i]!;
    if (g.code === 0 && g.value === "SECTION" && groups[i + 1]?.code === 2) section = groups[i + 1]!.value;
    else if (g.code === 0 && g.value === "ENDSEC") section = "";
    else if (section === "TABLES" && g.code === 0 && g.value === "TABLE" && groups[i + 1]?.code === 2) table = groups[i + 1]!.value;
    else if (section === "TABLES" && g.code === 0 && g.value === "ENDTAB") table = "";
    else if (section === "TABLES" && table === "LAYER" && g.code === 0 && g.value === "LAYER" && groups[i + 1]?.code === 2 && groups[i + 1]?.value === "sheet-underlay") declared = true;
    if (section !== "ENTITIES") continue;
    if (g.code === 0 && g.value === "POLYLINE") { polyline = true; vertex = false; layer = ""; points = []; }
    else if (polyline && g.code === 0 && g.value === "VERTEX") { vertex = true; x = undefined; }
    else if (polyline && g.code === 0 && g.value === "SEQEND") {
      if (layer === "sheet-underlay" && points.some(p => points.some(q => Math.hypot(p[0] - q[0], p[1] - q[1]) > 1e-8))) paths++;
      polyline = false;
    } else if (polyline && !vertex && g.code === 8) layer = g.value;
    else if (polyline && vertex && g.code === 10) x = Number(g.value);
    else if (polyline && vertex && g.code === 20 && x !== undefined) { const y = Number(g.value); if (Number.isFinite(x) && Number.isFinite(y)) points.push([x, y]); x = undefined; }
  }
  if (!declared || !paths) throw Error("DXF lacks declared sheet-underlay or nondegenerate paths");
  return paths;
}

type RoleModelV1 = { walls: Record<string, unknown>; [key: string]: unknown };
type RoleRoundTripPortsV1 = {
  identity(): Promise<string>;
  snapshot(): Promise<RoleModelV1>;
  role(target: "editor" | "viewer"): Promise<void>;
  viewer(wallIds: string[]): Promise<void>;
  edit(): Promise<void>;
  undo(): Promise<void>;
};

/** 🔁️ Check the same saved document and native model across role changes and an undoable edit. */
export async function roleRoundTripV1(ports: RoleRoundTripPortsV1): Promise<void> {
  const identity = await ports.identity();
  if (!identity) throw Error("The document has no saved identity");
  const original = await ports.snapshot();
  if (!original.walls || Object.keys(original.walls).length === 0) throw Error("The native model has no walls");
  const sameDocument = async () => { if (await ports.identity() !== identity) throw Error("The role switch opened a different document"); };
  await ports.role("viewer");
  await sameDocument();
  await ports.viewer(Object.keys(original.walls));
  await ports.role("editor");
  await sameDocument();
  if (!isDeepStrictEqual(await ports.snapshot(), original)) throw Error("The role switch changed the native model");
  await ports.edit();
  const edited = await ports.snapshot();
  if (!edited.walls || Object.keys(edited.walls).length !== Object.keys(original.walls).length + 1 || Object.entries(original.walls).some(([id, wall]) => !isDeepStrictEqual(edited.walls[id], wall))) throw Error("The returned editor did not add one wall");
  await ports.undo();
  if (!isDeepStrictEqual(await ports.snapshot(), original)) throw Error("Undo did not restore the native model");
  await sameDocument();
}

const UNDERLAY_DXF = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🖋️dxf/🧫️fixtures/plan.dxf";
const BCF = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-issues/🧫️fixtures/large.bcf";
const WALLS = HOUSE.outer.length - 1 + HOUSE.inner.length;
const OPENINGS = HOUSE.doors.length + HOUSE.windows.length;
const NOTICE_MS = 30000;
const VISIBLE_MS = 100;
/** 📍️ Plan points of the drawn house: a stretch of the south wall (it holds the door at x=2 and the window at x=7), the west wall, the two inner walls and the first door. */
const SOUTH: Point = [5, 0], WEST: Point = [0, 3], INNER: Point = [4, 4.5], PARTITION: Point = [7, 3], DOOR: Point = [2, 0];

const on = (driver: Driver, point: Point): Point => driver.at(point[0], point[1]);
const pick = async (driver: Driver, point: Point) => {
  await driver.idle();
  await driver.press("v");
  await driver.click(on(driver, point));
  await driver.settle(1000);
};
const expectAdded = (driver: Driver, what: string, before: Counts, after: Counts, added: Counts) => {
  for (const [kind, count] of Object.entries(added)) driver.expect((after[kind] ?? 0) - (before[kind] ?? 0) === count, `${what}: ${kind} changed by ${(after[kind] ?? 0) - (before[kind] ?? 0)}, expected ${count}`);
};
const expectModel = async (driver: Driver, what: string, before: Counts) => {
  const wrong = countDifferences(before, await driver.counts());
  driver.expect(wrong.length === 0, `${what}: ${wrong.join(", ")}`);
};
const undoneInOne = async (driver: Driver, what: string, before: Counts) => {
  await driver.undo();
  await expectModel(driver, `${what}, one undo`, before);
};
const marker = async (driver: Driver, key: "Shift+E" | "Alt+E", from: Point, to: Point) => {
  await driver.arm(key);
  await driver.click(on(driver, from));
  await driver.click(on(driver, to));
  await driver.settle(2000);
  await driver.idle();
};
export const closeWindow = async (driver: Driver, window: Window) => {
  const tab = driver.tab(window), surface = driver.surface(window);
  await tab.waitFor({ state: "visible", timeout: 30000 });
  const close = tab.locator("xpath=..").getByRole("button", { name: /close|schliessen|schließen/iu }).first();
  await close.waitFor({ state: "visible", timeout: 30000 });
  await driver.click(close);
  await tab.waitFor({ state: "detached", timeout: 30000 });
  await surface.waitFor({ state: "detached", timeout: 30000 });
};
const exportModel = async (driver: Driver, name: string): Promise<Buffer> => {
  const file = await driver.download(name, () => driver.action("plan", "exportModel", { format: "ifc4" }));
  driver.expect(file.subarray(0, 12).equals(Buffer.from("ISO-10303-21")), `${name} is no STEP file`);
  return file;
};
const semanticElements = async (driver: Driver, name: string) => {
  await exportModel(driver, name);
  const script = fileURLToPath(new URL("./cancel-durability-ifc.py", import.meta.url));
  const command = acceptanceRuntimeV1(ifcOracleArgsV1(process.env.BIM_IFC_READER, script, join(driver.out, name)), process.env);
  const { stdout } = await promisify(execFile)("repo", command.args, { env: command.env, maxBuffer: 16 * 1024 * 1024 });
  const rows = stdout.split("\n").filter(line => line.startsWith("SEMIO_ELEMENTS="));
  if (rows.length !== 1) throw Error("Missing IFC semantic snapshot");
  return JSON.parse(rows[0]!.slice("SEMIO_ELEMENTS=".length));
};
type SavedHead = { key: string; savedAtMs: number; sha256: string; revision?: number };
const browserFolderHeads = (driver: Driver): Promise<SavedHead[]> => driver.page.evaluate(async () => {
  if (!(await indexedDB.databases()).some(row => row.name === "semio-browser-documents")) throw Error("No browser document database");
  const db = await new Promise<IDBDatabase>((done, reject) => { const request=indexedDB.open("semio-browser-documents");request.onupgradeneeded=()=>request.transaction?.abort();request.onsuccess=()=>done(request.result);request.onerror=()=>reject(request.error); });
  try {
    const records=await new Promise<{key:string;savedAtMs:number;bytes:Uint8Array<ArrayBuffer>}[]>((done,reject)=>{
      const tx=db.transaction(["heads","archives"],"readonly"),rows:{key:string;savedAtMs:number;bytes:Uint8Array<ArrayBuffer>}[]=[];
      const heads=tx.objectStore("heads").getAll();heads.onsuccess=()=>{for(const head of heads.result){if(typeof head.key!=="string"||typeof head.path!=="string"||!head.path.startsWith("/@browser")||head.path==="/@browser/os")continue;const archive=tx.objectStore("archives").get(head.key);archive.onsuccess=()=>{if(archive.result instanceof Uint8Array && archive.result.buffer instanceof ArrayBuffer && archive.result.length>0)rows.push({key:head.key,savedAtMs:head.savedAtMs,bytes:new Uint8Array(archive.result.buffer,archive.result.byteOffset,archive.result.byteLength)});};}};
      tx.oncomplete=()=>done(rows);tx.onabort=tx.onerror=()=>reject(tx.error??Error("Document read failed"));
    });
    return await Promise.all(records.map(async row=>({key:row.key,savedAtMs:row.savedAtMs,sha256:[...new Uint8Array(await crypto.subtle.digest("SHA-256",row.bytes))].map(byte=>byte.toString(16).padStart(2,"0")).join("")})));
  } finally { db.close(); }
});
/** 🌳️ The names of the rows of the open tree that begin with `kind`. */
const rowNames = (driver: Driver, kind: string): Promise<string[]> => driver.page.evaluate(({ kind }: { kind: string }) => [...document.querySelectorAll<HTMLElement>("[role=treeitem]")].map((row) => row.innerText.trim().split("\n")[0]!).filter((name) => name.startsWith(kind)), { items: true, kind });
const rowShown = async (driver: Driver, name: string, when: string) => {
  const row: { selected: boolean; inView: boolean } = await driver.page.evaluate(({ name }: { name: string }) => {
    const found = [...document.querySelectorAll<HTMLElement>("[role=treeitem]")].find((element) => element.innerText.trim().split("\n")[0] === name);
    if (!found) return { selected: false, inView: false };
    const box = found.getBoundingClientRect();
    const hit = document.elementFromPoint(box.x + Math.min(box.width / 2, 80), box.y + Math.min(box.height / 2, 12));
    return { selected: found.getAttribute("aria-selected") === "true" || found.querySelector('[aria-selected="true"], [data-selected="true"]') !== null, inView: hit !== null && (found.contains(hit) || hit.contains(found)) };
  }, { shown: true, name });
  driver.expect(row.selected, `${name} is not selected ${when}`);
  driver.expect(row.inView, `${name} is outside the visible part of the list ${when}`);
};
/** ⚓️ Scrolls the open tree away from its selected row, lets the editor refresh twice (a tool key and back) and tells when the list moved by itself. A list that cannot scroll is told too: it proves nothing. */
const staysPut = async (driver: Driver, what: string) => {
  const offset = (scroll: boolean): Promise<{ top: number; room: number }> => driver.page.evaluate(({ scroll }: { scroll: boolean }) => {
    let list = document.querySelector<HTMLElement>("[role=treeitem]")?.parentElement ?? null;
    while (list && !(list.scrollHeight > list.clientHeight + 4 && /auto|scroll/u.test(getComputedStyle(list).overflowY))) list = list.parentElement;
    if (!list) return { top: 0, room: 0 };
    const room = list.scrollHeight - list.clientHeight;
    if (scroll) list.scrollTop = list.scrollTop > room / 2 ? 0 : room;
    return { top: list.scrollTop, room };
  }, { offset: true, scroll });
  const left = await offset(true);
  if (left.room === 0) { driver.note(`${what} is too short to scroll: whether it stays put was not checked`); return; }
  await driver.settle(500);
  await driver.show("plan");
  await driver.click(await driver.within("plan", 0.95, 0.9));
  for (const key of ["w", "v"]) { await driver.press(key); await driver.settle(900); }
  const now = await offset(false);
  driver.expect(Math.abs(now.top - left.top) <= 2, `${what} was scrolled away by hand and moved by itself from ${Math.round(left.top)} to ${Math.round(now.top)} px`);
};
export const openFile = async (driver: Driver, path: string) => driver.chooseFile(path, () => driver.command("openArtifactFile"));
export const openWith = (driver: Driver) => driver.page.getByRole("dialog").filter({ hasText: /Open with|Öffnen mit/u }).first();
export const chooseBim = async (driver: Driver, dialog: any) => {
  const radios = dialog.getByRole("radio");
  for (let index = 0; index < (await radios.count()); index += 1) {
    if (await dialog.getByRole("radio", { name: /BIM/u }).first().isChecked()) break;
    await driver.press("ArrowDown");
  }
  await driver.press("Enter");
};

type FileDropEvent = Readonly<{
  type: "dragEnter" | "dragOver" | "drop" | "dragCancel";
  x: number;
  y: number;
  data: { items: []; files: string[]; dragOperationsMask: number };
}>;
type FileDropPage = { context(): { newCDPSession(page: FileDropPage): Promise<{
  send(method: "Input.dispatchDragEvent", value: FileDropEvent): Promise<unknown>;
  detach(): Promise<void>;
}> } };

/** 🛬️ Delivers an on-disk file as a browser drag through the normal desktop drop path. */
export async function dispatchNativeFileDropV1(page: FileDropPage, [x, y]: Point, file: string, over: () => Promise<void>): Promise<void> {
  const session = await page.context().newCDPSession(page);
  const data = { items: [] as [], files: [file], dragOperationsMask: 1 };
  const send = (type: FileDropEvent["type"]) => session.send("Input.dispatchDragEvent", { type, x, y, data });
  try {
    await send("dragEnter");
    await send("dragOver");
    await over();
    await send("drop");
  } catch (error) {
    await send("dragCancel").catch(() => undefined);
    throw error;
  } finally {
    await session.detach();
  }
}

const tasks = async (driver: Driver, selector = "[data-semio-task-manager-task]") => {
  const tab = driver.page.locator('[data-slot="panel-tab-button"][id*="os.task-manager"], [id="os.task-manager"]').first();
  if (!(await driver.visible(driver.page.locator("[data-semio-task-manager-tasks]").first()))) await driver.click(tab);
  return driver.page.locator(selector).first();
};

/** 📋️ Expects the context menu and closes it again. */
const menuOpens = async (driver: Driver, what: string) => {
  const menu = driver.page.getByRole("menu").first();
  await driver.settle(800);
  const open = await driver.visible(menu);
  driver.expect(open, `${what}: no menu opens`);
  if (open) await driver.press("Escape");
  await driver.settle(500);
};
const selected = async (driver: Driver, what: string, count: number) => {
  const found = await driver.selectedCount();
  driver.expect(found === count, `${what}: ${found} elements are selected, expected ${count}`);
};
/** 👪️ Groups the inner wall and the partition and leaves nothing selected. */
const groupWalls = async (driver: Driver) => {
  await pick(driver, INNER);
  await driver.clickWith("Shift", on(driver, PARTITION));
  await driver.press("ControlOrMeta+g");
  await driver.settle(1500);
  await driver.idle();
};
/** 👆️ The four pointing cases in the plan, with the right button or a held finger: group member, selected member, other wall, empty canvas. */
const pointing = async (driver: Driver, how: string, point: (at: Point) => Promise<void>) => {
  for (const [what, target, count] of [["a group member with nothing selected", INNER, 2], ["a selected member", PARTITION, 2], ["an unselected wall", WEST, 1], ["empty canvas", [7, 5], 1]] as const) {
    await point(on(driver, [...target]));
    await menuOpens(driver, `${how} on ${what}`);
    await selected(driver, `${how} on ${what}`, count);
  }
};

/** 🔤️ The name Properties shows for the one selected element, its kind first; empty when none or several are selected. */
const selectedName = async (driver: Driver): Promise<string> => ((await driver.selectedCount()) === 1 ? driver.node("bim-properties.name.input").inputValue() : "");
/** 🧭️ Clicks across the drawing of a window until an element of every wanted kind was picked, and answers where. */
const probe = async (driver: Driver, window: Window, wanted: readonly string[]) => {
  const spots = new Map<string, Point>();
  for (const fy of [0.62, 0.55, 0.48, 0.7]) for (const fx of [0.2, 0.27, 0.34, 0.41, 0.48, 0.55, 0.62, 0.69, 0.76]) {
    if (wanted.every((kind) => spots.has(kind))) return spots;
    const spot = await driver.within(window, fx, fy);
    await driver.press("Escape");
    await driver.click(spot);
    await driver.settle(500);
    const kind = (await selectedName(driver)).split(" ")[0]!;
    if (kind && !spots.has(kind)) spots.set(kind, spot);
  }
  return spots;
};
const SECTION_KINDS = ["Wall", "Door", "Column", "Space"] as const;

/** ⌨️ Tabs to the actual drawing surface and returns a guard for focus and origin during the gesture. */
const keyboardSurface = async (driver: Driver, window: "plan" | "section") => {
  await driver.show(window);
  const name = window === "plan" ? "Plan" : "Section";
  const origin = new URL(driver.page.url()).origin;
  const focused = () => driver.surface(window).evaluate((element: HTMLElement) => document.activeElement === element).catch(() => false);
  let found = false;
  for (let tab = 0; tab < 256; tab += 1) {
    await driver.press("Tab");
    if (await focused()) { found = true; break; }
  }
  if (!found) throw new Error(`${name} surface did not receive keyboard focus within 256 Tab presses`);
  return async () => {
    if (!(await focused())) throw new Error(`${name} surface lost focus during keyboard placement`);
    if (new URL(driver.page.url()).origin !== origin) throw new Error("keyboard placement navigated away from the editor origin");
  };
};

/** 📐 Captures the moving sheet viewport preview and checks that placement leaves a visible drawing. */
export async function sheetViewportPreviewV1(driver: Pick<Driver, "arm" | "changes" | "click" | "hover" | "out" | "page" | "picture" | "settle" | "underPointer" | "within">): Promise<string> {
  const blank = await driver.picture("sheet");
  await driver.arm("Shift+V", "sheet");
  const first = await driver.within("sheet", 0.35, 0.5);
  const target = await driver.within("sheet", 0.5, 0.5);
  await driver.hover(first);
  const preview = await driver.changes(blank, "sheet", "the viewport preview appears before placement", driver.underPointer);
  await driver.hover(target);
  await driver.changes(preview, "sheet", "the viewport preview follows the pointer", driver.underPointer);
  const screenshot = "00-sheet-displayed-ceiling-plan-preview.png";
  await driver.page.screenshot({ path: join(driver.out, screenshot) });
  await driver.click(target);
  await driver.settle(3000);
  await driver.changes(blank, "sheet", "the placed viewport renders");
  return screenshot;
}

export const CHECKS: readonly Check[] = [
  { id: "plan-outline-keyboard", group: "gaps-views", german: true, run: planOutlineAcceptanceV1 },
  {
    id: "section-outline-keyboard", group: "gaps-views", german: true,
    async run(driver) {
      await driver.arm("p");
      await driver.click(on(driver, [2, 3.5]));
      await driver.idle();
      const releasePointerGuard = await watchSectionPointerV1(driver.page);
      try {
        await marker(driver, "Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5]);
        await sectionOutlineAcceptanceV1(driver);
      } finally {
        await releasePointerGuard();
      }
    },
  },
  {
    id: "plan-keyboard-wall", group: "gaps-editing", german: true,
    async run(driver) {
      const before = await driver.counts();
      const requirePlan = await keyboardSurface(driver, "plan");
      await driver.press("w");
      await driver.settle(800);
      const prompt = (await driver.frame("plan").locator('[data-slot="window-tool-announcement"]').first().innerText()).trim();
      if (!/^(Click the start point|Startpunkt anklicken)$/u.test(prompt)) throw new Error(`wall tool did not announce its start point: ${prompt}`);
      await requirePlan();
      await driver.press("ControlOrMeta+ArrowUp");
      for (let step = 0; step < 12; step += 1) await driver.press("ControlOrMeta+Shift+ArrowUp");
      await driver.settle(800);
      await requirePlan();
      await driver.press("ControlOrMeta+Enter");
      await driver.settle(800);
      await requirePlan();
      await driver.press("ControlOrMeta+Shift+ArrowRight");
      await driver.settle(800);
      await requirePlan();
      await driver.press("ControlOrMeta+Enter");
      await driver.settle(1500);
      await requirePlan();
      const expected = { ...before, wall: (before.wall ?? 0) + 1 };
      await expectModel(driver, "keyboard wall placement", expected);
      await undoneInOne(driver, "keyboard wall", before);
    },
  },
  {
    id: "hide-isolate", group: "gaps-editing", german: true, look: "3D still shows what the plan hides",
    async run(driver) {
      const toggle = driver.page.locator('[id*=".show-all"], [data-ui-node-key*=".show-all"]').or(driver.page.getByText(driver.word("showEverything"), { exact: true })).first();
      await driver.idle();
      driver.expect(!(await driver.visible(toggle)), "the show-everything toggle shows while nothing is hidden");
      const all = await driver.picture("plan");
      await pick(driver, SOUTH);
      await driver.press("h");
      await driver.idle();
      await driver.settle(1500);
      const hidden = await driver.changes(all, "plan", "H");
      await pick(driver, WEST);
      await driver.press("j");
      await driver.idle();
      await driver.settle(1500);
      await driver.changes(hidden, "plan", "J");
      await driver.press("Shift+J");
      await driver.settle(1500);
      await driver.restores(all, "plan", "Shift+J");
      await pick(driver, SOUTH);
      await driver.press("h");
      await driver.settle(1500);
      if (!(await driver.visible(toggle))) { await driver.click(driver.byId("framework.window.bimEditPlan.measures.unfold")); await driver.settle(600); }
      driver.expect(await driver.visible(toggle), "no show-everything toggle while a wall is hidden");
      await driver.click(toggle);
      await driver.idle();
      await driver.settle(1500);
      await driver.restores(all, "plan", "the show-everything toggle");
      await pick(driver, SOUTH);
      await driver.press("h");
      await driver.settle(1500);
      await driver.show("world");
    },
  },
  {
    id: "copy-cut-paste", group: "gaps-editing", look: "the ghost follows the pointer and the menu paste stands in place",
    async run(driver) {
      const before = await driver.counts();
      await pick(driver, SOUTH);
      await driver.press("ControlOrMeta+c");
      await driver.hover(on(driver, [5, -2]));
      const still = await driver.underPointer("plan");
      await driver.press("ControlOrMeta+v");
      await driver.hover(on(driver, [5, -2]));
      await driver.changes(still, "plan", "Mod+V shows no ghost", driver.underPointer);
      await driver.click(on(driver, [5, -2]));
      await driver.click(on(driver, [5, -3.5]));
      await driver.press("Escape");
      expectAdded(driver, "two placing clicks", before, await driver.counts(), { wall: 2, opening: 4 });
      await driver.undo(2);
      await expectModel(driver, "after undoing both pastes", before);
      await pick(driver, SOUTH);
      await driver.press("ControlOrMeta+x");
      await driver.settle(1500);
      expectAdded(driver, "Mod+X", before, await driver.counts(), { wall: -1, opening: -2 });
      await undoneInOne(driver, "cut", before);
      await driver.idle();
      await driver.rightClick(on(driver, [5, -3]));
      await driver.click(driver.page.getByRole("menuitem", { name: /(^|\s)Paste Tool(\s|$)/u }).first());
      await driver.settle(1500);
      expectAdded(driver, "context menu Paste", before, await driver.counts(), { wall: 1, opening: 2 });
      await driver.undo();
    },
  },
  {
    id: "duplicate-keys", group: "gaps-editing",
    async run(driver) {
      const before = await driver.counts();
      for (const [name, keys] of [["Mod+D", ["ControlOrMeta+d"]], ["Mod+Shift+V", ["ControlOrMeta+c", "ControlOrMeta+Shift+v"]]] as const) {
        for (const [index, wall] of [SOUTH, WEST].entries()) {
          await pick(driver, wall);
          for (const key of keys) await driver.press(key);
          await driver.settle(1500);
          expectAdded(driver, `${name} allocation ${index + 1}`, before, await driver.counts(), { wall: index + 1 });
        }
        await driver.undo();
        expectAdded(driver, `${name} after undoing the second allocation`, before, await driver.counts(), { wall: 1 });
        await undoneInOne(driver, name, before);
      }
      await pick(driver, SOUTH);
      await driver.properties();
      await driver.click(driver.node("bim-properties.name.input"));
      await driver.press("ControlOrMeta+d");
      await driver.settle(1500);
      await expectModel(driver, "Mod+D in a text field changes the model", before);
    },
  },
  {
    id: "select-all-similar", group: "gaps-editing",
    async run(driver) {
      await driver.idle();
      await driver.press("ControlOrMeta+a");
      await driver.settle(1500);
      const all = await driver.selectedCount();
      driver.expect(all >= WALLS, `Mod+A selects ${all} elements, the storey holds at least ${WALLS} walls`);
      await pick(driver, SOUTH);
      await driver.press("Shift+A");
      await driver.settle(1500);
      const similar = await driver.selectedCount();
      driver.expect(similar === WALLS, `Shift+A on a wall selects ${similar}, the storey has ${WALLS} walls of that type`);
    },
  },
  {
    id: "storey-up-down", group: "gaps-editing", look: "the status line names the content of the storey shown",
    async run(driver) {
      await driver.idle();
      const world = await driver.picture("world");
      const ground = await driver.picture("plan");
      const status = await driver.frame("plan").innerText();
      await driver.press("PageUp");
      await driver.settle(2000);
      await driver.changes(ground, "plan", "PageUp");
      driver.expect((await driver.frame("plan").innerText()) !== status, "PageUp leaves the status line as it was");
      await driver.restores(world, "world", "PageUp in the plan");
      await driver.press("PageDown");
      await driver.settle(2000);
      await driver.restores(ground, "plan", "PageDown");
    },
  },
  {
    id: "new-item-shown", group: "gaps-editing",
    async run(driver) {
      await driver.panel(driver.language === "de" ? "Bibliothek" : "Library", driver.language === "de" ? "Katalog" : "Catalogue");
      for (const [button, kind] of [["Add Material", "Material"], ["Add Property template", "Property template"], ["Add Wall type", "Wall type"]] as const) {
        const before = await rowNames(driver, kind);
        const add = driver.page.getByText(button, { exact: true }).first();
        await add.scrollIntoViewIfNeeded().catch(() => undefined);
        await driver.click(add);
        await driver.settle(1500);
        const added = (await rowNames(driver, kind)).filter((name) => !before.includes(name));
        driver.expect(added.length === 1, `${button} brought ${added.length} new rows`);
        if (added.length === 1) await rowShown(driver, added[0]!, "after it was created");
      }
      await staysPut(driver, "the library");
    },
  },
  {
    id: "picked-item-shown", group: "gaps-editing",
    async run(driver) {
      await driver.panel(driver.word("outliner"), driver.language === "de" ? "Dokument" : "Artifact");
      for (const [point, what] of [[WEST, "wall"], [PARTITION, "wall"], [DOOR, "door"]] as const) {
        await pick(driver, point);
        const chosen: string | null = await driver.page.evaluate(() => document.querySelector<HTMLElement>('[role=treeitem][aria-selected="true"]')?.innerText.trim().split("\n")[0] ?? null, { chosen: true });
        driver.expect(chosen !== null, `the outliner marks nothing for the picked ${what}`);
        if (chosen !== null) await rowShown(driver, chosen, "after it was picked in the plan");
      }
      await staysPut(driver, "the outliner");
    },
  },
  {
    id: "space-on-door", group: "gaps-editing", look: "hand and side step through four orientations",
    async run(driver) {
      await pick(driver, DOOR);
      const seen = [await driver.picture("plan")];
      for (let step = 1; step <= 4; step += 1) {
        await driver.press("Space");
        await driver.settle(1500);
        seen.push(await driver.changes(seen[step - 1]!, "plan", `Space ${step}`));
      }
      driver.expect(await driver.same(seen[0]!, seen[4]!), "four presses of Space do not bring the door back");
      await driver.undo();
      await driver.restores(seen[3]!, "plan", "one undo after the fourth Space");
    },
  },
  {
    id: "space-while-placing", group: "gaps-editing", look: "the placed door and wall match their ghosts",
    async run(driver) {
      const before = await driver.counts();
      await driver.arm("d");
      await driver.hover(on(driver, SOUTH));
      const ghost = await driver.underPointer("plan");
      await driver.press("Space");
      await driver.changes(ghost, "plan", "Space on the door ghost", driver.underPointer);
      await driver.click(on(driver, SOUTH));
      await driver.settle(1500);
      expectAdded(driver, "placing the door", before, await driver.counts(), { opening: 1 });
      await driver.undo();
      await driver.arm("w");
      await driver.click(on(driver, [1, 2]));
      await driver.hover(on(driver, [3, 2]));
      const wall = await driver.underPointer("plan");
      await driver.press("Space");
      await driver.changes(wall, "plan", "Space on the wall ghost", driver.underPointer);
      await driver.click(on(driver, [3, 2]));
      await driver.press("Escape");
      expectAdded(driver, "placing the wall", before, await driver.counts(), { wall: 1 });
      await driver.undo();
    },
  },
  {
    id: "typed-distance", group: "gaps-editing",
    async run(driver) {
      const before = await driver.counts();
      const exported = async (name: string) => JSON.parse((await driver.download(name, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
      let model = await exported("typed-distance-before.json");
      const original = doorAtPointV1(model, ...DOOR);
      let shown = await driver.picture("plan");
      const added: string[] = [];
      let northHost: string | undefined;
      for (const far of [false, true]) {
        await driver.arm("d");
        await driver.hover(on(driver, [5, HOUSE.depth]));
        if (far) { await driver.press("Tab"); await driver.press("Tab"); }
        await driver.enter("0.5");
        expectAdded(driver, far ? "Tab and a typed distance" : "a typed distance", before, await driver.counts(), { opening: far ? 2 : 1 });
        shown = await driver.changes(shown, "plan", "a typed distance draws no door");
        const next = await exported(far ? "typed-distance-far.json" : "typed-distance-near.json");
        const id = addedOpeningV1(model, next);
        const measured = measuredOpeningV1(next, id, 0.5, far);
        if (northHost && measured.host !== northHost) throw Error("Typed doors have different hosts");
        northHost = measured.host;
        for (const [index, prior] of added.entries()) if (measuredOpeningV1(next, prior, 0.5, index === 1).host !== northHost) throw Error("A typed door changed host");
        added.push(id);
        if (Math.hypot(measured.start.x - HOUSE.width, measured.start.y - HOUSE.depth) > 1e-5 || Math.hypot(measured.end.x, measured.end.y - HOUSE.depth) > 1e-5) throw Error("Typed door was not placed on the expected directed north wall");
        model = next;
      }
      await pick(driver, DOOR);
      const placed = await driver.picture("plan");
      await driver.enter("1");
      await driver.changes(placed, "plan", "typing 1 on the selected door");
      expectAdded(driver, "moving the door", before, await driver.counts(), { opening: 2 });
      const edited = await exported("typed-distance-edited.json");
      const moved = measuredOpeningV1(edited, original, 1, false);
      for (const [index, prior] of added.entries()) if (measuredOpeningV1(edited, prior, 0.5, index === 1).host !== northHost) throw Error("A typed door changed host");
      if (moved.host !== model.openings[original].host) throw Error("The edited door changed host");
    },
  },
  {
    id: "sheet-displayed-ceiling-plan", group: "gaps-views", look: "the viewport preview shows the reflected ceiling plan inside its frame before placement",
    async run(driver) {
      const read = async (name: string): Promise<SheetModel> => JSON.parse((await driver.download(name, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
      const before = await read("ceiling-before.json");
      await driver.action("plan", "createEntity", { kind: "Sheet" });
      await driver.action("plan", "createView", { kind: "ceiling-plan", name: "Acceptance ceiling plan" });
      const prepared = await read("ceiling-prepared.json");
      const created = Object.entries(prepared.views).filter(([id, view]) => !(id in before.views) && view.kind === "CeilingPlan" && view.name === "Acceptance ceiling plan");
      if (created.length !== 1) throw Error("The ceiling-plan command did not create its named view");
      await driver.focus("plan");
      if (await driver.selectedCount() !== 0) throw Error("Sheet Place requires no explicit selection");
      await driver.focus("plan");
      const measure = driver.page.locator('[id$="/bim.measure.plan.view"][data-published-value]').first();
      if (!(await driver.visible(measure))) await driver.click(driver.byId("framework.window.bimEditPlan.measures.unfold"));
      await measure.waitFor({ state: "visible", timeout: 30000 });
      const deadline = performance.now() + 30000;
      while (await measure.getAttribute("data-published-value") !== created[0]![0] && performance.now() < deadline) await driver.settle(500);
      if (await measure.getAttribute("data-published-value") !== created[0]![0]) throw Error("The plan window did not publish the created ceiling plan");
      await driver.focus("plan");
      await driver.focus("sheet");
      if (await driver.selectedCount() !== 0) throw Error("Sheet Place requires no explicit selection");
      await driver.focus("sheet");
      const screenshot = await sheetViewportPreviewV1(driver);
      const placed = await read("ceiling-sheet.json");
      ceilingSheetViewportV1(before, prepared, placed, placed);
      await driver.boot();
      await openFile(driver, join(driver.out, "ceiling-sheet.json"));
      const dialog = openWith(driver);
      if (await dialog.waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false)) {
        await chooseBim(driver, dialog);
        await dialog.waitFor({ state: "hidden", timeout: 10000 });
      }
      const until = performance.now() + 60000;
      const walls = Object.keys(placed.walls).length;
      let restored = 0;
      do { restored = (await driver.counts()).wall ?? 0; if (restored === walls) break; await driver.settle(500); } while (performance.now() < until);
      if (!walls || restored !== walls) throw Error("The saved sheet model did not reopen");
      const reopened = await read("ceiling-reopened.json");
      ceilingSheetViewportV1(before, prepared, placed, reopened);
      return screenshot;
    },
  },
  {
    id: "outliner-open-view", group: "gaps-views", look: "the raised window shows the view named in the row",
    async run(driver) {
      await marker(driver, "Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5]);
      await driver.action("plan", "createEntity", { kind: "Sheet" });
      await closeWindow(driver, "section");
      await driver.panel(driver.word("outliner"));
      const rows = driver.page.getByRole("button", { name: "Open view", exact: true });
      const count = await rows.count();
      driver.expect(count >= 2, `the outliner offers Open view ${count} times, a section and a sheet or plan view need two`);
      for (let index = 0; index < count; index += 1) {
        await driver.click(rows.nth(index));
        await driver.settle(2000);
      }
      driver.expect(await driver.visible(driver.surface("section")), "Open view did not bring back the closed section window");
    },
  },
  {
    id: "beam-curtain-handles", group: "gaps-views", look: "the dragged end follows the pointer and snaps",
    async run(driver) {
      for (const [key, name, from, to] of [["b", "beam", [1, 2], [3, 2]], ["u", "curtain wall", [6, 2], [9, 2]]] as const) {
        await driver.arm(key);
        await driver.click(on(driver, [...from]));
        await driver.click(on(driver, [...to]));
        await pick(driver, [(from[0] + to[0]) / 2, from[1]]);
        const before = await driver.picture("plan");
        await driver.drag(on(driver, [...to]), on(driver, [to[0], 4]));
        await driver.changes(before, "plan", `dragging the end of the ${name}`);
        await driver.undo();
        await driver.restores(before, "plan", `one undo of the ${name} drag`);
      }
    },
  },
  {
    id: "stair-ramp-handles", group: "gaps-views", look: "the stair moves its foot, then turns; the ramp is reshaped",
    async run(driver) {
      await driver.arm("t");
      await driver.enter("5, 1");
      await driver.enter("9, 1");
      await driver.arm("Shift+T");
      await driver.enter("1, 4");
      await driver.enter("3, 4");
      await driver.press("Enter");
      for (const [name, select, from, to] of [["stair foot", [7, 1], [5, 1], [5, 2]], ["stair direction", [7, 1], [9, 1], [8, 2]], ["ramp point", [2, 4], [3, 4], [3, 5]]] as const) {
        await pick(driver, [...select]);
        const before = await driver.picture("plan");
        await driver.drag(on(driver, [...from]), on(driver, [...to]));
        await driver.changes(before, "plan", `dragging the ${name}`);
        await driver.undo();
        await driver.restores(before, "plan", `one undo of the ${name} drag`);
      }
    },
  },
  {
    id: "markers-open-views", group: "gaps-views", look: "each marker carries its name and the section window shows the view that was double clicked",
    async run(driver) {
      const views: Buffer[] = [];
      for (const [key, from, to, hit] of [["Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5], [-0.6, 3.5]], ["Alt+E", [1, -2], [9, -2], [5, -2]]] as const) {
        const before = await driver.counts();
        await marker(driver, key, [...from], [...to]);
        expectAdded(driver, `${key} draws a view`, before, await driver.counts(), { view: 1 });
        await closeWindow(driver, "section");
        await driver.press("v");
        await driver.doubleClick(on(driver, [...hit]));
        await driver.settle(2500);
        driver.expect(await driver.visible(driver.surface("section")), `a double click on the ${key} marker did not open the section window`);
        if (await driver.visible(driver.surface("section"))) views.push(await driver.picture("section"));
      }
      driver.expect(views.length < 2 || !(await driver.same(views[0]!, views[1]!)), "both markers show the same view");
    },
  },
  {
    id: "snap-toggles", group: "gaps-views", german: true, look: "no endpoint snap mark while the toggle is off",
    async run(driver) {
      const toggle = driver.page.getByRole("button", { name: driver.word("endpoint"), exact: true }).first();
      const open = async (window: Window) => {
        await driver.arm("w", window);
        if (!(await driver.visible(toggle))) await driver.click(driver.byId(`framework.window.${window === "plan" ? "bimEditPlan" : "bimEditWorld"}.utilityBar.unfold`));
      };
      const pressed = () => toggle.getAttribute("aria-pressed");
      await open("plan");
      await driver.hover(on(driver, [0, 0]));
      const snapped = await driver.underPointer("plan");
      await driver.click(toggle);
      await driver.settle(1000);
      driver.expect((await pressed()) === "false", "the Endpoint toggle does not show as off");
      await driver.hover(on(driver, [0, 0]));
      await driver.changes(snapped, "plan", "switching Endpoint off keeps the snap mark", driver.underPointer);
      await open("world");
      driver.expect((await pressed()) === "false", "the 3D window shows Endpoint on while the plan switched it off");
      await driver.reload();
      await open("plan");
      driver.expect((await pressed()) === "false", "the reload forgot the switched-off Endpoint toggle");
      await driver.click(toggle);
      await driver.settle(1000);
      driver.expect((await pressed()) === "true", "Endpoint does not come back on");
    },
  },
  {
    id: "argument-pickers", group: "gaps-views",
    async run(driver) {
      await driver.arm("Shift+S");
      const offer = driver.page.getByText(driver.word("createSlabType"), { exact: true }).first();
      if (await driver.visible(offer)) await driver.click(offer);
      await driver.click(on(driver, [2, 2]));
      await driver.settle(1500);
      for (const [title, id, argument, partial, long] of [["Rename", "renameEntity", "id", "Wall", true], ["Attach to Roof", "attachWalls", "target", "Slab", false]] as const) {
        await pick(driver, SOUTH);
        await driver.press("ControlOrMeta+p");
        await driver.type(title);
        await driver.press("Enter");
        const field = driver.page.locator(`[id$=".${id}.arg.${argument}.input"], [id$=".${id}-${argument}"]`).first();
        driver.expect(await driver.visible(field), `${title} shows no field for its element argument`);
        if (!(await driver.visible(field))) continue;
        if (long) driver.expect(/\S/u.test(await field.innerText().catch(() => field.inputValue())), `${title} does not preselect the current selection`);
        await driver.click(field);
        const options = driver.page.getByRole("option");
        const names: string[] = await options.allInnerTexts();
        driver.expect(names.length > 0, `${title} offers no element`);
        driver.expect(!names.some((name) => /^[a-z]+(-[a-z0-9]+)*[-_][0-9a-f]{4,}$/u.test(name.trim())), `${title} offers raw ids: ${names.slice(0, 3).join(", ")}`);
        if (long) driver.expect(names.length >= 9 && (await driver.visible(driver.page.getByRole("searchbox").or(driver.page.getByRole("combobox")).first())), `${title} offers ${names.length} rows and no search`);
        await driver.type(partial);
        const found: string[] = await options.allInnerTexts();
        driver.expect(found.length > 0 && found.every((name) => name.toLowerCase().includes(partial.toLowerCase())), `typing ${partial} does not narrow the list of ${title}`);
        await driver.press("Escape");
        await driver.press("Escape");
      }
    },
  },
  {
    id: "grouping", group: "gaps-groups", german: true,
    async run(driver) {
      const before = await driver.counts();
      await pick(driver, INNER);
      await driver.clickWith("Shift", on(driver, PARTITION));
      await driver.press("ControlOrMeta+g");
      await driver.settle(2000);
      const grouped = async (what: string) => {
        await pick(driver, INNER);
        const count = await driver.selectedCount();
        driver.expect(count === 2, `${what}: a click on one member selects ${count} elements, the group holds 2`);
      };
      await grouped("after Mod+G");
      await driver.doubleClick(on(driver, INNER));
      await driver.settle(1500);
      await driver.click(on(driver, PARTITION));
      await driver.settle(1000);
      const inside = await driver.selectedCount();
      driver.expect(inside === 1, `inside the group a click selects ${inside} elements, not the one member`);
      await driver.press("ControlOrMeta+x");
      await driver.settle(1500);
      const cut = await driver.counts();
      driver.expect((before.wall ?? 0) - (cut.wall ?? 0) === 1, `cut inside the group removes ${(before.wall ?? 0) - (cut.wall ?? 0)} walls, not 1`);
      await driver.undo();
      await expectModel(driver, "one undo of the cut inside the group", before);
      await grouped("after Escape");
      await driver.press("ControlOrMeta+Shift+g");
      await driver.settle(2000);
      await pick(driver, INNER);
      const freed = await driver.selectedCount();
      driver.expect(freed === 1, `after Mod+Shift+G a click selects ${freed} elements`);
    },
  },
  {
    id: "section-keyboard-dimension", group: "gaps-annotations", german: true,
    async run(driver) {
      await marker(driver, "Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5]);
      const before = await driver.counts();
      const requireSection = await keyboardSurface(driver, "section");
      await driver.press("Shift+D");
      await driver.settle(800);
      const prompt = (await driver.frame("section").locator('[data-slot="window-tool-announcement"]').first().innerText()).trim();
      if (!/^(Click the points to measure|Zu bemaßende Punkte anklicken)$/u.test(prompt)) throw new Error(`dimension tool did not announce its points: ${prompt}`);
      await requireSection();
      await driver.press("ControlOrMeta+ArrowRight");
      await driver.settle(800);
      await requireSection();
      await driver.press("ControlOrMeta+Enter");
      await driver.settle(800);
      await requireSection();
      await driver.press("ControlOrMeta+Shift+ArrowRight");
      await driver.settle(800);
      await requireSection();
      await driver.press("ControlOrMeta+Enter");
      await driver.settle(800);
      await requireSection();
      await driver.press("ControlOrMeta+Shift+ArrowUp");
      await driver.settle(800);
      await requireSection();
      await driver.press("ControlOrMeta+Enter");
      await driver.settle(1500);
      await requireSection();
      expectAdded(driver, "keyboard Section dimension", before, await driver.counts(), { dimension: 1 });
      await undoneInOne(driver, "keyboard Section dimension", before);
    },
  },
  {
    id: "section-annotations", group: "gaps-annotations", look: "the dimension and the note read well in the section and on the sheet",
    async run(driver) {
      await marker(driver, "Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5]);
      const before = await driver.counts();
      const empty = await driver.picture("section");
      await driver.arm("Shift+D", "section");
      await driver.click(await driver.within("section", 0.35, 0.6));
      await driver.click(await driver.within("section", 0.65, 0.6));
      await driver.press("Enter");
      await driver.click(await driver.within("section", 0.5, 0.72));
      await driver.arm("Shift+N", "section");
      await driver.click(await driver.within("section", 0.5, 0.3));
      await driver.idle();
      await driver.settle(2000);
      expectAdded(driver, "dimension and note in the section", before, await driver.counts(), { dimension: 1, "text-note": 1 });
      await driver.changes(empty, "section", "the section draws neither the dimension nor the note");
      await driver.action("plan", "createEntity", { kind: "Sheet" });
      await driver.arm("Shift+V", "sheet");
      const view = driver.page.locator('[id*="bim.option.viewport.view"]').first();
      if (await driver.visible(view)) {
        await driver.click(view);
        const section = driver.page.getByRole("option", { name: /Section|Schnitt/u }).first();
        if (await driver.visible(section)) await driver.click(section);
      }
      await driver.click(await driver.within("sheet", 0.5, 0.5));
      await driver.settle(3000);
      const svg = await driver.download("Sheet.svg", () => driver.action("sheet", "exportSheets", { format: "svg" }));
      driver.expect(svg.toString("utf8").includes("Text note"), "the exported sheet does not carry the note of the section");
    },
  },
  {
    id: "text-edit", group: "gaps-annotations", german: true, look: "the field stands where the text is and the drawing shows the new text",
    async run(driver) {
      const field = driver.page.locator("[data-text-edit]").first();
      const drawn = async () => { await driver.idle(); await driver.settle(1000); return driver.picture("plan"); };
      const open = async (point: Point, what: string) => {
        await driver.idle();
        await driver.press("v");
        await driver.doubleClick(on(driver, point));
        await driver.settle(1500);
        const there = await driver.visible(field);
        driver.expect(there, `a double click on the ${what} opens no field`);
        if (there) driver.expect(Boolean(await field.getAttribute("aria-label")), `the field of the ${what} has no accessible name`);
        return there;
      };
      const replace = async (text: string) => { await driver.press("ControlOrMeta+a"); await driver.type(text); };
      const NOTE: Point = [7, 5], ROOM: Point = [2, 3], TAG: Point = [1, 0];
      for (const [key, point] of [["Shift+N", NOTE], ["p", ROOM], ["Shift+G", TAG]] as const) {
        await driver.arm(key);
        await driver.click(on(driver, point));
        await driver.settle(1500);
      }
      for (const [what, point] of [["note", NOTE], ["room name", ROOM], ["tag", TAG]] as const) {
        const before = await drawn();
        if (!(await open(point, what))) continue;
        await replace("Accepted");
        await driver.press("Enter");
        await driver.settle(1500);
        driver.expect(!(await driver.visible(field)), `Enter leaves the field of the ${what} open`);
        const after = await drawn();
        driver.expect(!(await driver.same(before, after)), `Enter does not change the ${what}`);
        await driver.undo();
        driver.expect(await driver.same(before, await drawn()), `one undo does not bring the old ${what} back`);
        if (!(await open(point, what))) continue;
        await replace("Thrown away");
        await driver.press("Escape");
        await driver.settle(1500);
        driver.expect(await driver.same(before, await drawn()), `Escape changes the ${what}`);
        if (!(await open(point, what))) continue;
        await replace("Elsewhere");
        await driver.click(on(driver, [8, 2]));
        await driver.settle(1500);
        driver.expect(!(await driver.visible(field)), `a click elsewhere leaves the field of the ${what} open`);
        driver.expect(!(await driver.same(before, await drawn())), `a click elsewhere does not commit the ${what}`);
        await driver.undo();
      }
      const LINE: Point = [5, -1];
      await driver.arm("Shift+D");
      await driver.click(on(driver, [0, 0]));
      await driver.click(on(driver, [HOUSE.width, 0]));
      await driver.press("Enter");
      await driver.click(on(driver, LINE));
      await driver.idle();
      await driver.press("v");
      await driver.doubleClick(on(driver, LINE));
      await driver.page.getByText(/only measures|misst nur/u).first().waitFor({ state: "visible", timeout: NOTICE_MS });
      driver.expect(!(await driver.visible(field)), "an unlocked dimension opens a field");
      await pick(driver, [3, -1]);
      await driver.properties();
      await driver.click(driver.node("bim-properties.lock.input"));
      await replace(String(HOUSE.width));
      await driver.press("Enter");
      await driver.settle(1500);
      if (await open(LINE, "locked dimension")) {
        driver.expect(Number((await field.inputValue()).replace(",", ".")) === HOUSE.width, `the locked dimension opens with ${await field.inputValue()}`);
        await driver.press("Escape");
      }
    },
  },
  {
    id: "dimension-follows", group: "gaps-annotations", look: "value in Properties and in the drawing are the new distance",
    async run(driver) {
      await driver.arm("Shift+D");
      await driver.click(on(driver, [0, 4.5]));
      await driver.click(on(driver, INNER));
      await driver.press("Enter");
      await driver.click(on(driver, [2, 5]));
      await driver.idle();
      await driver.press("v");
      await driver.drag(on(driver, INNER), on(driver, [5, 4.5]));
      await pick(driver, [1, 5]);
      const values = async () => (await driver.page.locator('[data-ui-node-key^="bim-properties"], [id*="/bim-properties"]').allInnerTexts()).join("\n");
      await driver.properties();
      await driver.settle(1500);
      const moved = await values();
      const drawing = await driver.picture("plan");
      await driver.undo();
      const back = await values();
      driver.expect(back !== moved, "Properties of the selected dimension keeps the old value after its wall moved back");
      await driver.changes(drawing, "plan", "the drawn dimension keeps the old value");
      await driver.press("ControlOrMeta+Shift+z");
      await driver.settle(1500);
      driver.expect((await values()) === moved, "redo does not bring the value in Properties back without reselecting");
    },
  },
  {
    id: "viewport-move", group: "gaps-annotations", look: "the dragged view is visible at the drop point while the other viewport remains in place",
    async run(driver) {
      await marker(driver, "Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5]);
      await driver.action("plan", "createEntity", { kind: driver.language === "de" ? "Blatt" : "Sheet" });
      for (const spot of [0.25, 0.75]) {
        await driver.arm("Shift+V", "sheet");
        await driver.click(await driver.within("sheet", spot, 0.45));
        await driver.settle(3000);
      }
      await driver.idle();
      await driver.press("v");
      const from = await driver.within("sheet", 0.25, 0.45);
      const other = () => driver.part("sheet", 0.6, 0.3, 0.9, 0.6);
      await driver.click(from);
      const untouched = await other();
      const all = await driver.picture("sheet");
      const screenshot = "00-viewport-drag-preview.png";
      const ms = await driver.visibleAfterRelease("sheet", async () => driver.drag(from, await driver.within("sheet", 0.25, 0.75), async () => {
        await driver.changes(all, "sheet", "the viewport drawing follows the drag before release", driver.underPointer);
        await driver.page.screenshot({ path: join(driver.out, screenshot) });
      }));
      driver.expect(ms !== null, "the moved viewport never became visible");
      if (ms !== null) {
        driver.note(`measured ${Math.round(ms)} ms until the moved viewport was visible`);
        driver.expect(ms < VISIBLE_MS, `the moved viewport was visible after ${Math.round(ms)} ms, target under ${VISIBLE_MS} ms`);
      }
      await driver.changes(all, "sheet", "dragging the viewport");
      driver.expect(await driver.same(untouched, await other()), "the drawing of the other viewport changed");
      return screenshot;
    },
  },
  {
    id: "context-pick", group: "gaps-groups",
    async run(driver) {
      await groupWalls(driver);
      const before = await driver.counts();
      await pointing(driver, "right click", driver.rightClick);
      for (const key of ["Shift+F10", "ContextMenu"]) {
        await pick(driver, WEST);
        await driver.press(key);
        await menuOpens(driver, key);
        await selected(driver, key, 1);
      }
      await driver.arm("w");
      const status = () => driver.frame("plan").locator('[data-slot="window-tool-announcement"]').first().innerText();
      const idle = await status();
      await driver.rightClick(on(driver, WEST));
      await menuOpens(driver, "right click with the wall tool");
      await selected(driver, "right click with the wall tool", 1);
      driver.expect((await status()) === idle, "a right click started a wall chain");
      await driver.click(on(driver, [1, 2]));
      const chain = await status();
      await driver.rightClick(on(driver, WEST));
      await menuOpens(driver, "right click inside a wall chain");
      await selected(driver, "right click inside a wall chain", 1);
      driver.expect((await status()) === chain, "a right click moved the wall chain on");
      await driver.click(on(driver, [3, 2]));
      await driver.press("Escape");
      expectAdded(driver, "the chain after the right click", before, await driver.counts(), { wall: 1 });
      await driver.undo();
      await expectModel(driver, "the right clicks changed the model", before);
    },
  },
  {
    id: "plan-menu", group: "gaps-groups",
    async run(driver) {
      const before = await driver.counts();
      const entry = (name: string) => driver.page.getByRole("menuitem", { name: new RegExp(`(^|\\s)${name}(\\s|$)`, "u") }).first();
      const open = async (at: Point, what: string) => { await driver.rightClick(at); await menuOpens(driver, what); };
      await driver.idle();
      await open(on(driver, WEST), "right click on a wall");
      for (const name of ["Move Tool", "Rotate Tool", "Copy Tool", "Mirror Tool", "Duplicate", "Group", "Ungroup", "Select All of This Type", "Isolate Elements", "Hide Elements", "Show All Elements", "Paste Tool", "Paste in Place", "Delete Selection"]) driver.expect(await driver.visible(entry(name)), `the menu of a wall offers no ${name}`);
      await driver.click(entry("Duplicate"));
      await driver.settle(1500);
      expectAdded(driver, "Duplicate", before, await driver.counts(), { wall: 1 });
      await driver.undo();
      await pick(driver, WEST);
      await driver.press("ControlOrMeta+c");
      await open(on(driver, [2, 3]), "right click on empty ground");
      await driver.click(entry("Paste in Place"));
      await driver.settle(1500);
      expectAdded(driver, "Paste in Place", before, await driver.counts(), { wall: 1 });
      await driver.undo();
      await driver.idle();
      await open(on(driver, WEST), "right click before deleting");
      await driver.click(entry("Delete Selection"));
      await driver.settle(1500);
      expectAdded(driver, "Delete Selection", before, await driver.counts(), { wall: -1 });
      await driver.undo();
      await expectModel(driver, "the menu commands did not undo", before);
    },
  },
  {
    id: "context-pick-touch", group: "gaps-groups",
    async run(driver) {
      await groupWalls(driver);
      const before = await driver.counts();
      await driver.press("v");
      await pointing(driver, "long press", driver.longPress);
      await expectModel(driver, "a long press placed or changed something", before);
    },
  },
  {
    id: "context-pick-views", group: "gaps-groups", look: "the 3D pan moved the view; section and sheet open their menus where pointed",
    async run(driver) {
      await groupWalls(driver);
      await driver.show("world");
      await driver.press("v");
      const spots = new Map<number, Point>();
      for (const fx of [0.5, 0.4, 0.6, 0.3, 0.7]) for (const fy of [0.5, 0.4, 0.6]) {
        if (spots.has(1) && spots.has(2)) break;
        const spot = await driver.within("world", fx, fy);
        await driver.press("Escape");
        await driver.click(spot);
        await driver.settle(500);
        const count = await driver.selectedCount();
        if (!spots.has(count)) spots.set(count, spot);
      }
      const [group, single] = [spots.get(2), spots.get(1)];
      driver.expect(Boolean(group && single), "no click in the 3D window found both the grouped wall and another solid");
      if (group && single) {
        const empty = await driver.within("world", 0.03, 0.08);
        for (const [how, point] of [["right click", driver.rightClick], ["long press", driver.longPress]] as const) {
          await driver.press("Escape");
          for (const [what, spot, count] of [["a grouped solid", group, 2], ["a selected solid", group, 2], ["another solid", single, 1], ["empty space", empty, 1]] as const) {
            await point(spot);
            await menuOpens(driver, `3D ${how} on ${what}`);
            await selected(driver, `3D ${how} on ${what}`, count);
          }
        }
        const view = await driver.picture("world");
        await driver.rightDrag(await driver.within("world", 0.4, 0.5), await driver.within("world", 0.6, 0.6));
        driver.expect(!(await driver.visible(driver.page.getByRole("menu").first())), "a right drag opens a menu");
        await selected(driver, "right drag", 1);
        await driver.changes(view, "world", "a right drag does not pan");
      }
      await marker(driver, "Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5]);
      await driver.action("plan", "createEntity", { kind: driver.language === "de" ? "Blatt" : "Sheet" });
      for (const window of ["section", "sheet"] as const) {
        await pick(driver, WEST);
        await driver.show(window);
        await driver.rightClick(await driver.within(window, 0.5, 0.5));
        await menuOpens(driver, `right click in the ${window}`);
        await selected(driver, `right click in the ${window}`, 1);
      }
    },
  },
  {
    id: "hidden-group-cut", group: "gaps-groups", look: "the notice names the closed window",
    async run(driver) {
      const before = await driver.counts();
      await pick(driver, INNER);
      await driver.clickWith("Shift", on(driver, PARTITION));
      await driver.press("ControlOrMeta+g");
      await driver.settle(1500);
      await pick(driver, INNER);
      await driver.press("h");
      await driver.settle(1500);
      await closeWindow(driver, "plan");
      driver.expect(!(await driver.visible(driver.surface("plan"))), "the plan window did not close");
      const cut = async () => {
        await driver.rightClick(await driver.within("world", 0.5, 0.5));
        await driver.click(driver.page.getByRole("menuitem", { name: /^(Cut|Ausschneiden)$/u }).first());
        await driver.settle(2000);
      };
      await cut();
      const notice = driver.page.getByText(/hidden in view|ausgeblendete Elemente/u).first();
      await notice.waitFor({ state: "visible", timeout: NOTICE_MS });
      driver.expect(/Plan|Grundriss/u.test(await notice.innerText()), `the notice does not name the window: ${await notice.innerText()}`);
      await driver.press("ControlOrMeta+p");
      await driver.type("Show All Elements");
      await driver.press("Enter");
      await driver.settle(1500);
      await cut();
      expectAdded(driver, "cut after Show All Elements", before, await driver.counts(), { wall: -2 });
    },
  },
  {
    id: "section-pick", group: "gaps-views", look: "hover outlines what lies under the pointer, the selected column shows its base and top handles",
    async run(driver) {
      await driver.arm("c");
      await driver.click(on(driver, [7, 2]));
      await driver.click(on(driver, [7, 5]));
      await driver.arm("p");
      await driver.click(on(driver, [2, 3]));
      await driver.idle();
      await marker(driver, "Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5]);
      const before = await driver.counts();
      await driver.show("section");
      await driver.press("v");
      const spots = await probe(driver, "section", SECTION_KINDS);
      for (const kind of SECTION_KINDS) driver.expect(spots.has(kind), `no click in the section picked a ${kind.toLowerCase()}`);
      const wall = spots.get("Wall");
      if (!wall) return;
      for (const [kind, spot] of spots) {
        await driver.press("Escape");
        const parked = await driver.picture("section");
        await driver.hover(spot);
        driver.expect(!(await driver.same(parked, await driver.underPointer("section"))), `hover lights nothing on the ${kind.toLowerCase()}`);
      }
      const other = spots.get("Door") ?? spots.get("Column");
      const click = async (spot: Point) => { await driver.press("Escape"); await driver.click(spot); await driver.settle(800); };
      if (other) {
        await click(wall);
        await driver.clickWith("Shift", other);
        await selected(driver, "Shift+click", 2);
        await driver.clickWith("ControlOrMeta", other);
        await selected(driver, "Mod+click", 1);
      }
      const [left, top, right, bottom] = [await driver.within("section", 0.1, 0.3), await driver.within("section", 0.1, 0.3), await driver.within("section", 0.9, 0.85), await driver.within("section", 0.9, 0.85)];
      await driver.press("Escape");
      await driver.drag(left, right);
      const inside = await driver.selectedCount();
      driver.expect(inside >= 3, `a box drawn left to right around everything selects ${inside} elements`);
      await driver.press("Escape");
      await selected(driver, "Escape", 0);
      await driver.drag([bottom[0], wall[1] + 10], [wall[0] - 10, wall[1] - 10]);
      const touched = await driver.selectedCount();
      driver.expect(touched >= 1, "a box drawn right to left across the wall selects nothing");
      await driver.click(top);
      await selected(driver, "a click on empty space", 0);
      await click(wall);
      await driver.press("Delete");
      await driver.settle(1500);
      expectAdded(driver, "Delete", before, await driver.counts(), { wall: -1 });
      await undoneInOne(driver, "Delete in the section", before);
      await driver.show("section");
      await click(wall);
      await driver.press("ControlOrMeta+d");
      await driver.settle(1500);
      expectAdded(driver, "Mod+D", before, await driver.counts(), { wall: 1 });
      await undoneInOne(driver, "Mod+D in the section", before);
      await driver.show("section");
      await driver.press("Escape");
      await driver.rightClick(wall);
      await driver.settle(800);
      for (const entry of ["Duplicate", "Paste in Place", "Delete"]) driver.expect(await driver.visible(driver.page.getByRole("menuitem", { name: new RegExp(entry, "iu") }).first()), `the menu of an element in the section offers no ${entry}`);
      await driver.press("Escape");
      await selected(driver, "right click in the section", 1);
      if (spots.has("Column")) await click(spots.get("Column")!);
      if (spots.has("Door")) {
        const door = spots.get("Door")!;
        await click(door);
        const name = await selectedName(driver);
        await driver.press("h");
        await driver.settle(1500);
        await click(door);
        driver.expect((await selectedName(driver)) !== name, "a hidden element can still be picked");
        await driver.press("Shift+J");
      }
      await driver.idle();
      await driver.show("plan");
      await pick(driver, WEST);
      await driver.clickWith("Shift", on(driver, INNER));
      await driver.press("ControlOrMeta+g");
      await driver.settle(1500);
      await driver.show("section");
      const walls = await probe(driver, "section", ["Never"]);
      driver.expect(walls.size > 0, "nothing can be picked once walls are grouped");
      let grouped: Point | null = null;
      for (const fx of [0.2, 0.34, 0.41, 0.48, 0.62, 0.76]) {
        const spot = await driver.within("section", fx, 0.55);
        await click(spot);
        if ((await driver.selectedCount()) === 2) { grouped = spot; break; }
      }
      driver.expect(grouped !== null, "no click in the section selects the whole group");
      if (grouped) {
        await driver.doubleClick(grouped);
        await driver.settle(1500);
        await selected(driver, "double click on a group member", 1);
        await click(grouped);
        await selected(driver, "after Escape left the group", 2);
      }
    },
  },
  {
    id: "sheet-pick-hint", group: "gaps-views", german: true, look: "the menu says that sheets select viewports and notes only",
    async run(driver) {
      await driver.action("plan", "createEntity", { kind: driver.language === "de" ? "Blatt" : "Sheet" });
      await driver.show("sheet");
      await driver.press("v");
      await driver.rightClick(await driver.within("sheet", 0.5, 0.5));
      await driver.settle(800);
      const hint = driver.page.getByRole("menuitem", { name: /Sheets select viewports and notes only|Auf Plänen lassen sich nur Ansichtsfenster und Notizen wählen/u }).first();
      driver.expect(await driver.visible(hint), "the sheet menu has no row saying what a sheet selects");
      if (await driver.visible(hint)) driver.expect((await hint.getAttribute("aria-disabled")) === "true", "that row is not disabled");
      await driver.press("Escape");
    },
  },

  {
    id: "surface-role-round-trip", group: "gaps-files", german: true,
    async run(driver) {
      const selector = (role: "editor" | "viewer") => driver.page.locator(`[id="playground.navbar.roles.${role}"]`).first();
      const active = (role: "editor" | "viewer") => driver.page.locator(`[id="playground.navbar.roles.${role}"][aria-pressed="true"][data-app-id="s.bim.model@1/*#${role}"]`).first();
      const viewerPlan = driver.page.locator(pagesWindowSurface("bim-view-plan")).first();
      let capture = 0;
      await active("editor").waitFor({ state: "visible", timeout: 60000 });
      await roleRoundTripV1({
        identity: () => activeLibraryDocumentV1(driver),
        snapshot: async () => JSON.parse((await driver.download(`role-${driver.language}-${++capture}.json`, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8")),
        role: async role => { await driver.click(selector(role)); await active(role).waitFor({ state: "visible", timeout: 60000 }); },
        viewer: async wallIds => {
          await viewerPlan.waitFor({ state: "visible", timeout: 60000 });

          const selector = pagesWindowSurface("bim-view-world");
          const expression = `(${JSON.stringify(wallIds)}).some(id => (${pagesWorldDrawReceipt})(${JSON.stringify(selector)}, id, document, true))`;
          const handle = await driver.page.waitForFunction(expression, undefined, { polling: 500, timeout: 60000 });
          await handle.dispose();

          const box = await viewerPlan.boundingBox();
          if (!box) throw Error("The viewer plan has no surface");
          await driver.click([box.x + box.width * 0.96, box.y + box.height * 0.2]);
          await driver.press("w");
          await driver.settle(500);
          const editorControls = driver.page.locator('[id="action.armWall"], [id^="command."][id$=".armWall"], [id="bim-view-plan.entry"], [data-surface-id*="bim-edit-"]');
          if (await editorControls.locator("visible=true").count()) throw Error("The viewer exposes a wall editing control");
        },
        edit: async () => {
          await driver.show("plan"); await driver.focus("plan"); await driver.makeRoom();
          await driver.arm("w"); await driver.enter("0, -3"); await driver.enter("4<0"); await driver.idle(); await driver.settle(1500);
        },
        undo: async () => { await driver.focus("plan"); await driver.undo(); },
      });
    },
  },
  {
    id: "open-with", group: "gaps-files", look: "the BIM editor shows the model with the import note in its issues",
    async run(driver) {
      const before = await driver.counts();
      await exportModel(driver, "Open-With.ifc");
      const path = join(driver.out, "Open-With.ifc");
      const dialog = openWith(driver);
      await openFile(driver, path);
      await dialog.waitFor({ state: "visible", timeout: 60000 });
      driver.expect((await dialog.getByRole("radio").count()) === 2, "the dialog does not offer the BIM editor and the IFC editor");
      for (let index = 0; index < 6; index += 1) {
        await driver.press("Tab");
        driver.expect((await dialog.locator(":focus").count()) === 1, `Tab ${index + 1} leaves the dialog`);
      }
      await driver.press("Escape");
      await dialog.waitFor({ state: "hidden", timeout: 10000 });
      await expectModel(driver, "Escape still opened the file", before);
      await openFile(driver, path);
      await dialog.waitFor({ state: "visible", timeout: 60000 });
      await chooseBim(driver, dialog);
      await dialog.waitFor({ state: "hidden", timeout: 10000 });
      await driver.settle(10000);
      await driver.show("plan");
      const opened = await driver.counts();
      driver.expect(opened.wall === before.wall, `the opened model has ${opened.wall ?? 0} walls, the exported one ${before.wall ?? 0}`);
      await driver.panel(driver.word("issues"), driver.word("inspection"));
    },
  },
  {
    id: "wall-axis-locale-reload", group: "gaps-files", german: true,
    async run(driver) {
      await wallAxisRoundTripV1({
        read: async name => JSON.parse((await driver.download(name, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8")),
        edit: async text => {
          await pick(driver, SOUTH);
          await driver.properties();
          const field = driver.node("bim-properties.axis.input");
          await field.waitFor({ state: "visible", timeout: 10000 });
          await driver.click(field);
          await field.fill(text);
          await driver.press("Enter");
          await driver.settle(2500);
        },
        reload: () => driver.reload(),
      }, driver.language);
    },
  },
  {
    id: "open-native-json", group: "gaps-files",
    async run(driver) {
      const inventory = (bytes: Buffer) => {
        const { walls } = JSON.parse(bytes.toString("utf8")) as { walls: Record<string, { name: string; axis: unknown }> };
        return Object.keys(walls).sort().map(id => [id, walls[id]!.name, walls[id]!.axis]);
      };
      const download = (name: string) => driver.download(name, () => driver.action("plan", "exportModel", { format: "json" }));
      const name = "Open-Native.json";
      const before = inventory(await download(name));
      if (!before.length) throw Error("The native export contains no walls");
      await driver.boot();
      if ((await driver.counts()).wall) throw Error("The new document contains walls before opening the native export");
      await openFile(driver, join(driver.out, name));
      const dialog = openWith(driver);
      if (await dialog.waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false)) {
        await chooseBim(driver, dialog);
        await dialog.waitFor({ state: "hidden", timeout: 10000 });
      }
      const deadline = performance.now() + 60000;
      let walls = 0;
      do {
        walls = (await driver.counts()).wall ?? 0;
        if (walls === before.length) break;
        await driver.settle(500);
      } while (performance.now() < deadline);
      driver.expect(walls === before.length, `File > Open showed ${walls} walls, the native export contains ${before.length}`);
      if (walls === before.length) {
        const after = inventory(await download("Opened-Native.json"));
        driver.expect(JSON.stringify(after) === JSON.stringify(before), "File > Open changed native wall identity, names or axes");
      }
    },
  },
  {
    id: "bcf-import", group: "gaps-files", german: true, look: "the notice counts the imported issues and the Issues panel lists them",
    async run(driver) {
      const button = driver.node("bim-issues.import");
      const bring = () => driver.chooseFile(resolve(process.env.BIM_SOURCE_ROOT ?? process.cwd(), BCF), () => driver.click(button));
      const notice = driver.page.getByText(/(\d+) (issues imported|Anliegen importiert), (\d+) (skipped|übersprungen)\./u).first();
      await driver.idle();
      await driver.panel(driver.word("issues"), driver.word("inspection"));
      driver.expect(await driver.visible(button), "the Issues panel offers no Import BCF button");
      await bring();
      await notice.waitFor({ state: "visible", timeout: NOTICE_MS * 4 });
      const imported = Number(/(\d+) /u.exec(await notice.innerText())?.[1] ?? 0);
      driver.expect(imported > 0, `the notice reports ${imported} imported issues`);
      await driver.settle(3000);
      await bring();
      await driver.page.getByText(/Nothing to import|Nichts zu importieren/u).first().waitFor({ state: "visible", timeout: NOTICE_MS * 4 });
    },
  },
  {
    id: "ifc-export-groups-notes", group: "gaps-files",
    async run(driver) {
      await pick(driver, INNER);
      await driver.clickWith("Shift", on(driver, PARTITION));
      await driver.press("ControlOrMeta+g");
      await driver.settle(1500);
      await marker(driver, "Shift+E", [-1, 3.5], [HOUSE.width + 1, 3.5]);
      await driver.arm("Shift+D", "section");
      await driver.click(await driver.within("section", 0.35, 0.6));
      await driver.click(await driver.within("section", 0.65, 0.6));
      await driver.press("Enter");
      await driver.click(await driver.within("section", 0.5, 0.72));
      await driver.arm("Shift+N", "section");
      await driver.click(await driver.within("section", 0.5, 0.3));
      await driver.idle();
      await driver.settle(2000);
      await exportModel(driver, EXPORT_FILE);
    },
  },
  {
    id: "short-offline-edit", group: "gaps-offline", german: true,
    async run(driver) {
      await driver.show("plan"); await driver.idle(); await driver.settle(3000);
      const libraryDocument = process.env.BIM_COMPACT_SITE === "1" ? await activeLibraryDocumentV1(driver) : null;
      const storage = async (): Promise<SavedHead[]> => libraryDocument
        ? [await readBrowserLibrarySaveV1(driver.page, libraryDocument)]
        : browserFolderHeads(driver);
      await offlineEditGate({
        semantic: (phase: string) => semanticElements(driver, `offline-${driver.language}-${phase}.ifc`),
        storage,
        offline: (value: boolean) => driver.page.context().setOffline(value),
        online: () => driver.page.evaluate(() => navigator.onLine),
        edit: async () => { await driver.makeRoom();await driver.arm("w");await driver.enter("0, -3");await driver.enter("4<0");await driver.press("Escape");await driver.idle(); },
        waitSaved: async (before: SavedHead[]) => {
          const previous=new Map(before.map(row=>[row.key,row.sha256]));let last="",stable=0;
          for(let attempt=0;attempt<30;attempt++){
            await driver.settle(1000);const now=await storage(),changed=now.filter(row=>previous.has(row.key)&&previous.get(row.key)!==row.sha256);
            if(changed.length>1)throw Error("Multiple saved documents changed during outage");
            const signature=JSON.stringify(changed[0]??null);stable=changed.length===1&&signature===last?stable+1:0;last=signature;
            if(stable>=2){const task=await tasks(driver);await task.waitFor({state:"hidden",timeout:10000});return changed[0];}
          }
          throw Error("No stable saved document observed during outage");
        },
        reload: () => driver.reload(),
        verifySaved: async (saved: SavedHead) => {
          if (libraryDocument && await activeLibraryDocumentV1(driver) !== libraryDocument) {
            throw Error("The browser library reopened a different document after the outage");
          }
          const rows = await storage();
          if (!rows.some(row => row.key === saved.key && row.sha256 === saved.sha256 && row.revision === saved.revision)) {
            throw Error("Offline archive changed or disappeared after reload");
          }
        },
      });
    },
  },
  {
    id: "large-ifc", group: "gaps-large-ifc", german: true, look: "the progress bar of the import moves and the app stays usable meanwhile",
    async run(driver, context) {
      const path = join(driver.out, "large.ifc");
      const file = await writeLargeIfc(path, context.largeBytes);
      const before = await driver.counts();
      const semanticBefore = await semanticElements(driver, "cancel-before.ifc");
      const dialog = openWith(driver);
      const begin = async () => {
        await openFile(driver, path);
        await dialog.waitFor({ state: "visible", timeout: 120000 });
        await chooseBim(driver, dialog);
        const row = await tasks(driver, '[data-semio-task-manager-lane="documentTransfer"]:has([title="large.ifc"])');
        await row.waitFor({ state: "visible", timeout: 60000 });
        const id = await row.getAttribute("data-semio-task-manager-task");
        if (!id?.startsWith("documentTransfer:")) throw Error("The large IFC import has no task identity");
        return driver.page.locator(`[data-semio-task-manager-task=${JSON.stringify(id)}]`);
      };
      let task = await begin();
      const taskId = await task.getAttribute("data-semio-task-manager-task");
      if (!taskId) throw Error("The large IFC import task identity disappeared");
      await activeImportWorkbenchV1(driver.page, taskId, context.waits * 5000);
      const worded = async () => {
        const text = (await task.locator('[data-slot="task-manager-task-progress-text"]').innerText()).trim();
        const named = (await task.locator('[role="progressbar"]').getAttribute("aria-label")) ?? "";
        driver.expect(text.length > 0 && named.trim().length > 0, `progress shows "${text}" and is named "${named}"`);
        const cancel = task.locator("[data-semio-task-manager-cancel]");
        const [label, name] = [(await cancel.innerText()).trim(), (await cancel.getAttribute("aria-label")) ?? ""];
        driver.expect(label === driver.word("cancel"), `the cancel control shows "${label}", not "${driver.word("cancel")}"`);
        driver.expect(name.includes(driver.language === "de" ? "abbrechen" : "Cancel"), `the cancel control is named "${name}"`);
      };
      await worded();
      await driver.audit();
      const bar = task.locator('[role="progressbar"][aria-busy="true"]');
      let activeFrame: string | undefined;
      try {
        const progress = await observeImportProgressV1({
          read: async () => {
            if (!(await driver.visible(task))) throw Error("The large IFC import ended before its progress could be measured");
            return bar.getAttribute("aria-valuenow", { timeout: 1000 }).catch(() => null);
          },
          wait: () => driver.settle(500), polls: context.waits,
        });
        driver.note(`measured import progress ${progress.join(", ")} percent`);
        const frame = `00-large-ifc-${driver.language}.png`;
        await driver.page.screenshot({ path: join(driver.out, frame) });
        await bar.waitFor({ state: "visible", timeout: 1000 });
        activeFrame = frame;
      } catch (error) {
        driver.note(error instanceof Error ? error.message : String(error));
      }
      const cancel = task.locator("[data-semio-task-manager-cancel]");
      await keyboardCancel({ press: driver.press, focused: () => cancel.evaluate((element: HTMLElement) => element === document.activeElement), visibleFocus: () => cancel.evaluate((element: HTMLElement) => element.matches(":focus-visible")) });
      await task.waitFor({ state: "hidden", timeout: 30000 });
      await driver.settle(3000);
      await expectModel(driver, "the cancelled import changed the model", before);
      assertUnchangedElements(semanticBefore, await semanticElements(driver, "cancel-after.ifc"));
      await driver.settle(10000);
      assertUnchangedElements(semanticBefore, await semanticElements(driver, "cancel-late.ifc"));
      await driver.reload();
      assertUnchangedElements(semanticBefore, await semanticElements(driver, "cancel-reload.ifc"));
      if (driver.language === "de") return activeFrame;
      const started = Date.now();
      task = await begin();
      await task.waitFor({ state: "hidden", timeout: context.waits * 5000 });
      await driver.settle(10000);
      await driver.show("plan");
      const opened = await driver.counts();
      driver.expect(opened.wall === file.walls, `the imported model has ${opened.wall ?? 0} walls, the ${file.bytes} byte file holds ${file.walls}`);
      driver.note(`imported ${file.bytes} bytes with ${file.walls} walls in ${Date.now() - started} ms`);
      return activeFrame;
    },
  },
];

/** 👁️ Opt-in interaction checks awaiting exact candidate browser evidence. */
export const OPTIONAL_CHECKS: readonly Check[] = [{
  id: "sheet-dxf-underlay-import", group: "gaps-views",
  async run(driver) {
    let capture = 0;
    const read = async () => JSON.parse((await driver.download(`Underlay-Import-${++capture}.json`, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
    await driver.focus("plan");
    const before = await read();
    await driver.chooseFile(resolve(process.env.BIM_SOURCE_ROOT ?? process.cwd(), UNDERLAY_DXF), () => driver.action("plan", "importUnderlay", { page: "0" }));
    const deadline = performance.now() + 30000;
    let after;
    do {
      await driver.settle(500);
      after = await read();
    } while (after.underlays && Object.keys(after.underlays).length === Object.keys(before.underlays ?? {}).length && performance.now() < deadline);
    const underlayId = importedUnderlayV1(before, after);
    await driver.focus("plan");
    const measure = driver.page.locator('[id$="/bim.measure.plan.view"][data-published-value]').first();
    if (!(await driver.visible(measure))) await driver.click(driver.byId("framework.window.bimEditPlan.measures.unfold"));
    await measure.waitFor({ state: "visible", timeout: 30000 });
    const displayedView = await measure.getAttribute("data-published-value");
    if (!displayedView) throw Error("The plan window did not publish its displayed view");
    await driver.action("plan", "createEntity", { kind: "Sheet" });
    await driver.focus("plan");
    await driver.focus("sheet");
    if (await driver.selectedCount() !== 0) throw Error("Sheet Place requires no explicit selection");
    await driver.arm("Shift+V", "sheet");
    await driver.click(await driver.within("sheet", 0.5, 0.5));
    await driver.settle(1000);
    const placed = await read();
    const sheet = underlaySheetPlacementV1(after, placed, underlayId, displayedView);
    const dxf = await driver.download("Sheet-Underlay.dxf", () => driver.action("sheet", "exportSheets", { format: "dxf", sheet }));
    sheetUnderlayDxfV1(dxf.toString("utf8"));
  },
}, {
  id: "wall-semantic-preview", group: "gaps-editing", german: true,
  async run(driver) {
    await driver.show("world"); await driver.show("plan");
    if (!(await driver.visible(driver.surface("world"))) || !(await driver.visible(driver.surface("plan")))) throw Error("Plan and World must be visible together for semantic preview");
    let capture = 0;
    let placing = false;
    const walls = async () => nativeGroundWallAxesV1(JSON.parse((await driver.download(`Preview-Walls-${++capture}.json`, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8")));
    const count = async () => {
      if (!placing) return (await driver.counts()).wall ?? 0;
      const rows: string[] = await driver.node("bim-properties.summary.wall").allInnerTexts();
      const value = rows.length === 1 ? shownNumber(rows[0]!.split("\n").at(-1) ?? "") : null;
      if (value === null) throw Error("Wall summary instrumentation unavailable");
      return value;
    };
    let requirePlan: () => Promise<void>;
    const move = async () => { await requirePlan(); await driver.press("ControlOrMeta+Shift+ArrowRight"); await driver.settle(800); };
    await checkWallPreviewV1({
      count, walls, read: () => driver.surface("world").getAttribute("data-engagement-preview-json"),
      anchor: async () => {
        await driver.properties();
        requirePlan = await keyboardSurface(driver, "plan");
        await driver.press("w"); await driver.settle(800); await requirePlan();
        await driver.press("ControlOrMeta+ArrowUp");
        for (let step = 0; step < 12; step++) await driver.press("ControlOrMeta+Shift+ArrowUp");
        await driver.settle(800); await requirePlan();
        await driver.press("ControlOrMeta+Enter"); await driver.settle(800);
        placing = true;
      },
      move, commit: async () => {
        await requirePlan(); await driver.press("ControlOrMeta+Enter"); await driver.settle(1500);
        placing = false;
      },
      undo: async () => { await driver.focus("plan"); await driver.undo(); },
      wait: () => driver.settle(100),
    });
  },

}, {
  id: "slab-polygon-cancel", group: "gaps-editing", german: true,
  async run(driver) {
    await driver.focus("plan"); await driver.arm("s");
    const offer = driver.page.getByText(driver.word("createSlabType"), { exact: true }).first();
    if (await driver.visible(offer)) await driver.click(offer);
    await driver.idle();
    let capture = 0;
    const read = async () => JSON.parse((await driver.download(`Slab-Cancel-${driver.language}-${++capture}.json`, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8")) as { slabs: Record<string, { boundary: { point: { x: number; y: number } }[] }> };
    const original = await read();
    if (!original.slabs || typeof original.slabs !== "object") throw Error("The native model has no slab collection");
    await driver.focus("plan"); await driver.arm("s");
    await driver.hover(on(driver, [2, 2]));
    const empty = await driver.underPointer("plan");
    await driver.click(on(driver, [1, 1])); await driver.click(on(driver, [3, 1]));
    await driver.hover(on(driver, [2, 2]));
    const preview = await driver.underPointer("plan");
    if (await driver.same(empty, preview)) throw Error("The slab polygon preview did not appear");
    const evidence = `slab-cancel-preview-${driver.language}.png`;
    await driver.surface("plan").screenshot({ path: join(driver.out, evidence) });
    await driver.press("Escape"); await driver.settle(1000);
    if (!(await driver.same(empty, await driver.underPointer("plan")))) throw Error("Escape did not clear the slab polygon preview");
    if (!isDeepStrictEqual(await read(), original)) throw Error("The cancelled slab changed the native model");
    await driver.focus("plan"); await driver.arm("s");
    for (const point of [[5, 1], [6, 1], [6, 2], [5, 1]] as const) await driver.click(on(driver, point));
    await driver.idle(); await driver.settle(1500);
    const placed = await read();
    const added = Object.keys(placed.slabs ?? {}).filter(id => !(id in original.slabs));
    if (added.length !== 1 || Object.entries(original.slabs).some(([id, slab]) => !isDeepStrictEqual(placed.slabs[id], slab))) throw Error("A fresh polygon did not add exactly one slab");
    const boundary = placed.slabs[added[0]!]!.boundary;
    const expected = [[5, 1], [6, 1], [6, 2]] as const;
    if (!Array.isArray(boundary) || boundary.length !== expected.length || expected.some(([x, y]) => !boundary.some(vertex => Math.hypot(vertex.point.x - x, vertex.point.y - y) < 0.15))) throw Error("The fresh slab retained a cancelled polygon corner");
    await driver.focus("plan"); await driver.undo();
    if (!isDeepStrictEqual(await read(), original)) throw Error("Undo did not restore the model after the fresh slab");
    return evidence;
  },
}, {
  id: "ifc-file-drop", group: "gaps-files", german: true,
  async run(driver) {
    const expected = await driver.counts();
    if (!expected.wall) throw Error("The authored house has no wall to export");
    const filename = "Desktop-Drop.ifc";
    await exportModel(driver, filename);
    await driver.boot();
    await driver.show("plan");
    const blank = await driver.counts();
    if (blank.wall) throw Error("The receiving plan already has walls");
    const native = async (label: string) => JSON.parse((await driver.download(label + ".json", () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
    const before = await native("Drop-Blank-Before");
    const dialog = openWith(driver).filter({ hasText: filename });
    const marked = driver.frame("plan").and(driver.page.locator("[data-file-drop-target]"));
    const drop = async () => {
      await dispatchNativeFileDropV1(driver.page, await driver.within("plan", 0.6, 0.6), resolve(driver.out, filename), async () => {
        await marked.waitFor({ state: "visible", timeout: 5000 });
      });
      await marked.waitFor({ state: "hidden", timeout: 5000 });
      await dialog.waitFor({ state: "visible", timeout: 60000 });
    };
    await drop();
    const bim = dialog.getByRole("radio", { name: /BIM/u }).first();
    if ((await dialog.getByRole("radio").count()) < 2 || !(await bim.isVisible())) throw Error("The dropped IFC has no BIM choice alongside another editor");
    await driver.press("Escape");
    await dialog.waitFor({ state: "hidden", timeout: 10000 });
    await driver.page.locator('[data-notice-code="shell.documentTransfer.open-cancelled"]').first().waitFor({ state: "visible", timeout: 15000 });
    if (!isDeepStrictEqual(await native("Drop-Blank-After"), before)) throw Error("Cancelling the dropped IFC changed the receiving document payload");
    await drop();
    const openedNotice = driver.page.locator('[data-notice-code="shell.documentTransfer.file-opened"], [data-notice-code="shell.documentTransfer.file-opened-converted"]').filter({ hasText: filename }).first();
    await chooseBim(driver, dialog);
    await dialog.waitFor({ state: "hidden", timeout: 10000 });
    await openedNotice.waitFor({ state: "visible", timeout: 60000 });
    await driver.show("plan");
    const opened = await driver.counts();
    for (const kind of ["wall", "opening"] as const) {
      driver.expect((opened[kind] ?? 0) === (expected[kind] ?? 0), `The dropped IFC has ${opened[kind] ?? 0} ${kind} rows, expected ${expected[kind] ?? 0}`);
    }
  },
}];

/** 📝️ Findings that only inform and do not fail a check. */
const informs = (finding: string) => /^(imported|measured) /u.test(finding);

/** 🏃️ Runs the checks one after the other on the drawn house; a failed check never stops the next one, which starts from a house drawn anew. */
export async function runChecks(driver: Driver, checks: readonly Check[], context: Context, pageErrors: string[] = [], log: (line: string) => void = console.log, evidence?: (step: string, findings: readonly string[]) => Promise<unknown>): Promise<Result[]> {
  const results: Result[] = [];
  let drawn: Counts | null = null;
  for (const check of checks) {
    const id = driver.language === "de" ? `${check.id}-de` : check.id;
    driver.begin();
    const started = Date.now();
    let captured: void | string = undefined;
    try {
      await driver.house();
      drawn = await driver.counts();
      driver.expect(drawn.wall === WALLS && drawn.opening === OPENINGS, `the house was not drawn: ${drawn.wall ?? 0} walls and ${drawn.opening ?? 0} openings, expected ${WALLS} and ${OPENINGS}`);
      captured = await check.run(driver, context);
      if (check.german) await driver.audit();
    } catch (error) {
      driver.note(error instanceof Error ? error.message.split("\n")[0]! : String(error));
    }
    driver.notes.push(...pageErrors.splice(0).map((message) => `page error: ${message}`));
    const screenshot = `${String(results.length + 1).padStart(2, "0")}-${id}.png`;
    const saved = captured || await driver.page.screenshot({ path: join(driver.out, screenshot) }).then(() => screenshot, () => null);
    const findings = [...driver.notes];
    const status = findings.some((finding) => !informs(finding)) ? "failed" : check.look ? "look" : "ok";
    if (status === "failed") await evidence?.(screenshot.replace(/\.png$/u, ""), findings);
    results.push({ check: id, group: check.group, status, look: check.look ?? null, screenshot: saved, ...driver.effort, ms: Date.now() - started, findings });
    log(`${status === "failed" ? "FAILED" : status.padEnd(6)} ${id.padEnd(24)} ms=${Date.now() - started}${findings.length ? ` | ${findings.join(" | ")}` : ""}${status === "look" ? ` | look at ${saved}: ${check.look}` : ""}`);
  }
  return results;
}

/** 🗣️ Every check in English, then the checks that stand for their group once more in German. */
export function languageRuns(checks: readonly Check[]): (readonly [Language, readonly Check[]])[] {
  const german = checks.filter((check) => check.german);
  return german.length ? [["en", checks], ["de", german]] : [["en", checks]];
}

/** 🧾️ The command line or the acceptance runner's environment, refused whole when a flag, a group or a check is unknown. */
export function parseGapOptions(argv: readonly string[], env: Readonly<Record<string, string | undefined>>): { url: string; out: string; checks: readonly Check[]; context: Context } {
  const values: Record<string, string> = { url: env.BIM_SMOKE_URL ?? "", out: env.BIM_SMOKE_OUTPUT_DIR ?? "", group: env.BIM_SMOKE_GROUP ?? "", checks: env.BIM_SMOKE_CHECKS ?? "", "large-mb": "50" };
  for (let index = 0; index < argv.length; index += 2) {
    const flag = argv[index]!.replace(/^--/u, "");
    if (!argv[index]!.startsWith("--") || !(flag in values) || argv[index + 1] === undefined) throw new Error(`unknown or unfinished option ${argv[index]}`);
    values[flag] = argv[index + 1]!;
  }
  if (!values.url || !values.out) throw new Error("--url and --out (or BIM_SMOKE_URL and BIM_SMOKE_OUTPUT_DIR) are required");
  if (values.group && !(GROUPS as readonly string[]).includes(values.group)) throw new Error(`unknown group ${values.group}, one of ${GROUPS.join(", ")}`);
  const wanted = values.checks ? values.checks.split(",") : null;
  const available = wanted ? [...CHECKS, ...OPTIONAL_CHECKS] : CHECKS;
  for (const id of wanted ?? []) if (!available.some((check) => check.id === id)) throw new Error(`unknown check ${id}`);
  const checks = available.filter((check) => (!values.group || check.group === values.group) && (!wanted || wanted.includes(check.id)));
  const megabytes = Number(values["large-mb"]);
  if (!(megabytes > 0)) throw new Error("--large-mb is a positive number");
  return { url: new URL(values.url).origin, out: resolve(values.out), checks, context: { largeBytes: megabytes * 1024 * 1024, waits: 240 } };
}

async function main(argv: readonly string[]): Promise<number> {
  const options = parseGapOptions(argv, process.env);
  await mkdir(options.out, { recursive: true });
  const results: Result[] = [];
  for (const [language, checks] of languageRuns(options.checks)) {
    const { browser, page, errors, heard } = await launchEditorPage(language);
    try {
      results.push(...(await runChecks(createDriver(page, options.url, options.out, language), checks, options.context, errors, console.log, (step, findings) => keepEvidence(page, heard, options.out, step, findings))));
    } finally {
      await browser.close();
    }
  }
  await writeFile(join(options.out, "acceptance-gaps.json"), `${JSON.stringify({ url: options.url, when: new Date().toISOString(), checks: results }, null, 2)}\n`);
  const of = (status: Result["status"]) => results.filter((result) => result.status === status).map((result) => result.check);
  console.log(`ok=${of("ok").length} look=${of("look").length} failed=${of("failed").length}${of("failed").length ? ` (${of("failed").join(", ")})` : ""}; report: ${join(options.out, "acceptance-gaps.json")}`);
  return of("failed").length === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(await main(process.argv.slice(2)));
