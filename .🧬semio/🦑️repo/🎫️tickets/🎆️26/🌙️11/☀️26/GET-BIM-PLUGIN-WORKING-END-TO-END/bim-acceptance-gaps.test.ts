import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, open, readFile, rm, stat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { closeWindow, wallAxisRoundTripV1, underlaySheetPlacementV1, sheetUnderlayDxfV1, importedUnderlayV1, CHECKS, OPTIONAL_CHECKS, GROUPS, ceilingSheetViewportV1, sheetViewportPreviewV1, roleRoundTripV1, dispatchNativeFileDropV1, languageRuns, parseGapOptions, runChecks, type Check } from "./bim-acceptance-gaps.ts";
import { createDriver, type Driver } from "./bim-editor-driver.ts";
import { fakePage } from "./bim-fake-page.ts";
import { ifcGuid, wallLines, writeLargeIfc } from "./bim-large-ifc.ts";
import { scenariosV1, expectedGapChecksV1, validateGapReportV1 } from "./bim-acceptance-runner.mjs";

const HOUSE_ROWS = { building: 1, storey: 2, wall: 6, opening: 6 };
const options = { largeBytes: 4000, waits: 3 };
const check = (id: string): Check => CHECKS.find((row) => row.id === id)!;

test("sheet ceiling acceptance proves the reference survives reopening", async () => {
  const fixture = await Bun.file(new URL("./bim-sheet-ceiling-acceptance.json", import.meta.url)).json();
  expect(ceilingSheetViewportV1(fixture.before, fixture.prepared, fixture.placed, fixture.placed)).toEqual({ sheetId: "sheet", viewId: "ceiling", viewportId: "viewport" });
  const wrongFloor = structuredClone(fixture.placed); wrongFloor.viewports.viewport.view = "floor";
  expect(() => ceilingSheetViewportV1(fixture.before, fixture.prepared, wrongFloor, wrongFloor)).toThrow("displayed ceiling");
  expect(() => ceilingSheetViewportV1(fixture.before, fixture.prepared, fixture.placed, wrongFloor)).toThrow("Reopened sheet");
  const wrongStorey = structuredClone(fixture.prepared); wrongStorey.views.floor.storey = "other";
  expect(() => ceilingSheetViewportV1(fixture.before, wrongStorey, fixture.placed, fixture.placed)).toThrow("floor plan");
  const noViewport = structuredClone(fixture.placed); noViewport.viewports = {};
  expect(() => ceilingSheetViewportV1(fixture.before, fixture.prepared, noViewport, noViewport)).toThrow("displayed ceiling");

  const calls: string[] = [];
  const { page } = fakePage();
  const measure = { first() { return this; }, waitFor: async () => {}, getAttribute: async () => "ceiling" };
  page.locator = () => measure;
  page.getByRole = () => ({ filter() { return this; }, first() { return this; }, waitFor: async () => { throw Error("no chooser dialog"); } });
  const driver = createDriver(page, "http://127.0.0.1:1", "/nowhere");
  const mock: Driver = {
    ...driver,
    action: async (window, id, args) => { calls.push(`${window}:${id}:${JSON.stringify(args)}`); },
    download: async (name, action) => { await action(); calls.push(`download:${name}`); return Buffer.from(JSON.stringify(name === "ceiling-before.json" ? fixture.before : name === "ceiling-prepared.json" ? fixture.prepared : fixture.placed)); },
    focus: async window => { calls.push(`focus:${window}`); },
    selectedCount: async () => { calls.push("selection:0"); return 0; },
    visible: async () => true,
    arm: async (key, window) => { calls.push(`arm:${window}:${key}`); },
    picture: async () => Buffer.from("blank sheet"),
    underPointer: async () => Buffer.from("viewport preview"),
    changes: async (_before, _window, action) => { calls.push(action); return Buffer.from(action); },
    hover: async () => {},
    click: async () => { calls.push("place"); },
    within: async () => [1, 1],
    settle: async () => {},
    boot: async () => { calls.push("new"); },
    chooseFile: async (_path, action) => { calls.push("reopen"); await action(); },
    command: async id => { calls.push(`command:${id}`); },
    counts: async () => ({ wall: 1 }),
  };
  await check("sheet-displayed-ceiling-plan").run(mock, options);
  expect(calls).toContain('plan:createView:{"kind":"ceiling-plan","name":"Acceptance ceiling plan"}');
  expect(calls.slice(calls.indexOf("focus:sheet"), calls.indexOf("download:ceiling-sheet.json"))).toContain("arm:sheet:Shift+V");
  expect(calls.indexOf("the viewport preview follows the pointer")).toBeLessThan(calls.indexOf("place"));
  expect(calls.indexOf("the placed viewport renders")).toBeGreaterThan(calls.indexOf("place"));
  expect(calls.indexOf("reopen")).toBeGreaterThan(calls.indexOf("download:ceiling-sheet.json"));
  expect(calls).toContain("download:ceiling-reopened.json");
  const afterMeasure = calls.lastIndexOf("focus:plan");
  expect(calls.slice(afterMeasure, calls.indexOf("arm:sheet:Shift+V") + 1)).toEqual(["focus:plan", "focus:sheet", "selection:0", "focus:sheet", "arm:sheet:Shift+V"]);
  const armCount = calls.filter(value => value === "arm:sheet:Shift+V").length;
  await expect(check("sheet-displayed-ceiling-plan").run({ ...mock, selectedCount: async () => 1 }, options)).rejects.toThrow("no explicit selection");
  expect(calls.filter(value => value === "arm:sheet:Shift+V")).toHaveLength(armCount);
});

/** 🎬️ Runs checks on a fake page whose plan changes with every picture taken after the calibration. */
async function run(ids: readonly string[], shows: Parameters<typeof fakePage>[0] = {}) {
  let pictures = 0;
  const { page, inputs } = fakePage({ rows: HOUSE_ROWS, drawing: () => `state ${pictures++}`, ...shows });
  const lines: string[] = [];
  const results = await runChecks(createDriver(page, "http://127.0.0.1:1", "/nowhere"), ids.map(check), options, [], (line) => lines.push(line));
  return { results, inputs, lines };
}

test("every hand check and every later addition has a browser check in a known group", () => {
  expect(CHECKS.length).toBeGreaterThanOrEqual(40);
  expect(new Set(CHECKS.map((row) => row.id)).size).toBe(CHECKS.length);
  expect([...new Set(CHECKS.map((row) => row.group))].sort()).toEqual([...GROUPS].sort());
  for (const id of ["text-edit", "dimension-follows", "viewport-move", "hidden-group-cut", "grouping", "section-annotations", "markers-open-views", "bcf-import", "open-native-json", "large-ifc", "ifc-export-groups-notes"]) expect(check(id)).toBeDefined();
});

test("the runner has one scenario for every group", () => {
  expect(scenariosV1.filter((row: { script?: string }) => row.script === "bim-acceptance-gaps.ts").map((row: { name: string }) => row.name)).toEqual([...GROUPS]);
  const editing = parseGapOptions(["--group", "gaps-editing", "--checks", "plan-keyboard-wall"], { BIM_SMOKE_URL: "http://127.0.0.1:1", BIM_SMOKE_OUTPUT_DIR: "/nowhere" }).checks;
  expect(editing.map((row) => row.id)).toEqual(["plan-keyboard-wall"]);
  expect(languageRuns(editing).map(([language]) => language)).toEqual(["en", "de"]);
});

test("offline edit selects exactly one check in English and German", () => {
  const checks=parseGapOptions(["--group","gaps-offline"],{BIM_SMOKE_URL:"http://127.0.0.1:1",BIM_SMOKE_OUTPUT_DIR:"/nowhere"}).checks;
  expect(checks.map(row=>row.id)).toEqual(["short-offline-edit"]);
  expect(languageRuns(checks).map(([language])=>language)).toEqual(["en","de"]);
});

test("every check runs on a fake page, takes its screenshot and the run goes on after a failure", async () => {
  const { results, inputs, lines } = await run(CHECKS.filter((row) => row.id !== "large-ifc").map((row) => row.id), { rows: { wall: 1 } });
  expect(results.map((result) => result.status)).toEqual(results.map(() => "failed"));
  expect(results.length).toBe(CHECKS.length - 1);
  expect(inputs.filter((input) => input.startsWith("shot ")).length).toBe(results.length);
  expect(lines.every((line) => line.startsWith("FAILED"))).toBe(true);
  expect(results[0]!.findings[0]).toContain("the house was not drawn");
});

test("a check whose assertions hold asks for a look, else it is ok, and uses keys and mouse only", async () => {
  const quiet: Check = { id: "quiet", group: "gaps-editing", run: async (driver) => { await driver.press("h"); } };
  const seen: Check = { ...quiet, id: "seen", look: "the drawing" };
  const { page, inputs } = fakePage({ rows: HOUSE_ROWS, drawing: (() => { let n = 0; return () => `p${n++}`; })() });
  const results = await runChecks(createDriver(page, "http://127.0.0.1:1", "/nowhere"), [quiet, seen], options, [], () => undefined);
  expect(results.map((result) => [result.status, result.screenshot, result.look])).toEqual([["ok", "01-quiet.png", null], ["look", "02-seen.png", "the drawing"]]);
  expect(inputs).toContain("key h");
});

test("page errors fail the check they happen in", async () => {
  const { page } = fakePage({ rows: HOUSE_ROWS, drawing: (() => { let n = 0; return () => `p${n++}`; })() });
  const results = await runChecks(createDriver(page, "http://127.0.0.1:1", "/nowhere"), [{ id: "x", group: "gaps-editing", run: async () => undefined }], options, ["boom"], () => undefined);
  expect(results[0]!.status).toBe("failed");
  expect(results[0]!.findings).toEqual(["page error: boom"]);
});

test("the keys of the editing and grouping checks reach the page in order", async () => {
  const hide = await run(["hide-isolate"]);
  const keys = hide.inputs.filter((input) => /^key (h|j|Shift\+J)$/u.test(input));
  expect(keys).toEqual(["key h", "key j", "key Shift+J", "key h", "key h"]);
  const group = await run(["grouping"]);
  const commands = group.inputs.filter((input) => /^(double|key ControlOrMeta\+(g|x|z|Shift\+g))$/u.test(input));
  expect(commands).toEqual(["key ControlOrMeta+g", "double", "key ControlOrMeta+x", "key ControlOrMeta+z", "key ControlOrMeta+Shift+g"]);
  expect(group.inputs).toContain("down Shift");
});

test("duplicate and paste-in-place each check two consecutive allocations in the same model", async () => {
  const { sequences } = await Bun.file(new URL("./site/duplicate-keys-1229.json", import.meta.url)).json();
  const { page, inputs } = fakePage({ rows: HOUSE_ROWS });
  const driver = createDriver(page, "http://127.0.0.1:1", "/nowhere");
  await check("duplicate-keys").run({ ...driver, at: (x, y) => [x, y] }, options);
  for (const { label, key, instances } of sequences) {
    for (const count of instances) {
      expect(driver.notes).toContain(`${label} allocation ${count}: wall changed by 0, expected ${count}`);
    }
    const beforeTextFocus = inputs.slice(0, inputs.lastIndexOf("key ControlOrMeta+d"));
    expect(beforeTextFocus.filter((input) => input === `key ${key}`)).toHaveLength(instances.length);
  }
});

test("native JSON reopening verifies the export, an empty document and wall identity", async () => {
  const fixtures = await Bun.file(new URL("./site/open-native-json-1229.json", import.meta.url)).json();
  for (const [model, findings] of [
    [fixtures.restored, []],
    [fixtures.changed, ["File > Open changed native wall identity, names or axes"]],
  ] as const) {
    const { page } = fakePage();
    const driver = createDriver(page, "http://127.0.0.1:1", "/nowhere");
    const steps: string[] = [];
    let opened = false;
    await check("open-native-json").run({
      ...driver,
      boot: async () => { steps.push("blank"); },
      counts: async () => ({ wall: opened ? Object.keys(model.walls).length : 0 }),
      chooseFile: async (path, run) => {
        steps.push(path.split(/[\\/]/u).at(-1)!);
        await run();
        opened = true;
      },
      command: async name => { steps.push(name); },
      action: async (_window, name, args) => { steps.push(`${name} ${args?.format}`); },
      download: async (name, action) => {
        await action();
        return Buffer.from(JSON.stringify(name === "Open-Native.json" ? fixtures.exported : model));
      },
    }, options);
    expect(steps).toEqual(["exportModel json", "blank", "Open-Native.json", "openArtifactFile", "exportModel json"]);
    expect(driver.notes).toEqual([...findings]);
  }
});

test("the context menu checks use the right button, both menu keys and a held finger", async () => {
  const plan = await run(["context-pick"]);
  expect(plan.inputs.filter((input) => input.startsWith("right ")).length).toBe(6);
  expect(plan.inputs).toContain("key Shift+F10");
  expect(plan.inputs).toContain("key ContextMenu");
  const touch = await run(["context-pick-touch"]);
  expect(touch.inputs.filter((input) => input.startsWith("touch "))).toEqual(Array.from({ length: 4 }, () => ["touch touchStart", "touch touchEnd"]).flat());
  expect(touch.inputs.some((input) => input.startsWith("right "))).toBe(false);
});

test("a new item that is not selected or not in view is told", async () => {
  expect((await run(["new-item-shown"])).results[0]!.status).toBe("ok");
  const { results } = await run(["new-item-shown"], { item: { selected: false, inView: false } });
  expect(results[0]!.status).toBe("failed");
  expect(results[0]!.findings).toContain("Material 1 is not selected after it was created");
  expect(results[0]!.findings).toContain("Wall type 1 is outside the visible part of the list after it was created");
});

test("a list that moves by itself after it was scrolled away is told, in the library and in the outliner", async () => {
  for (const [id, what] of [["new-item-shown", "the library"], ["picked-item-shown", "the outliner"]] as const) {
    expect((await run([id])).results[0]!.status).toBe("ok");
    const { results } = await run([id], { scroll: [400, 0] });
    expect(results[0]!.findings).toEqual([`${what} was scrolled away by hand and moved by itself from 400 to 0 px`]);
  }
});

test("the plan menu check opens the menu on a wall and on empty ground and runs its commands", async () => {
  const menu = await run(["plan-menu"]);
  expect(menu.inputs.filter((input) => input.startsWith("right ")).length).toBe(3);
  expect(menu.inputs.filter((input) => input === "key ControlOrMeta+z").length).toBeGreaterThanOrEqual(3);
});

test("an unchanged drawing fails a check that expects a change", async () => {
  const { results } = await run(["hide-isolate"], { drawing: () => "still" });
  expect(results[0]!.status).toBe("failed");
});

test("one check of every group runs again in German", () => {
  const runs = languageRuns(CHECKS);
  expect(runs.map(([language]) => language)).toEqual(["en", "de"]);
  expect([...new Set(runs[1]![1].map((row) => row.group))].sort()).toEqual([...GROUPS].sort());
});

test("a German run names its controls in German and reports keys and cut-off labels", async () => {
  const { page } = fakePage({ rows: HOUSE_ROWS, drawing: (() => { let n = 0; return () => `p${n++}`; })(), labels: { raw: ["bim.fault.nope"], cut: ["Bauteillis"] } });
  const clicked: string[] = [];
  const byText = page.getByText;
  page.getByText = (text: unknown) => { clicked.push(String(text)); return byText(text); };
  const results = await runChecks(createDriver(page, "http://127.0.0.1:1", "/nowhere", "de"), [check("hide-isolate")], options, [], () => undefined);
  expect(results[0]!.check).toBe("hide-isolate-de");
  expect(results[0]!.status).toBe("failed");
  expect(results[0]!.findings).toContain("untranslated (de): bim.fault.nope");
  expect(results[0]!.findings).toContain("cut off (de): Bauteillis");
  expect(clicked).toContain("Wieder alles anzeigen");
});

test("options name a group or checks and refuse what is unknown", () => {
  const env = { BIM_SMOKE_URL: "http://127.0.0.1:6307/", BIM_SMOKE_OUTPUT_DIR: "/tmp/o", BIM_SMOKE_GROUP: "gaps-groups" };
  expect(parseGapOptions([], env).checks.map((row) => row.id)).toEqual(["grouping", "context-pick", "plan-menu", "context-pick-touch", "context-pick-views", "hidden-group-cut"]);
  expect(parseGapOptions(["--group", "gaps-files", "--checks", "bcf-import"], env).checks.map((row) => row.id)).toEqual(["bcf-import"]);
  expect(parseGapOptions([], { ...env, BIM_SMOKE_GROUP: undefined }).checks.length).toBe(CHECKS.length);
  expect(() => parseGapOptions(["--group", "nope"], env)).toThrow();
  expect(() => parseGapOptions(["--checks", "nope"], env)).toThrow();
  expect(() => parseGapOptions(["--large-mb", "0"], env)).toThrow();
});

test("the large file has the asked size, unique ids and complete references", async () => {
  expect(ifcGuid(1).length).toBe(22);
  expect(wallLines(0, 13).text).toContain("IFCWALL(");
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const directory = await mkdtemp(join(generated, "bim-large-"));
  try {
    const path = join(directory, "large.ifc");
    const written = await writeLargeIfc(path, 50_000);
    expect(written.bytes).toBe((await stat(path)).size);
    expect(written.bytes).toBeGreaterThanOrEqual(50_000);
    const text = await readFile(path, "utf8");
    const defined = new Set([...text.matchAll(/^(#\d+)=/gmu)].map((match) => match[1]));
    expect([...text.matchAll(/#\d+/gu)].every((match) => defined.has(match[0]))).toBe(true);
    const ids = [...text.matchAll(/^#\d+=IFC\w+\('([^']{22})'/gmu)].map((match) => match[1]);
    expect(new Set(ids).size).toBe(ids.length);
    expect(text.match(/=IFCWALL\(/gu)!.length).toBe(written.walls);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});


test("keyboard-only plan wall uses bounded Tab focus, exact placement keys and one undo", async () => {
  const { page, inputs } = fakePage({ rows: HOUSE_ROWS, keyboardWall: { focusAfter: 3 } });
  const driver = createDriver(page, "http://127.0.0.1:1", "/nowhere");
  await check("plan-keyboard-wall").run(driver, options);
  expect(driver.notes).toEqual([]);
  const keys = inputs.filter((input) => input.startsWith("key "));
  const start = keys.indexOf("key w");
  expect(keys.slice(start - 3, start)).toEqual(["key Tab", "key Tab", "key Tab"]);
  expect(keys.slice(start, start + 17)).toEqual(["key w", "key ControlOrMeta+ArrowUp", ...Array(12).fill("key ControlOrMeta+Shift+ArrowUp"), "key ControlOrMeta+Enter", "key ControlOrMeta+Shift+ArrowRight", "key ControlOrMeta+Enter"]);
  expect(keys.filter((key) => key === "key ControlOrMeta+z")).toHaveLength(1);
  const first = inputs.indexOf("key w"), last = inputs.lastIndexOf("key ControlOrMeta+Enter");
  expect(inputs.slice(first, last + 1).some((input) => /^(left |click |right |drag)/u.test(input))).toBe(false);
});

test("keyboard plan wall rejects missing focus, tool state and wrong counts", async () => {
  const blocked = fakePage({ rows: HOUSE_ROWS, keyboardWall: { focusAfter: 300 } });
  const blockedDriver = createDriver(blocked.page, "http://127.0.0.1:1", "/nowhere");
  await expect(check("plan-keyboard-wall").run(blockedDriver, options)).rejects.toThrow("Plan surface");
  expect(blocked.inputs.filter((input) => input === "key Tab")).toHaveLength(256);
  expect(blocked.inputs).not.toContain("key w");
  const unarmed = fakePage({ rows: HOUSE_ROWS, keyboardWall: { focusAfter: 1, announcement: "" } });
  await expect(check("plan-keyboard-wall").run(createDriver(unarmed.page, "http://127.0.0.1:1", "/nowhere"), options)).rejects.toThrow("wall tool");
  expect(unarmed.inputs).not.toContain("key ControlOrMeta+Enter");
  const lost = fakePage({ rows: HOUSE_ROWS, keyboardWall: { focusAfter: 1, loseFocusAt: 1 } });
  await expect(check("plan-keyboard-wall").run(createDriver(lost.page, "http://127.0.0.1:1", "/nowhere"), options)).rejects.toThrow("lost focus");
  expect(lost.inputs.filter((input) => input === "key ControlOrMeta+Enter")).toHaveLength(1);
  const navigated = fakePage({ rows: HOUSE_ROWS, keyboardWall: { focusAfter: 1, navigateAt: 1 } });
  await expect(check("plan-keyboard-wall").run(createDriver(navigated.page, "http://127.0.0.1:1", "/nowhere"), options)).rejects.toThrow("navigated away");
  expect(navigated.inputs.filter((input) => input === "key ControlOrMeta+Enter")).toHaveLength(1);
  const wrong = fakePage({ rows: HOUSE_ROWS, keyboardWall: { focusAfter: 1, wallDelta: 2 } });
  const wrongDriver = createDriver(wrong.page, "http://127.0.0.1:1", "/nowhere");
  await check("plan-keyboard-wall").run(wrongDriver, options);
  expect(wrongDriver.notes.some((note) => note.includes("wall"))).toBe(true);
  const notUndone = fakePage({ rows: HOUSE_ROWS, keyboardWall: { focusAfter: 1, undoNoop: true } });
  const undoDriver = createDriver(notUndone.page, "http://127.0.0.1:1", "/nowhere");
  await check("plan-keyboard-wall").run(undoDriver, options);
  expect(undoDriver.notes.some((note) => note.includes("one undo"))).toBe(true);
});


const calibratedDriver = (page: any) => Object.assign(createDriver(page, "http://127.0.0.1:1", "/nowhere"), { at: (x: number, y: number) => [x, y] as const });

test("keyboard-only Section dimension picks two anchors and places its line", async () => {
  const { page, inputs } = fakePage({ rows: HOUSE_ROWS, keyboardDimension: { focusAfter: 2 } });
  const driver = calibratedDriver(page);
  await check("section-keyboard-dimension").run(driver, options);
  expect(driver.notes).toEqual([]);
  const keys = inputs.filter((input) => input.startsWith("key "));
  const start = keys.indexOf("key Shift+D");
  expect(keys.slice(start - 2, start)).toEqual(["key Tab", "key Tab"]);
  expect(keys.slice(start, start + 7)).toEqual(["key Shift+D", "key ControlOrMeta+ArrowRight", "key ControlOrMeta+Enter", "key ControlOrMeta+Shift+ArrowRight", "key ControlOrMeta+Enter", "key ControlOrMeta+Shift+ArrowUp", "key ControlOrMeta+Enter"]);
  expect(keys.filter((key) => key === "key ControlOrMeta+z")).toHaveLength(1);
  const first = inputs.indexOf("key Shift+D"), last = inputs.lastIndexOf("key ControlOrMeta+Enter");
  expect(inputs.slice(first, last + 1).some((input) => /^(left |click |right |drag)/u.test(input))).toBe(false);
  const selected = parseGapOptions(["--group", "gaps-annotations", "--checks", "section-keyboard-dimension"], { BIM_SMOKE_URL: "http://127.0.0.1:1", BIM_SMOKE_OUTPUT_DIR: "/nowhere" }).checks;
  expect(languageRuns(selected).map(([language]) => language)).toEqual(["en", "de"]);
});

test("keyboard Section dimension stops on focus or tool failure and reports a bad undo", async () => {
  const blocked = fakePage({ rows: HOUSE_ROWS, keyboardDimension: { focusAfter: 300 } });
  await expect(check("section-keyboard-dimension").run(calibratedDriver(blocked.page), options)).rejects.toThrow("Section surface");
  expect(blocked.inputs.filter((input) => input === "key Tab")).toHaveLength(256);
  expect(blocked.inputs).not.toContain("key Shift+D");
  const unarmed = fakePage({ rows: HOUSE_ROWS, keyboardDimension: { focusAfter: 1, announcement: "" } });
  await expect(check("section-keyboard-dimension").run(calibratedDriver(unarmed.page), options)).rejects.toThrow("dimension tool");
  expect(unarmed.inputs).not.toContain("key ControlOrMeta+Enter");
  const lost = fakePage({ rows: HOUSE_ROWS, keyboardDimension: { focusAfter: 1, loseFocusAt: 1 } });
  await expect(check("section-keyboard-dimension").run(calibratedDriver(lost.page), options)).rejects.toThrow("lost focus");
  expect(lost.inputs.filter((input) => input === "key ControlOrMeta+Enter")).toHaveLength(1);
  const navigated = fakePage({ rows: HOUSE_ROWS, keyboardDimension: { focusAfter: 1, navigateAt: 1 } });
  await expect(check("section-keyboard-dimension").run(calibratedDriver(navigated.page), options)).rejects.toThrow("navigated away");
  expect(navigated.inputs.filter((input) => input === "key ControlOrMeta+Enter")).toHaveLength(1);
  const wrong = fakePage({ rows: HOUSE_ROWS, keyboardDimension: { focusAfter: 1, dimensionDelta: 2 } });
  const wrongDriver = calibratedDriver(wrong.page);
  await check("section-keyboard-dimension").run(wrongDriver, options);
  expect(wrongDriver.notes.some((note) => note.includes("dimension"))).toBe(true);
  const noUndo = fakePage({ rows: HOUSE_ROWS, keyboardDimension: { focusAfter: 1, undoNoop: true } });
  const driver = calibratedDriver(noUndo.page);
  await check("section-keyboard-dimension").run(driver, options);
  expect(driver.notes.some((note) => note.includes("one undo"))).toBe(true);
});

test("visual evidence can preserve an in-progress frame", async () => {
  let frames = 0;
  const { page, inputs } = fakePage({ rows: HOUSE_ROWS, drawing: () => "frame-" + frames++ });
  const captured: Check = {
    id: "busy", group: "gaps-large-ifc", look: "the active import",
    async run(driver) {
      const screenshot = "00-active-import.png";
      await driver.page.screenshot({ path: join(driver.out, screenshot) });
      return screenshot;
    },
  };
  const [result] = await runChecks(createDriver(page, "http://127.0.0.1:1", "/nowhere"), [captured], options, [], () => undefined);
  expect(result?.findings).toEqual([]);
  expect(result?.status).toBe("look");
  expect(result?.screenshot).toBe("00-active-import.png");
  expect(inputs.filter(input => input.startsWith("shot "))).toEqual(["shot 00-active-import.png"]);
});

test("semantic preview takes native snapshots outside the active gesture and after undo", async () => {
  const events: string[] = [];
  let phase = "before", moves = 0;
  const wall = (x: number) => ({ storey:"ground",axis:{Line:{start:{x:0,y:0},end:{x,y:0}}} });
  const surface = {
    evaluate: async () => true,
    getAttribute: async () => moves === 0 ? null : JSON.stringify([{kind:"segment",from:[0,0,0.02],to:[moves,0,0.02]}]),
  };
  const driver = {
    show: async () => {}, visible: async () => true, surface: () => surface, settle: async () => {},
    page: {url: () => "http://127.0.0.1:6307"}, focus: async () => {}, properties: async () => {},
    counts: async () => ({wall: phase === "committed" ? 2 : 1}),
    node: () => ({ allInnerTexts: async () => ["Wall\n1"] }),
    press: async (key: string) => {
      if (key === "w") {phase = "armed";events.push(phase);}
      if (key === "ControlOrMeta+Enter") {phase = phase === "armed" ? "anchored" : "committed";events.push(phase);}
      if (key === "ControlOrMeta+Shift+ArrowRight") {moves++;events.push("move");}
    },
    undo: async () => {phase = "undone";events.push(phase);},
    action: async (_window: string, command: string, args: unknown) => {
      expect(command).toBe("exportModel");expect(args).toEqual({format:"json"});
    },
    download: async (_name: string, run: () => Promise<void>) => {
      await run();
      events.push(`snapshot:${phase}`);
      return Buffer.from(JSON.stringify({
        walls: phase === "committed" ? {existing:wall(10),new:wall(2)} : {existing:wall(10)},
        sites:{site:{elevation:0}},buildings:{building:{site:"site",origin:{x:0,y:0},rotation:0,elevation:0}},
        storeys:{ground:{building:"building",level:0}},
      }));
    },
  };
  await OPTIONAL_CHECKS.find(row => row.id === "wall-semantic-preview")!.run(driver as unknown as Driver, options);
  expect(events).toEqual(["snapshot:before","armed","anchored","move","move","committed","snapshot:committed","undone","snapshot:undone"]);
});

test("sheet viewport evidence records the moving preview before the visible commit", async () => {
  const events: string[] = [];
  let frame = "blank";
  const evidence = {
    out: "/evidence",
    page: { screenshot: async () => { events.push("screenshot:" + frame); } },
    picture: async () => Buffer.from(frame),
    underPointer: async () => Buffer.from(frame),
    within: async (_window: string, x: number, y: number) => [x, y],
    arm: async () => { events.push("armed"); },
    hover: async ([x]: number[]) => { frame = "preview:" + x; events.push(frame); },
    changes: async (before: Buffer, _window: string, _what: string, look = async () => Buffer.from(frame)) => {
      const after = await look();
      expect(after.equals(before)).toBe(false);
      return after;
    },
    click: async () => { frame = "placed"; events.push(frame); },
    settle: async () => {},
  } as unknown as Parameters<typeof sheetViewportPreviewV1>[0];
  expect(check("sheet-displayed-ceiling-plan").look).toMatch(/reflected ceiling plan/);
  expect(await sheetViewportPreviewV1(evidence)).toBe("00-sheet-displayed-ceiling-plan-preview.png");
  expect(events).toEqual(["armed", "preview:0.35", "preview:0.5", "screenshot:preview:0.5", "placed"]);
});

test("viewport drag evidence runs while held and releases the pointer after a capture error",async()=>{
 const { page, inputs }=fakePage();
 const mouse=page.mouse;
 mouse.up=async()=>{inputs.push("released");};
 const driver=createDriver(page,"http://127.0.0.1:1","/nowhere");
 await driver.drag([1,1],[8,8],async()=>{inputs.push("captured");});
 expect(inputs).toEqual(["drag","captured","released"]);
 inputs.length=0;
 await expect(driver.drag([1,1],[8,8],async()=>{inputs.push("capture failed");throw Error("missing preview");})).rejects.toThrow("missing preview");
 expect(inputs).toEqual(["drag","capture failed","released"]);
});

test("role round trip validates document identity, read-only viewer and editable return", async () => {
  const calls: string[] = [];
  const original = { project: { name: "house" }, walls: { a: { name: "wall", axis: [1, 2] } } };
  let model: { project: { name: string }; walls: Record<string, { name: string; axis: number[] }> } = structuredClone(original), role = "editor";
  const ports = {
    identity: async () => { calls.push("identity:" + role); return "document-1"; },
    snapshot: async () => { calls.push("snapshot"); return structuredClone(model); },
    role: async (target: "editor" | "viewer") => { calls.push("role:" + target); role = target; },
    viewer: async () => { calls.push("viewer"); },
    edit: async () => { calls.push("edit"); model.walls.b = { name: "new", axis: [3, 4] }; },
    undo: async () => { calls.push("undo"); model = structuredClone(original); },
  };
  await roleRoundTripV1(ports);
  expect(calls).toEqual(["identity:editor", "snapshot", "role:viewer", "identity:viewer", "viewer", "role:editor", "identity:editor", "snapshot", "edit", "snapshot", "undo", "snapshot", "identity:editor"]);
  await expect(roleRoundTripV1({ ...ports, viewer: async () => { throw Error("viewer exposes mutation"); } })).rejects.toThrow("viewer exposes mutation");
  role = "editor";
  await expect(roleRoundTripV1({ ...ports, identity: async () => role === "viewer" ? "other" : "document-1" })).rejects.toThrow("different document");
  role = "editor";
  await expect(roleRoundTripV1({ ...ports, edit: async () => {} })).rejects.toThrow("did not add");
});

test("browser role gate uses the paired surface identities and preserves the document", async () => {
  const calls: string[] = [];
  let role = "editor", entries = 0, exposed = false, foreign = false, unindexed = false;
  const original = { walls: { a: { name: "wall" } } };
  let model: { walls: Record<string, { name: string }> } = structuredClone(original);
  const page = { waitForFunction: async (expression: string) => {
    const prefix = /^\((\[[^)]*\])\)\.some\(/u.exec(expression);
    if (!prefix) throw Error("expected wall IDs in viewer draw expression");
    const ids: string[] = JSON.parse(prefix[1]!);
    const canvas = { width: 100, height: 100, dataset: { worldGeometryVertices: "3", worldGeometryRevision: "1", worldGeometryDrawn: "a", worldGeometryMesh: "a" } };
    const scene = {
      matches: () => true,
      querySelector: (selector: string) => selector === "canvas[data-world-geometry-drawn]" ? canvas : null,
      getAttribute: (key: string) => key === "data-world-geometry-revision" ? "1" : JSON.stringify(key === "data-instances-json" ? [{ id: foreign ? "other" : "a", meshId: foreign ? "other" : "a" }] : [{ id: "a", data: { indices: unindexed ? [] : [0, 1, 2] } }]),
    };
    const document = { querySelectorAll: (selector: string) => { expect(selector).toContain("bim-view-world"); return [scene]; } };
    const invoke = new Function("document", "return (" + expression + ")");
    if (!invoke(document)) throw Error("viewer rendered a different model");
    calls.push("viewer-geometry:" + ids.join(","));
    return { dispose: async () => {} };
  }, locator: (selector: string) => ({
    selector,
    first() { return this; },
    locator() { return this; },
    async count() { return exposed ? 1 : 0; },
    async waitFor() {
      if (selector.includes("aria-pressed") && !selector.includes("roles." + role)) throw Error("wrong active role");
      if (selector.includes("bim-view-plan") && role !== "viewer") throw Error("missing viewer");
    },
    async boundingBox() { return { x: 0, y: 0, width: 100, height: 100 }; },
    async evaluate() { return [{ id: "document-1", current: true }]; },
  }) };
  const mock = {
    page, language: "en", out: "/nowhere",
    idle: async () => {}, press: async (key: string) => { calls.push("key:" + key); },
    click: async (target: { selector?: string }) => {
      if (target.selector?.includes("roles.viewer")) role = "viewer";
      if (target.selector?.includes("roles.editor")) role = "editor";
      calls.push("click:" + (target.selector ?? "plan"));
    },
    visible: async () => false, settle: async () => {},
    download: async (_name: string, action: () => Promise<void>) => { await action(); return Buffer.from(JSON.stringify(model)); },
    action: async (_window: string, action: string) => { calls.push("action:" + action); },
    show: async () => {}, focus: async () => {}, makeRoom: async () => {}, arm: async () => {},
    enter: async () => { if (++entries === 2) model.walls.b = { name: "new" }; },
    undo: async () => { model = structuredClone(original); },
  } as unknown as Driver;
  await check("surface-role-round-trip").run(mock, options);
  expect(calls).toContain("click:[id=\"playground.navbar.roles.viewer\"]");
  expect(calls).toContain("click:[id=\"playground.navbar.roles.editor\"]");
  expect(calls).toContain("viewer-geometry:a");
  expect(calls).toContain("key:w");
  expect(calls.filter(call => call === "action:exportModel")).toHaveLength(4);
  exposed = true;
  await expect(check("surface-role-round-trip").run(mock, options)).rejects.toThrow("viewer exposes");
  role = "editor"; exposed = false; foreign = true;
  await expect(check("surface-role-round-trip").run(mock, options)).rejects.toThrow("different model");
  role = "editor"; foreign = false; unindexed = true;
  await expect(check("surface-role-round-trip").run(mock, options)).rejects.toThrow("different model");
});

test("slab polygon cancellation clears the preview, preserves the model and starts clean", async () => {
  const options = { largeBytes: 4000, waits: 3 };
  const rows = parseGapOptions(["--group", "gaps-editing", "--checks", "slab-polygon-cancel"], { BIM_SMOKE_URL: "http://127.0.0.1:1", BIM_SMOKE_OUTPUT_DIR: "/nowhere" }).checks;
  expect(rows.map(row => row.id)).toEqual(["slab-polygon-cancel"]);
  expect(languageRuns(rows).map(([language]) => language)).toEqual(["en", "de"]);
  const original = { slabs: {}, walls: { a: { name: "wall" } } }, placed = { ...original, slabs: { slab1: { boundary: [{ point: { x: 5, y: 1 } }, { point: { x: 6, y: 1 } }, { point: { x: 6, y: 2 } }] } } };
  const run = async (afterCancel = original, final = original, preview = "preview", created = placed) => {
    const calls: string[] = []; let snapshot = 0, image = 0;
    const mock = {
      language: "en", out: "/nowhere", page: { getByText: () => ({ first() { return this; } }) },
      surface: () => ({ screenshot: async () => { calls.push("preview screenshot"); } }),
      word: () => "Create Slab type", visible: async () => false,
      focus: async () => { calls.push("focus"); }, arm: async () => { calls.push("arm"); },
      idle: async () => {}, action: async () => {}, settle: async () => {},
      at: (x: number, y: number) => [x, y], hover: async () => {}, click: async () => { calls.push("click"); },
      press: async (key: string) => { calls.push(key); }, undo: async () => { calls.push("undo"); },
      underPointer: async () => Buffer.from(["empty", preview, "empty"][image++]!),
      same: async (a: Buffer, b: Buffer) => a.equals(b),
      download: async (_name: string, action: () => Promise<void>) => { await action(); return Buffer.from(JSON.stringify([original, afterCancel, created, final][snapshot++])); },
    } as unknown as Driver;
    await rows[0]!.run(mock, options);
    return calls;
  };
  const calls = await run();
  expect(calls.filter(call => call === "click")).toHaveLength(6);
  expect(calls.indexOf("Escape")).toBeLessThan(calls.lastIndexOf("click"));
  expect(calls.indexOf("preview screenshot")).toBeLessThan(calls.indexOf("Escape"));
  expect(calls.at(-1)).toBe("undo");
  await expect(run({ ...original, slabs: { unwanted: {} } })).rejects.toThrow("cancelled slab changed");
  await expect(run(original, original, "empty")).rejects.toThrow("preview did not appear");
  await expect(run(original, placed)).rejects.toThrow("Undo did not restore");
  const stale = structuredClone(placed); stale.slabs.slab1.boundary[0]!.point.x = 1;
  await expect(run(original, original, "preview", stale)).rejects.toThrow("retained a cancelled polygon corner");
});

test("native file drag waits for a target highlight and clears a rejected attempt", async () => {
  const calls: unknown[] = [];
  const page = { context: () => ({ newCDPSession: async () => ({
    send: async (method: string, value: unknown) => { calls.push([method, value]); },
    detach: async () => { calls.push("detach"); },
  }) }) };
  const path = resolve(import.meta.dir, "fixtures", "office.ifc");
  const point = [42, 84] as const;
  const event = (type: string) => ["Input.dispatchDragEvent", { type, x: 42, y: 84, data: { items: [], files: [path], dragOperationsMask: 1 } }];
  await dispatchNativeFileDropV1(page, point, path, async () => { calls.push("highlight"); });
  expect(calls).toEqual([event("dragEnter"), event("dragOver"), "highlight", event("drop"), "detach"]);
  calls.length = 0;
  let error: unknown;
  try {
    await dispatchNativeFileDropV1(page, point, path, async () => { throw Error("No drop target"); });
  } catch (reason) { error = reason; }
  expect(error).toEqual(new Error("No drop target"));
  expect(calls).toEqual([event("dragEnter"), event("dragOver"), event("dragCancel"), "detach"]);
});

test("desktop IFC drop is available in both acceptance languages", () => {
  const env = { BIM_SMOKE_URL: "http://127.0.0.1:1", BIM_SMOKE_OUTPUT_DIR: "/nowhere" };
  const chosen = parseGapOptions(["--group", "gaps-files", "--checks", "ifc-file-drop"], env).checks;
  expect(chosen.map(row => row.id)).toEqual(["ifc-file-drop"]);
  expect(languageRuns(chosen).map(([language]) => language)).toEqual(["en", "de"]);
});

test("IFC drop cancels before reopening a file with the keyboard", async () => {
  const calls: string[] = [];
  const { page } = fakePage();
  const choice = {
    first() { return this; },
    count: async () => 2,
    isVisible: async () => true,
    isChecked: async () => true,
  };
  const dialog = {
    filter() { return this; },
    first() { return this; },
    waitFor: async ({ state }: { state: string }) => { calls.push("dialog " + state); },
    getByRole: () => choice,
  };
  page.getByRole = () => dialog;
  const notice = (name: string) => ({
    first() { return this; },
    filter({ hasText }: { hasText: string }) { calls.push("notice file " + hasText); return this; },
    waitFor: async () => { calls.push(name); },
  });
  page.locator = (selector: string) => notice(selector.includes("open-cancelled") ? "cancel notice" : "open notice");
  page.context = () => ({ newCDPSession: async () => ({
    send: async (_method: string, value: { type?: string }) => { calls.push(value.type ?? "unknown drag event"); },
    detach: async () => {},
  }) });
  let captures = 0;
  let opened = false;
  const driver: Driver = {
    ...createDriver(page, "http://127.0.0.1:1", "/nowhere"),
    counts: async () => {
      const current = captures++ === 0 || opened ? { wall: 6, opening: 6 } : { wall: 0, opening: 0 };
      calls.push("walls " + current.wall);
      return current;
    },
    boot: async () => { calls.push("blank"); },
    show: async () => {},
    within: async () => [44, 60],
    frame: () => ({ and: () => ({ waitFor: async ({ state }: { state: string }) => { calls.push("mark " + state); } }) }),
    download: async (name, action) => { calls.push(name); await action(); return Buffer.from(name.endsWith(".json") ? '{"walls":{}}' : "ISO-10303-21;"); },
    action: async (_window, id) => { calls.push(id); },
    press: async key => { calls.push(key); if (key === "Enter") opened = true; },
    settle: async () => {},
    expect: (condition, message) => { if (!condition) throw Error(message); },
  };
  const check = OPTIONAL_CHECKS.find(row => row.id === "ifc-file-drop")!;
  await check.run(driver, options);
  expect(calls).toEqual([
    "walls 6", "Desktop-Drop.ifc", "exportModel", "blank", "walls 0", "Drop-Blank-Before.json", "exportModel",
    "dragEnter", "dragOver", "mark visible", "drop", "mark hidden", "dialog visible",
    "Escape", "dialog hidden", "cancel notice", "Drop-Blank-After.json", "exportModel",
    "dragEnter", "dragOver", "mark visible", "drop", "mark hidden", "dialog visible",
    "notice file Desktop-Drop.ifc", "Enter", "dialog hidden", "open notice", "walls 6",
  ]);
});


test("DXF underlay reaches the placed plan and sheet export", async () => {
  const before = { underlays: { prior: { visible: true, file: "prior", on: { Storey: { storey: "ground" } } } }, sheets: {}, viewports: {}, views: { floor: { kind: "Plan", storey: "ground" } } };
  const after = { ...before, underlays: { ...before.underlays, added: { visible: true, file: "drawing", on: { Storey: { storey: "ground" } } } } };
  const placed = { ...after, sheets: { sheet: {} }, viewports: { vp: { sheet: "sheet", view: "floor" } } };
  const dxf = [0,"SECTION",2,"TABLES",0,"TABLE",2,"LAYER",0,"LAYER",2,"sheet-underlay",0,"ENDTAB",0,"ENDSEC",0,"SECTION",2,"ENTITIES",0,"POLYLINE",8,"sheet-underlay",10,0,20,0,0,"VERTEX",10,1,20,2,0,"VERTEX",10,3,20,4,0,"SEQEND",0,"ENDSEC",0,"EOF"].join("\n") + "\n";
  expect(importedUnderlayV1(before, after)).toBe("added");
  expect(() => importedUnderlayV1(before, before)).toThrow("exactly one");
  expect(() => importedUnderlayV1(before, { underlays: { ...after.underlays, added: { visible: false, file: "drawing" } } })).toThrow("not visible");
  expect(underlaySheetPlacementV1(after, placed, "added", "floor")).toBe("sheet");
  expect(() => underlaySheetPlacementV1(after, { ...placed, views: { floor: { kind: "Plan", storey: "other" } } }, "added", "floor")).toThrow("underlaid plan");
  expect(sheetUnderlayDxfV1(dxf)).toBe(1);
  expect(() => sheetUnderlayDxfV1(dxf.replace("2\nsheet-underlay", "2\nother"))).toThrow("declared");
  expect(() => sheetUnderlayDxfV1(dxf.replace("10\n3\n20\n4", "10\n1\n20\n2"))).toThrow("nondegenerate");
  const calls: string[] = []; let captures = 0;
  const driver = {
    focus: async (target: string) => { calls.push(`focus:${target}`); },
    action: async (target: string, action: string, args: unknown) => { calls.push(`action:${target}:${action}:${JSON.stringify(args)}`); },
    download: async (name: string, action: () => Promise<void>) => { await action(); if (name.endsWith(".dxf")) return Buffer.from(dxf); return Buffer.from(JSON.stringify([before, after, placed][captures++])); },
    chooseFile: async (path: string, action: () => Promise<void>) => { calls.push(`file:${path}`); await action(); },
    settle: async () => {}, selectedCount: async () => 0, arm: async () => {}, within: async () => [0, 0], click: async () => {},
    page: { locator: () => ({ first: () => ({ waitFor: async () => {}, getAttribute: async () => "floor" }) }) }, visible: async () => true,
  };
  const check = OPTIONAL_CHECKS.find(row => row.id === "sheet-dxf-underlay-import")!;
  await check.run(driver as any, { largeBytes: 0, waits: 0 });
  expect(calls.some(row => row.endsWith("/🖋️dxf/🧫️fixtures/plan.dxf"))).toBe(true);
  expect(calls).toContain(`action:plan:importUnderlay:{"page":"0"}`);
  expect(calls).toContain(`action:sheet:exportSheets:{"format":"dxf","sheet":"sheet"}`);
});

test("required file gate exercises the German wall axis through the field and verifies native reload",async()=>{
 const vector=JSON.parse(await readFile(join(import.meta.dirname,"bim-wall-axis-locale.vectors.json"),"utf8"));
 using oracle=new Database(":memory:");
 expect(oracle.query("select json_extract(?1, '$[2]') as x").get(JSON.stringify(vector.after))).toEqual({x:7.5});
 const checks=parseGapOptions(["--group","gaps-files"],{BIM_SMOKE_URL:"http://127.0.0.1:1",BIM_SMOKE_OUTPUT_DIR:"/nowhere"}).checks;
 const row=checks.find(check=>check.id==="wall-axis-locale-reload");
 expect(row).toBeDefined();expect(languageRuns(checks).find(([language])=>language==="de")![1]).toContain(row!);
 const required=await expectedGapChecksV1("gaps-files");
 expect(required.map((entry:{check:string})=>entry.check)).toContain("wall-axis-locale-reload-de");
 const incomplete=required.filter((entry:{check:string})=>entry.check!=="wall-axis-locale-reload-de").map((entry:{check:string;look:string|null})=>({group:"gaps-files",check:entry.check,status:entry.look?"look":"ok",look:entry.look}));
 expect(()=>validateGapReportV1({url:"http://127.0.0.1:1",checks:incomplete},"gaps-files","http://127.0.0.1:1",required)).toThrow();
 const wall=(x:number)=>({axis:{Line:{start:{x:0,y:0},end:{x,y:0}}}});
 const original={walls:{south:wall(10),other:{axis:{Line:{start:{x:0,y:1},end:{x:10,y:1}}}}}},edited={walls:{...original.walls,south:wall(7.5)}};
 let phase="before";const calls:string[]=[];
 const field={waitFor:async()=>{calls.push("visible");},fill:async(text:string)=>{calls.push(text);phase="edited";}};
 const driver={
  language:"de",idle:async()=>{},press:async(key:string)=>{calls.push(key);},at:(x:number,y:number)=>[x,y],click:async()=>{},
  settle:async()=>{},properties:async()=>{calls.push("properties");},node:(id:string)=>{expect(id).toBe("bim-properties.axis.input");return field;},
  download:async(name:string,action:()=>Promise<void>)=>{calls.push(name);await action();return Buffer.from(JSON.stringify(phase==="before"?original:edited));},
  action:async(_window:string,command:string,args:unknown)=>{expect(command).toBe("exportModel");expect(args).toEqual({format:"json"});},
  reload:async()=>{calls.push("reload");phase="reopened";},
 };
 await row!.run(driver as unknown as Driver,options);
 expect(calls).toContain(vector.input.de);
 expect(calls.filter(value=>value.startsWith("Wall-Axis-"))).toEqual(["Wall-Axis-Before.json","Wall-Axis-Edited.json","Wall-Axis-Reopened.json"]);
 expect(calls.indexOf("reload")).toBeGreaterThan(calls.indexOf("Wall-Axis-Edited.json"));
});

test("wall axis proof rejects wrong endpoints, collateral changes and a stale reload",async()=>{
 const wall=(x:number)=>({axis:{Line:{start:{x:0,y:0},end:{x,y:0}}}});
 const original={walls:{south:wall(10),other:wall(2)}},good={walls:{south:wall(7.5),other:wall(2)}};
 for(const [edited,reopened,reason] of [[original,original,"requested endpoints"],[{walls:{south:wall(7.5),other:wall(4)}},good,"another wall"],[good,original,"Reload"]] as const){
  let count=0;
  await expect(wallAxisRoundTripV1({read:async()=>[original,edited,reopened][count++]!,edit:async()=>{},reload:async()=>{}},"de")).rejects.toThrow(reason);
 }
});

test("closing a view requires its visible close control and detached tab and surface", async () => {
  for (const failed of ["none", "close", "tab", "surface"]) {
    const calls: string[] = [];
    const close = { async waitFor({state}: {state: string}) { calls.push("close:" + state); if (failed === "close") throw Error("missing close"); } };
    const tab = {
      locator() { return { getByRole() { return { first() { return close; } }; } }; },
      async waitFor({state}: {state: string}) { calls.push("tab:" + state); if (state === "detached" && failed === "tab") throw Error("tab retained"); },
    };
    const surface = { async waitFor({state}: {state: string}) { calls.push("surface:" + state); if (failed === "surface") throw Error("surface retained"); } };
    const driver = { tab: () => tab, surface: () => surface, click: async () => { calls.push("click"); } } as unknown as Driver;
    if (failed === "none") {
      await closeWindow(driver, "section");
      expect(calls).toEqual(["tab:visible", "close:visible", "click", "tab:detached", "surface:detached"]);
    } else await expect(closeWindow(driver, "section")).rejects.toThrow();
  }
});
