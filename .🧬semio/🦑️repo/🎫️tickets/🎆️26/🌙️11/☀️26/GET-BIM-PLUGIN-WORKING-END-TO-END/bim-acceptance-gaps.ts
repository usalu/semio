/** 🕳️ The acceptance gaps of `acceptance-gaps-1222.md` and what came after that list, as browser checks with real pointer and key input on visible controls only. Every check starts from the
 * reference house drawn from an empty model, reports `ok`, `FAILED` or `look` (its assertions hold, a person has to look at the screenshot) with a screenshot, and the run goes on after a
 * failure, drawing the house again first.
 *
 * Usage: `repo tools exec --light bun -- <this file> --url <origin> --out <directory> [--group <name>] [--checks a,b]`, or as the runner's scenarios of the same group names. */
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { keepEvidence } from "./bim-evidence.ts";
import { createDriver, launchEditorPage, type Driver, type Language, type Window } from "./bim-editor-driver.ts";
import { writeLargeIfc } from "./bim-large-ifc.ts";
import { HOUSE, countDifferences, type Counts, type Point } from "./bim-model-from-scratch-plan.ts";

export const GROUPS = ["gaps-editing", "gaps-views", "gaps-groups", "gaps-annotations", "gaps-files", "gaps-large-ifc"] as const;
export type Group = (typeof GROUPS)[number];
export type Check = Readonly<{ id: string; group: Group; look?: string; german?: boolean; run(driver: Driver, context: Context): Promise<void> }>;
export type Context = Readonly<{ largeBytes: number; waits: number }>;
export type Result = Readonly<{ check: string; group: Group; status: "ok" | "failed" | "look"; look: string | null; screenshot: string | null; clicks: number; keys: number; ms: number; findings: readonly string[] }>;

export const EXPORT_FILE = "Groups-And-Notes.ifc";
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
const closeWindow = async (driver: Driver, window: Window) => {
  const close = driver.tab(window).locator("xpath=..").getByRole("button", { name: /close|schliessen|schließen/iu }).first();
  if (await driver.visible(close)) await driver.click(close);
  await driver.settle();
};
const exportModel = async (driver: Driver, name: string): Promise<Buffer> => {
  const file = await driver.download(name, () => driver.action("plan", "exportModel", { format: "ifc4" }));
  driver.expect(file.subarray(0, 12).equals(Buffer.from("ISO-10303-21")), `${name} is no STEP file`);
  return file;
};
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
const tasks = async (driver: Driver) => {
  const tab = driver.page.locator('[data-slot="panel-tab-button"][id*="os.task-manager"], [id="os.task-manager"]').first();
  if (!(await driver.visible(driver.page.locator("[data-semio-task-manager-tasks]").first()))) await driver.click(tab);
  return driver.page.locator("[data-semio-task-manager-task]").first();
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

export const CHECKS: readonly Check[] = [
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
        await pick(driver, SOUTH);
        for (const key of keys) await driver.press(key);
        await driver.settle(1500);
        expectAdded(driver, name, before, await driver.counts(), { wall: 1 });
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
    id: "typed-distance", group: "gaps-editing", look: "the doors stand 0.5 m from the focused end, after Tab from the other end, and the selected one moves to 1 m",
    async run(driver) {
      const before = await driver.counts();
      let shown = await driver.picture("plan");
      for (const tab of [false, true]) {
        await driver.arm("d");
        await driver.hover(on(driver, [5, HOUSE.depth]));
        if (tab) await driver.press("Tab");
        await driver.enter("0.5");
        expectAdded(driver, tab ? "Tab and a typed distance" : "a typed distance", before, await driver.counts(), { opening: tab ? 2 : 1 });
        shown = await driver.changes(shown, "plan", "a typed distance draws no door");
      }
      await pick(driver, DOOR);
      const placed = await driver.picture("plan");
      await driver.enter("1");
      await driver.changes(placed, "plan", "typing 1 on the selected door");
      expectAdded(driver, "moving the door", before, await driver.counts(), { opening: 2 });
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
    id: "viewport-move", group: "gaps-annotations", look: "only the dragged viewport moved",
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
      const ms = await driver.visibleAfterRelease("sheet", async () => driver.drag(from, await driver.within("sheet", 0.25, 0.75)));
      driver.expect(ms !== null, "the moved viewport never became visible");
      if (ms !== null) {
        driver.note(`measured ${Math.round(ms)} ms until the moved viewport was visible`);
        driver.expect(ms < VISIBLE_MS, `the moved viewport was visible after ${Math.round(ms)} ms, target under ${VISIBLE_MS} ms`);
      }
      await driver.changes(all, "sheet", "dragging the viewport");
      driver.expect(await driver.same(untouched, await other()), "the drawing of the other viewport changed");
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
    id: "bcf-import", group: "gaps-files", german: true, look: "the notice counts the imported issues and the Issues panel lists them",
    async run(driver) {
      const button = driver.node("bim-issues.import");
      const bring = () => driver.chooseFile(resolve(process.cwd(), BCF), () => driver.click(button));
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
    id: "large-ifc", group: "gaps-large-ifc", german: true, look: "the progress bar of the import moves and the app stays usable meanwhile",
    async run(driver, context) {
      const path = join(driver.out, "large.ifc");
      const file = await writeLargeIfc(path, context.largeBytes);
      const before = await driver.counts();
      const dialog = openWith(driver);
      const begin = async () => {
        await openFile(driver, path);
        await dialog.waitFor({ state: "visible", timeout: 120000 });
        await chooseBim(driver, dialog);
        const task = await tasks(driver);
        await task.waitFor({ state: "visible", timeout: 60000 });
        return task;
      };
      let task = await begin();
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
      const bar = task.locator("[data-semio-task-manager-progress]");
      const seen = new Set<string>();
      for (let wait = 0; wait < context.waits && seen.size < 3; wait += 1) {
        seen.add(String(await bar.getAttribute("data-semio-task-manager-progress").catch(() => null)));
        await driver.settle(500);
      }
      driver.expect(seen.size >= 3, `the progress of the import showed ${[...seen].join(", ")} and did not move`);
      await driver.click(task.locator("[data-semio-task-manager-cancel]"));
      await task.waitFor({ state: "hidden", timeout: 30000 });
      await driver.settle(3000);
      await expectModel(driver, "the cancelled import changed the model", before);
      if (driver.language === "de") return;
      const started = Date.now();
      task = await begin();
      await task.waitFor({ state: "hidden", timeout: context.waits * 5000 });
      await driver.settle(10000);
      await driver.show("plan");
      const opened = await driver.counts();
      driver.expect(opened.wall === file.walls, `the imported model has ${opened.wall ?? 0} walls, the ${file.bytes} byte file holds ${file.walls}`);
      driver.note(`imported ${file.bytes} bytes with ${file.walls} walls in ${Date.now() - started} ms`);
    },
  },
];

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
    try {
      await driver.house();
      drawn = await driver.counts();
      driver.expect(drawn.wall === WALLS && drawn.opening === OPENINGS, `the house was not drawn: ${drawn.wall ?? 0} walls and ${drawn.opening ?? 0} openings, expected ${WALLS} and ${OPENINGS}`);
      await check.run(driver, context);
      if (check.german) await driver.audit();
    } catch (error) {
      driver.note(error instanceof Error ? error.message.split("\n")[0]! : String(error));
    }
    driver.notes.push(...pageErrors.splice(0).map((message) => `page error: ${message}`));
    const screenshot = `${String(results.length + 1).padStart(2, "0")}-${id}.png`;
    const saved = await driver.page.screenshot({ path: join(driver.out, screenshot) }).then(() => screenshot, () => null);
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
  const values: Record<string, string> = { url: env.BIM_SMOKE_URL ?? "", out: env.BIM_SMOKE_OUTPUT_DIR ?? "", group: env.BIM_SMOKE_GROUP ?? "", checks: "", "large-mb": "50" };
  for (let index = 0; index < argv.length; index += 2) {
    const flag = argv[index]!.replace(/^--/u, "");
    if (!argv[index]!.startsWith("--") || !(flag in values) || argv[index + 1] === undefined) throw new Error(`unknown or unfinished option ${argv[index]}`);
    values[flag] = argv[index + 1]!;
  }
  if (!values.url || !values.out) throw new Error("--url and --out (or BIM_SMOKE_URL and BIM_SMOKE_OUTPUT_DIR) are required");
  if (values.group && !(GROUPS as readonly string[]).includes(values.group)) throw new Error(`unknown group ${values.group}, one of ${GROUPS.join(", ")}`);
  const wanted = values.checks ? values.checks.split(",") : null;
  for (const id of wanted ?? []) if (!CHECKS.some((check) => check.id === id)) throw new Error(`unknown check ${id}`);
  const checks = CHECKS.filter((check) => (!values.group || check.group === values.group) && (!wanted || wanted.includes(check.id)));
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
