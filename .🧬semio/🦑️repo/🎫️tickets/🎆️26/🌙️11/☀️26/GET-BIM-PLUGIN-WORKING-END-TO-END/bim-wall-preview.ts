type PreviewPortsV1 = Readonly<{ count(): Promise<number>; walls?(): Promise<ReadonlyMap<string, SegmentV1>>; read(): Promise<string | null>; anchor(): Promise<void>; move(): Promise<void>; commit(): Promise<void>; undo(): Promise<void>; wait(): Promise<void> }>;

const POINT_TOLERANCE = 1e-6;

/** 🧱️ Reads finite nondegenerate world-space segments from the authored preview. */
export function wallSegmentsV1(raw: string | null): string[] {
  if (raw === null) return [];
  let items: unknown; try { items = JSON.parse(raw); } catch { return []; }
  if (!Array.isArray(items)) return [];
  return items.flatMap((item) => {
    if (!item || item.kind !== "segment" || !Array.isArray(item.from) || !Array.isArray(item.to) || item.from.length !== 3 || item.to.length !== 3 || ![...item.from, ...item.to].every((n) => typeof n === "number" && Number.isFinite(n)) || Math.hypot(...item.from.map((n: number, i: number) => n - item.to[i])) <= POINT_TOLERANCE) return [];
    return [JSON.stringify([item.from, item.to])];
  }).sort();
}

type PointV1 = readonly [number, number, number];
type SegmentV1 = readonly [PointV1, PointV1];
const distance = (a: PointV1, b: PointV1) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

/** ⚓ Requires a common fixed endpoint and a meaningfully moved opposite endpoint. */
export function heldWallSegmentV1(first: SegmentV1, second: SegmentV1): boolean {
  return [0, 1].some(a => [0, 1].some(b => distance(first[a]!, second[b]!) <= POINT_TOLERANCE && distance(first[1 - a]!, second[1 - b]!) > POINT_TOLERANCE));
}


const records = (value: unknown) => value && typeof value === "object" && !Array.isArray(value) ? value as Record<string, any> : null;
const finite = (value: unknown): value is number => typeof value === "number" && Number.isFinite(value);

/** 📐 Projects the straight, ground-level walls of the near-origin acceptance house into the World preview frame. */
export function nativeGroundWallAxesV1(model: unknown): ReadonlyMap<string, SegmentV1> {
  const snapshot = records(model);
  const buildings = records(snapshot?.buildings), sites = records(snapshot?.sites), storeys = records(snapshot?.storeys), walls = records(snapshot?.walls);
  if (!buildings || !sites || !storeys || !walls || Object.keys(buildings).length !== 1) throw Error("Native acceptance house inventory unavailable");
  const [buildingId, building] = Object.entries(buildings)[0]!;
  const site = sites[building?.site];
  const levels = Object.entries(storeys);
  const ground = levels.filter(([, storey]) => storey?.level === 0);
  if (ground.length !== 1 || levels.some(([, storey]) => storey?.building !== buildingId || !Number.isSafeInteger(storey.level) || storey.level < 0)) throw Error("Expected one ground storey in the acceptance house");
  const coordinates = [building?.origin?.x, building?.origin?.y, building?.rotation, building?.elevation, site?.elevation];
  if (!coordinates.every(finite)) throw Error("Native acceptance house placement unavailable");
  const [x, y, rotate, buildingElevation, siteElevation] = coordinates as [number, number, number, number, number];
  const z = siteElevation + buildingElevation + 0.02;
  const cos = Math.cos(rotate), sin = Math.sin(rotate);
  const result = new Map<string, SegmentV1>();
  for (const [id, wall] of Object.entries(walls)) {
    if (wall?.storey !== ground[0]![0]) throw Error("Acceptance house wall is outside the ground storey");
    const line = wall?.axis?.Line;
    const project = (point: {x?: unknown; y?: unknown} | undefined): PointV1 => {
      if (!finite(point?.x) || !finite(point?.y)) throw Error("Native straight wall coordinates unavailable");
      return [cos * point.x - sin * point.y + x, sin * point.x + cos * point.y + y, z];
    };
    const start = project(line?.start), end = project(line?.end);
    if (Math.max(Math.abs(start[0]), Math.abs(start[1])) >= 4096) throw Error("Acceptance house exceeds the unrecentered scene origin");
    result.set(id, [start, end]);
  }
  return result;
}

const matchesAxis = (preview: SegmentV1, axis: SegmentV1) => (
  (distance(preview[0], axis[0]) <= POINT_TOLERANCE && distance(preview[1], axis[1]) <= POINT_TOLERANCE) ||
  (distance(preview[0], axis[1]) <= POINT_TOLERANCE && distance(preview[1], axis[0]) <= POINT_TOLERANCE)
);

/** 👁️ Checks preview movement before publication and one reversible wall afterward. */
export async function checkWallPreviewV1(ports: PreviewPortsV1): Promise<void> {
  const before = await ports.count();
  if (!Number.isSafeInteger(before) || before < 0) throw Error("Wall count instrumentation unavailable");
  const priorWalls = await ports.walls?.();
  if (priorWalls && priorWalls.size !== before) throw Error("Wall inventory disagrees with the live summary");
  const baseline = new Set(wallSegmentsV1(await ports.read()));
  await ports.anchor();
  const changed = async (filter: (segments: SegmentV1[]) => SegmentV1[]) => {
    for (let attempt = 0; attempt < 50; attempt++) {
      const segments = wallSegmentsV1(await ports.read()).filter(segment => !baseline.has(segment)).map(segment => JSON.parse(segment) as SegmentV1);
      const matches = filter(segments);
      if (matches.length > 0) return matches;
      await ports.wait();
    }
    throw Error("Wall preview segment missing, unanchored or unchanged");
  };
  await ports.move();
  const initial = await changed(segments => segments);
  if (await ports.count() !== before) throw Error("Wall was committed before placement");
  await ports.move();
  const finalPreview = await changed(segments => segments.filter(segment => initial.some(prior => heldWallSegmentV1(prior, segment))));
  if (await ports.count() !== before) throw Error("Wall was committed before placement");
  await ports.commit();
  if (await ports.count() !== before + 1) throw Error("Wall placement did not create exactly one wall");
  try {
    if (priorWalls && ports.walls) {
      const committedWalls = await ports.walls();
      const added = [...committedWalls].filter(([id]) => !priorWalls.has(id));
      if (added.length !== 1 || [...priorWalls.keys()].some(id => !committedWalls.has(id))) throw Error("Wall placement did not preserve the existing wall inventory");
      const axis = added[0]?.[1];
      if (!axis || !finalPreview.some(preview => matchesAxis(preview, axis))) throw Error("Committed wall axis differs from the moving preview");
    }
  } finally {
    await ports.undo();
    if (await ports.count() !== before) throw Error("Wall placement did not undo in one step");
    if (priorWalls && ports.walls) {
      const restored = await ports.walls();
      if (restored.size !== priorWalls.size || [...priorWalls].some(([id, axis]) => {
        const restoredAxis = restored.get(id);
        return !restoredAxis || !matchesAxis(restoredAxis, axis);
      })) throw Error("Wall undo did not restore the wall inventory");
    }
  }
}
