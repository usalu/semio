/** 🧮️ The pure half of the model-from-scratch scenario: the command line, the input ledger, the model the steps must produce, the plan calibration and the verdicts. */
import { resolve } from "node:path";

export type Options = Readonly<{ url: string; out: string; steps: readonly string[] | null }>;
export type Counts = Readonly<Record<string, number>>;
export type Effort = { clicks: number; keys: number; wheel: number };
export type StepResult = Effort & { step: string; ms: number; passed: boolean; screenshot: string | null; findings: string[] };
export type Point = readonly [number, number];
export type Box = Readonly<{ left: number; top: number; width: number; height: number }>;

/** 🧾️ The command line or the acceptance runner's environment, refused whole when a flag is unknown or a value is missing. */
export function parseScenarioOptions(argv: readonly string[], env: Readonly<Record<string, string | undefined>>): Options {
  const values: Record<string, string> = { url: env.BIM_SMOKE_URL ?? "", out: env.BIM_SMOKE_OUTPUT_DIR ?? "", steps: "" };
  for (let index = 0; index < argv.length; index += 2) {
    const flag = argv[index]!.replace(/^--/u, "");
    if (!argv[index]!.startsWith("--") || !(flag in values) || argv[index + 1] === undefined) throw new Error(`unknown or unfinished option ${argv[index]}`);
    values[flag] = argv[index + 1]!;
  }
  if (!values.url || !values.out) throw new Error("--url and --out (or BIM_SMOKE_URL and BIM_SMOKE_OUTPUT_DIR) are required");
  return { url: new URL(values.url).origin, out: resolve(values.out), steps: values.steps ? values.steps.split(",") : null };
}

/** 🏠️ The building the scenario draws, in plan metres. */
export const HOUSE = {
  storeys: 2,
  width: 10,
  depth: 6,
  wallThickness: 0.3,
  outer: ["0, 0", "10<0", "6<90", "10<180", "6<270"],
  inner: [["4, 0", "6<90"], ["4, 3", "6<0"]],
  grid: [["0, -2", "0, 8"], ["4, -2", "4, 8"], ["10, -2", "10, 8"], ["-2, 0", "12, 0"], ["-2, 6", "12, 6"]],
  doors: [[2, 0], [4, 1.5]] as readonly Point[],
  windows: [[7, 0], [10, 4.5], [2, 6], [7, 6]] as readonly Point[],
} as const;

/** 🔢️ What each step adds to the model: element kind (the key of the properties summary row) to how many more there are afterwards. */
export const ADDS: Readonly<Record<string, Counts>> = {
  "first-tool": { site: 1, building: 1, storey: 1, view: 1, material: 1, "wall-type": 1, wall: 1 },
  storeys: { site: 1, building: 1, storey: HOUSE.storeys },
  grid: { grid: HOUSE.grid.length },
  "outer-walls": { "wall-type": 1, wall: HOUSE.outer.length - 1 },
  "inner-walls": { wall: HOUSE.inner.length },
  openings: { opening: HOUSE.doors.length + HOUSE.windows.length },
  slab: { "slab-type": 1, slab: 1 },
  stair: { stair: 1 },
  roof: { "roof-type": 1, roof: 1 },
  "copy-storey": { wall: HOUSE.outer.length - 1 + HOUSE.inner.length },
  "second-wall-type": { "wall-type": 1 },
  schedule: { schedule: 1 },
  dimension: { dimension: 1 },
  section: { view: 1 },
  sheet: { sheet: 1, viewport: 1 },
};

/** ➕️ The counts after `added` on top of `before`. */
export function expectedCounts(before: Counts, added: Counts): Counts {
  const next: Record<string, number> = { ...before };
  for (const [kind, count] of Object.entries(added)) next[kind] = (next[kind] ?? 0) + count;
  return next;
}

/** ⚖️ One sentence for every kind whose count differs; a missing kind counts as none. */
export function countDifferences(expected: Counts, found: Counts, kinds: readonly string[] = Object.keys({ ...expected, ...found })): string[] {
  return [...kinds].sort().filter((kind) => (expected[kind] ?? 0) !== (found[kind] ?? 0)).map((kind) => `${kind}: expected ${expected[kind] ?? 0}, found ${found[kind] ?? 0}`);
}

/** 📏️ The first number of a shown quantity, `10.00 m` and `10,00 m` alike. */
export function shownNumber(text: string): number | null {
  const found = /-?\d+(?:[.,]\d+)?/u.exec(text);
  return found ? Number(found[0].replace(",", ".")) : null;
}

/** 🧭️ Plan metres to page pixels, from the pixels the drawn outer walls cover: one scale for both axes, y growing upwards. */
export function calibrate(drawn: Box, width: number = HOUSE.width, depth: number = HOUSE.depth, thickness: number = HOUSE.wallThickness): (x: number, y: number) => Point {
  const scale = (drawn.width / (width + thickness) + drawn.height / (depth + thickness)) / 2;
  if (!(scale > 0) || Math.abs(drawn.width / (width + thickness) / scale - 1) > 0.03) throw new Error(`the drawn walls cover ${Math.round(drawn.width)} x ${Math.round(drawn.height)} px, which is not a ${width} x ${depth} m outline`);
  const centre: Point = [drawn.left + drawn.width / 2, drawn.top + drawn.height / 2];
  return (x, y) => [centre[0] + (x - width / 2) * scale, centre[1] - (y - depth / 2) * scale];
}

/** 🧾️ The effort of one step and of the whole run, and the steps an author would find cumbersome. */
export function ledger(results: readonly StepResult[]) {
  const total = results.reduce((sum, row) => ({ clicks: sum.clicks + row.clicks, keys: sum.keys + row.keys, wheel: sum.wheel + row.wheel, ms: sum.ms + row.ms }), { clicks: 0, keys: 0, wheel: 0, ms: 0 });
  return {
    total,
    failed: results.filter((row) => !row.passed).map((row) => row.step),
    heaviest: [...results].sort((left, right) => right.clicks + right.keys - left.clicks - left.keys).slice(0, 5).map((row) => ({ step: row.step, clicks: row.clicks, keys: row.keys })),
    findings: results.flatMap((row) => row.findings.map((finding) => `${row.step}: ${finding}`)),
  };
}

/** 🔬️ The IFC classes the reader must count for a model with these counts. */
export function ifcExpectations(model: Counts): Counts {
  return { IfcBuilding: model.building ?? 0, IfcBuildingStorey: model.storey ?? 0, IfcWall: model.wall ?? 0, IfcDoor: HOUSE.doors.length, IfcWindow: HOUSE.windows.length, IfcSlab: model.slab ?? 0, IfcStair: model.stair ?? 0, IfcRoof: model.roof ?? 0, IfcGrid: model.grid ? 1 : 0 };
}
