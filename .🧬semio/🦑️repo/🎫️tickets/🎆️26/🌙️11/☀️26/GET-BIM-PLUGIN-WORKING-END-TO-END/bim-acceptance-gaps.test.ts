import { expect, test } from "bun:test";
import { mkdtemp, open, readFile, rm, stat } from "node:fs/promises";
import { join } from "node:path";
import { CHECKS, GROUPS, languageRuns, parseGapOptions, runChecks, type Check } from "./bim-acceptance-gaps.ts";
import { createDriver } from "./bim-editor-driver.ts";
import { ifcGuid, wallLines, writeLargeIfc } from "./bim-large-ifc.ts";
import { scenariosV1 } from "./bim-acceptance-runner.mjs";

/** 🎭️ A page that records every input and shows, for every window, a picture of the state the input left: Playwright's shape as far as the driver uses it. */
function fakePage(shows: { rows?: Record<string, number>; drawing?: () => string; invisible?: RegExp; labels?: { raw: string[]; cut: string[] } } = {}) {
  const inputs: string[] = [];
  const locator = (selector: string): any => ({
    selector,
    first: () => locator(selector),
    nth: (index: number) => locator(`${selector}#${index}`),
    or: (other: any) => locator(`${selector}|${other.selector}`),
    filter: () => locator(selector),
    locator: (inner: string) => locator(`${selector} ${inner}`),
    getByRole: (role: string, query?: { name?: unknown }) => locator(`${selector} role=${role} ${String(query?.name ?? "")}`),
    count: async () => 1,
    click: async () => { inputs.push(`click ${selector}`); },
    waitFor: async () => undefined,
    isVisible: async () => !shows.invisible?.test(selector),
    isChecked: async () => true,
    innerText: async () => `1 issues imported, 0 skipped. ${selector}`,
    allInnerTexts: async () => [selector],
    inputValue: async () => "",
    getAttribute: async () => "false",
    boundingBox: async () => ({ x: 0, y: 0, width: 1000, height: 800 }),
    screenshot: async () => Buffer.from(shows.drawing?.() ?? "still"),
    evaluateAll: async () => Object.entries(shows.rows ?? {}).map(([kind, count]) => [`${kind}.count`, `${kind}\n${count}`]),
  });
  const page = {
    context: () => ({ newCDPSession: async () => ({ send: async (method: string, params: { type?: string }) => { if (params.type) inputs.push(`touch ${params.type}`); }, detach: async () => undefined }) }),
    locator,
    getByRole: (role: string, query?: { name?: unknown }) => locator(`role=${role} ${String(query?.name ?? "")}`),
    getByText: (text: unknown) => locator(`text=${String(text)}`),
    keyboard: { press: async (key: string) => { inputs.push(`key ${key}`); }, type: async (text: string) => { inputs.push(`type ${text}`); }, down: async (key: string) => { inputs.push(`down ${key}`); }, up: async (key: string) => { inputs.push(`up ${key}`); } },
    mouse: { click: async (x: number, y: number, options?: { button?: string }) => { inputs.push(`${options?.button ?? "left"} ${Math.round(x)},${Math.round(y)}`); }, dblclick: async () => { inputs.push("double"); }, move: async () => undefined, down: async () => { inputs.push("drag"); }, up: async () => undefined },
    screenshot: async ({ path }: { path?: string }) => { if (path) inputs.push(`shot ${path.split("/").at(-1)}`); return Buffer.from("part"); },
    waitForTimeout: async () => undefined,
    waitForEvent: async (name: string) => (name === "download" ? { saveAs: async () => undefined } : { setFiles: async () => undefined }),
    goto: async () => undefined,
    reload: async () => undefined,
    evaluate: async (script: unknown, argument?: { audit?: boolean }) => {
      if (typeof script === "string") return { rows: [{ changeMs: 40 }] };
      if (argument?.audit) return shows.labels ?? { raw: [], cut: [] };
      return { share: 0.2, box: { left: 0.1, top: 0.2, width: 0.6, height: 0.6 * (6.3 / 10.3) * 1.25 } };
    },
  };
  return { page, inputs };
}

const HOUSE_ROWS = { building: 1, storey: 2, wall: 6, opening: 6 };
const options = { largeBytes: 4000, waits: 3 };
const check = (id: string): Check => CHECKS.find((row) => row.id === id)!;

/** 🎬️ Runs checks on a fake page whose plan changes with every picture taken after the calibration. */
async function run(ids: readonly string[], shows: Parameters<typeof fakePage>[0] = {}) {
  let pictures = 0;
  const { page, inputs } = fakePage({ rows: HOUSE_ROWS, drawing: () => `state ${pictures++}`, ...shows });
  const lines: string[] = [];
  const results = await runChecks(createDriver(page, "http://127.0.0.1:1", "/nowhere"), ids.map(check), options, [], (line) => lines.push(line));
  return { results, inputs, lines };
}

test("every hand check and every later addition has a browser check in a known group", () => {
  expect(CHECKS.length).toBe(29);
  expect(new Set(CHECKS.map((row) => row.id)).size).toBe(CHECKS.length);
  expect([...new Set(CHECKS.map((row) => row.group))]).toEqual([...GROUPS]);
  for (const id of ["text-edit", "dimension-follows", "viewport-move", "hidden-group-cut", "grouping", "section-annotations", "markers-open-views", "bcf-import", "large-ifc", "ifc-export-groups-notes"]) expect(check(id)).toBeDefined();
});

test("the runner has one scenario for every group", () => {
  expect(scenariosV1.filter((row: { script?: string }) => row.script === "bim-acceptance-gaps.ts").map((row: { name: string }) => row.name)).toEqual([...GROUPS]);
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

test("the context menu checks use the right button, both menu keys and a held finger", async () => {
  const plan = await run(["context-pick"]);
  expect(plan.inputs.filter((input) => input.startsWith("right ")).length).toBe(6);
  expect(plan.inputs).toContain("key Shift+F10");
  expect(plan.inputs).toContain("key ContextMenu");
  const touch = await run(["context-pick-touch"]);
  expect(touch.inputs.filter((input) => input.startsWith("touch "))).toEqual(Array.from({ length: 4 }, () => ["touch touchStart", "touch touchEnd"]).flat());
  expect(touch.inputs.some((input) => input.startsWith("right "))).toBe(false);
});

test("an unchanged drawing fails a check that expects a change", async () => {
  const { results } = await run(["hide-isolate"], { drawing: () => "still" });
  expect(results[0]!.status).toBe("failed");
});

test("one check of every group runs again in German", () => {
  const runs = languageRuns(CHECKS);
  expect(runs.map(([language]) => language)).toEqual(["en", "de"]);
  expect([...new Set(runs[1]![1].map((row) => row.group))]).toEqual([...GROUPS]);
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
  expect(clicked).toContain("Wandtyp anlegen");
});

test("options name a group or checks and refuse what is unknown", () => {
  const env = { BIM_SMOKE_URL: "http://127.0.0.1:6307/", BIM_SMOKE_OUTPUT_DIR: "/tmp/o", BIM_SMOKE_GROUP: "gaps-groups" };
  expect(parseGapOptions([], env).checks.map((row) => row.id)).toEqual(["grouping", "context-pick", "context-pick-touch", "context-pick-views", "hidden-group-cut"]);
  expect(parseGapOptions(["--group", "gaps-files", "--checks", "bcf-import"], env).checks.map((row) => row.id)).toEqual(["bcf-import"]);
  expect(parseGapOptions([], { ...env, BIM_SMOKE_GROUP: undefined }).checks.length).toBe(CHECKS.length);
  expect(() => parseGapOptions(["--group", "nope"], env)).toThrow();
  expect(() => parseGapOptions(["--checks", "nope"], env)).toThrow();
  expect(() => parseGapOptions(["--large-mb", "0"], env)).toThrow();
});

test("the large file has the asked size, unique ids and complete references", async () => {
  expect(ifcGuid(1).length).toBe(22);
  expect(wallLines(0, 13).text).toContain("IFCWALL(");
  const directory = await mkdtemp(join(process.env.TMPDIR ?? "/tmp", "bim-large-"));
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
