import type { Driver } from "./bim-editor-driver.ts";
import type { SectionFixtureProduct } from "./bim-section-pagination-ifc.ts";

type RecordValue = Record<string, unknown>;
type Point = Readonly<{ x: number; y: number }>;

const tolerance = 0.000001;
const near = (a: unknown, b: number): boolean => typeof a === "number" && Number.isFinite(a) && Math.abs(a - b) <= tolerance;
function record(value: unknown): RecordValue {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new Error("Expected native model record");
  return value as RecordValue;
}
function member(map: RecordValue, key: unknown): RecordValue {
  if (typeof key !== "string" || !Object.hasOwn(map, key)) throw new Error("Missing native model key " + String(key));
  return record(map[key]);
}
function point(value: unknown): Point {
  const { x, y } = record(value);
  if (typeof x !== "number" || !Number.isFinite(x) || typeof y !== "number" || !Number.isFinite(y)) {
    throw new Error("Expected finite native model point");
  }
  return { x, y };
}

function checkWall(model: RecordValue, wall: RecordValue, product: SectionFixtureProduct): boolean {
  const line = record(record(wall.axis).Line);
  const a = point(line.start), b = point(line.end);
  const type = member(record(model.wall_types), wall.wall_type);
  if (!Array.isArray(type.layers)) return false;
  const thickness = type.layers.reduce((sum, layer) => {
    const thickness = record(layer).thickness;
    return typeof thickness === "number" ? sum + thickness : NaN;
  }, 0);
  const [x, y] = product.centre, [width, depth] = product.size;
  return wall.location === "Center" && near(a.y, y) && near(b.y, y) &&
    near(Math.min(a.x, b.x), x - width / 2) && near(Math.max(a.x, b.x), x + width / 2) && near(thickness, depth);
}

function checkColumn(model: RecordValue, column: RecordValue, product: SectionFixtureProduct): boolean {
  const origin = point(column.position);
  const type = member(record(model.column_types), column.column_type);
  const profile = record(record(type.profile).Rectangle);
  return near(origin.x, product.centre[0]) && near(origin.y, product.centre[1]) && near(column.rotation, 0) &&
    near(profile.width, product.size[0]) && near(profile.depth, product.size[1]);
}

/** 🪪 Verifies that the native download preserves each untagged IFC product and its drafted dimensions. */
export function expectedSectionPaginationIdsV1(
  snapshot: unknown,
  authored: readonly SectionFixtureProduct[],
  pageSize: number,
): Readonly<{ orderedIds: readonly string[]; storey: string }> {
  if (!Number.isSafeInteger(pageSize) || pageSize < 1 || authored.length <= pageSize) {
    throw new Error("Expected at least two authored Section pages");
  }
  const model = record(snapshot);
  const walls = record(model.walls), columns = record(model.columns), storeys = record(model.storeys);
  if (Object.keys(walls).length !== authored.filter(row => row.kind === "wall").length ||
      Object.keys(columns).length !== authored.filter(row => row.kind === "column").length) {
    throw new Error("Native import did not preserve the exact Section fixture population");
  }
  const ids = new Set<string>();
  let storey: string | null = null;
  for (const [index, product] of authored.entries()) {
    if (!/^[0-3][0-9A-Za-z_$]{21}$/u.test(product.guid)) throw new Error("Invalid authored IFC GUID");
    const id = "ifc-" + product.guid;
    if (ids.has(id)) throw new Error("Repeated authored IFC product " + id);
    ids.add(id);
    const row = member(product.kind === "wall" ? walls : columns, id);
    if (typeof row.storey !== "string" || !Object.hasOwn(storeys, row.storey) ||
        (storey !== null && storey !== row.storey) || row.name !== "Section target " + (index + 1) ||
        !near(row.base_offset, 0) || !near(record(record(row.top).Unconnected).height, product.height) ||
        !(product.kind === "wall" ? checkWall(model, row, product) : checkColumn(model, row, product))) {
      throw new Error("Native imported Section target differs from the authored fixture: " + id);
    }
    storey = row.storey;
  }
  const orderedIds = Object.freeze([...ids].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))));
  return Object.freeze({ orderedIds, storey: storey! });
}

/** 📥 Reads native exported model data through the mounted driver's actual download control. */
export async function readSectionPaginationSnapshotV1(driver: Pick<Driver, "action" | "download">, name: string): Promise<unknown> {
  const bytes = await driver.download(name, () => driver.action("plan", "exportModel", { format: "json" }));
  return JSON.parse(bytes.toString("utf8"));
}

/** 📥 Gets the independently verified Outline target IDs from the mounted editor's native model download. */
export async function exportSectionPaginationIdsV1(
  driver: Pick<Driver, "action" | "download">,
  authored: readonly SectionFixtureProduct[],
  pageSize: number,
): Promise<ReturnType<typeof expectedSectionPaginationIdsV1>> {
  return expectedSectionPaginationIdsV1(await readSectionPaginationSnapshotV1(driver, "section-pagination-native.json"), authored, pageSize);
}

/** 📐 Verifies the exact authored cut and look side in the native model before trusting mounted Outline rows. */
export function requireSectionPaginationCutV1(
  before: unknown,
  after: unknown,
  expected: Readonly<{ start: readonly [number, number]; end: readonly [number, number]; depth: number }>,
  storey: string,
): string {
  const prior = record(before), result = record(after);
  const oldViews = prior.views === undefined ? {} : record(prior.views);
  const vertical = (value: unknown) => ["Section", "Elevation"].includes(String(record(value).kind));
  if (Object.values(oldViews).some(vertical)) {
    throw new Error("Section pagination fixture has an existing vertical view");
  }
  const building = member(record(result.storeys), storey).building;
  const views = record(result.views);
  const added = Object.keys(views).filter(key => !Object.hasOwn(oldViews, key));
  if (added.length !== 1) throw new Error("Expected one native view from the typed Section marker");
  const key = added[0]!;
  const view = member(views, key);
  if (typeof building !== "string" || !building || view.kind !== "Section" || view.building !== building ||
      !near(view.depth, expected.depth) || view.hidden === true) {
    throw new Error("Native view was not the expected Section and depth");
  }
  if (Object.values(views).filter(vertical).length !== 1) {
    throw new Error("The authored Section must be the only vertical view");
  }
  const plane = record(view.plane);
  const start = point(plane.start), end = point(plane.end);
  if (!near(start.x, expected.start[0]) || !near(start.y, expected.start[1]) ||
      !near(end.x, expected.end[0]) || !near(end.y, expected.end[1])) {
    throw new Error("Native Section cut or direction differs from the typed marker");
  }
  return key;
}
