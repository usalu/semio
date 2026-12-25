/** 📐️ Pure values derived from the editors' layouts and examples: where a slot is drawn, which pins cannot hold and how large a controlled run has to be. */

export type Box = Readonly<{ width: number; height: number }>;
export type Point = Readonly<{ x: number; y: number }>;
export type Vector = readonly [number, number, number];
export type Rect = Readonly<{ id: string; low: readonly number[]; size: readonly number[] }>;
export type Sample = Readonly<{ width: number; height: number; pixels: readonly number[]; patternSize: number; symmetry: number; periodic: boolean }>;
export type Forbidden = Readonly<{ first: number; second: number; dx: number; dy: number }>;

/** 🔭️ Surface offset of a canvas world point; the inverse of `Canvas2dHost`'s `screenToWorldLogical`. */
export const canvasScreen = (world: readonly [number, number], camera: Readonly<{ x: number; y: number; zoom: number }>, box: Box): Point => ({ x: (world[0] - camera.x) * camera.zoom + box.width / 2, y: (world[1] - camera.y) * camera.zoom + box.height / 2 });

/** 🔲️ Centre of cell `(column, row)` of a board framed on its middle. */
export const cellScreen = (cell: readonly [number, number], size: readonly [number, number], extent: readonly [number, number], zoom: number, box: Box): Point =>
  canvasScreen([(cell[0] + 0.5) * extent[0], (cell[1] + 0.5) * extent[1]], { x: (size[0] * extent[0]) / 2, y: (size[1] * extent[1]) / 2, zoom }, box);

export function parseRect(id: string, text: string): Rect | null {
  const found = /\(([^)]*)\)\s+([-\d.]+(?:\s*×\s*[-\d.]+)+)/u.exec(text);
  if (!found) return null;
  const [low, size] = [found[1]!.split(",").map(Number), found[2]!.split("×").map(Number)];
  return low.length === size.length && [...low, ...size].every(Number.isFinite) ? { id, low, size } : null;
}

const bounds = (rects: readonly Rect[]) => {
  const axes = rects[0]!.low.map((_, axis) => [Math.min(...rects.map(rect => rect.low[axis]!)), Math.max(...rects.map(rect => rect.low[axis]! + rect.size[axis]!))] as const);
  return { centre: axes.map(([low, high]) => (low + high) / 2), span: Math.max(...axes.map(([low, high]) => high - low)) };
};

/** 🖼️ Slot centres of the graph preview, which scales the document bounds onto a fixed box around the world origin. */
export function fittedPoints(rects: readonly Rect[], extent: number, zoom: number, box: Box): ReadonlyMap<string, Point> {
  const { centre, span } = bounds(rects);
  const scale = extent / span;
  return new Map(rects.map(rect => [rect.id, canvasScreen([(rect.low[0]! + rect.size[0]! / 2 - centre[0]!) * scale, (rect.low[1]! + rect.size[1]! / 2 - centre[1]!) * scale], { x: 0, y: 0, zoom }, box)]));
}

/** 🔲️ The two slots whose centres span a rectangle touching exactly `count` slots, and those slots; null where no two do. */
export function spanningDrag(rects: readonly Rect[], count: number): Readonly<{ from: string; to: string; ids: readonly string[] }> | null {
  const centre = (rect: Rect, axis: number) => rect.low[axis]! + rect.size[axis]! / 2;
  for (const from of rects) for (const to of rects) {
    const ids = rects.filter(rect => [0, 1].every(axis => rect.low[axis]! <= Math.max(centre(from, axis), centre(to, axis)) && rect.low[axis]! + rect.size[axis]! >= Math.min(centre(from, axis), centre(to, axis)))).map(rect => rect.id);
    if (from !== to && ids.length === count) return { from: from.id, to: to.id, ids };
  }
  return null;
}

const minus = (a: Vector, b: Vector): Vector => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: Vector, b: Vector) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Vector, b: Vector): Vector => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: Vector): Vector => { const length = Math.hypot(...a); return [a[0] / length, a[1] / length, a[2] / length]; };

/** 🎥️ Perspective projection with +z up and a vertical field of view; null behind the camera. */
export function project(point: Vector, position: Vector, target: Vector, fov: number, box: Box): Point | null {
  const forward = unit(minus(target, position));
  const right = unit(cross(forward, [0, 0, 1]));
  const offset = minus(point, position);
  const depth = dot(offset, forward);
  if (depth <= 0) return null;
  const half = Math.tan((fov * Math.PI) / 360) * depth;
  return { x: ((dot(offset, right) / (half * (box.width / box.height)) + 1) / 2) * box.width, y: ((1 - dot(offset, cross(right, forward)) / half) / 2) * box.height };
}

/** 🧱️ Opening pose of a volume grid: framed on its extent from the front right, above. */
export function gridCamera(extent: Vector, spans: number, minimum: number): { position: Vector; target: Vector } {
  const target: Vector = [extent[0] / 2, extent[1] / 2, extent[2] / 2];
  const distance = Math.max(Math.max(...extent, 1) * spans, minimum);
  return { position: [target[0] + distance, target[1] - distance, target[2] + distance * 0.75], target };
}

export function slotCamera(rects: readonly Rect[], factor: number, minimum: number, pose: Vector): { position: Vector; target: Vector } {
  const { centre, span } = bounds(rects);
  const distance = Math.max(Math.max(span, 1) * factor, minimum);
  const target = centre as unknown as Vector;
  return { position: [target[0] + distance * pose[0], target[1] + distance * pose[1], target[2] + distance * pose[2]], target };
}

/** 🧊️ Cell keys of the top layer with the surface offset of each cell's lid, which nothing above can occlude. */
export function lidPoints(sizes: readonly [readonly number[], readonly number[], readonly number[]], spans: number, minimum: number, fov: number, box: Box): { key: string; point: Point }[] {
  const starts = sizes.map(axis => axis.reduce<number[]>((sums, size) => [...sums, sums.at(-1)! + size], [0]));
  const camera = gridCamera([starts[0]!.at(-1)!, starts[1]!.at(-1)!, starts[2]!.at(-1)!], spans, minimum);
  const top = sizes[2].length - 1;
  return sizes[0].flatMap((width, x) => sizes[1].map((height, y) => ({ key: x + ":" + y + ":" + top, point: project([starts[0]![x]! + width / 2, starts[1]![y]! + height / 2, starts[2]!.at(-1)!], camera.position, camera.target, fov, box)! })));
}

export const listedNumbers = (dsl: string, key: string): number[] => new RegExp("(?:^|\\s)" + key + "=\\[([^\\]]*)\\]", "u").exec(dsl)?.[1]!.trim().split(/\s+/u).map(Number) ?? [];

export function bitmapSample(dsl: string): Sample {
  const value = (key: string) => new RegExp("(?:^|\\s)" + key + "=\"?([^\"\\s]+)", "u").exec(dsl)![1]!;
  return { width: Number(value("input-width")), height: Number(value("input-height")), pixels: [...Buffer.from(value("input-pixels"), "base64")], patternSize: Number(value("pattern-size")), symmetry: Number(value("symmetry")), periodic: value("periodic-input") === "true" };
}

/** 🧩️ The N×N windows of a sample under the first `symmetry` of e, m, r, rm, r², r²m, r³, r³m. */
export function patterns(sample: Sample): number[][] {
  const n = sample.patternSize;
  const limit = (size: number) => (sample.periodic ? size : size - n + 1);
  const mirror = (window: number[]) => window.map((_, index) => window[Math.floor(index / n) * n + (n - 1 - (index % n))]!);
  const turn = (window: number[]) => window.map((_, index) => window[(index % n) * n + (n - 1 - Math.floor(index / n))]!);
  return Array.from({ length: limit(sample.height) }, (_, y) => y).flatMap(y => Array.from({ length: limit(sample.width) }, (_, x) => x).flatMap(x => {
    let window = Array.from({ length: n * n }, (_, index) => sample.pixels[((y + Math.floor(index / n)) % sample.height) * sample.width + ((x + (index % n)) % sample.width)]!);
    const variants: number[][] = [];
    for (let quarter = 0; quarter < 4; quarter += 1, window = turn(window)) variants.push(window, mirror(window));
    return variants.slice(0, sample.symmetry);
  }));
}

/** 🚫️ Colour pairs no learned pattern holds at that offset, so pinning both cannot be satisfied; nearest first. */
export function forbiddenPairs(sample: Sample): Forbidden[] {
  const learned = patterns(sample);
  const n = sample.patternSize;
  const colours = [...new Set(sample.pixels)].sort((a, b) => a - b);
  const offsets = Array.from({ length: n * n - 1 }, (_, index) => ({ dx: (index + 1) % n, dy: Math.floor((index + 1) / n) })).sort((a, b) => a.dx + a.dy - b.dx - b.dy);
  return offsets.flatMap(({ dx, dy }) => colours.flatMap(first => colours.filter(second => !learned.some(window => window[0] === first && window[dy * n + dx] === second)).map(second => ({ first, second, dx, dy }))));
}

/** 📦️ The boxes of a volume grid's cells, keyed `x:y:z`. */
export function cellBoxes(sizes: readonly [readonly number[], readonly number[], readonly number[]]): Rect[] {
  const at = (axis: number, index: number) => sizes[axis]!.slice(0, index).reduce((sum, size) => sum + size, 0);
  return sizes[0].flatMap((width, x) => sizes[1].flatMap((height, y) => sizes[2].map((depth, z) => ({ id: x + ":" + y + ":" + z, low: [at(0, x), at(1, y), at(2, z)], size: [width, height, depth] }))));
}

export const boxCorners = (rect: Rect): Vector[] => Array.from({ length: 8 }, (_, corner) => rect.low.map((low, axis) => low + ((corner >> axis) & 1) * rect.size[axis]!) as unknown as Vector);

/** 🪢️ Convex outline of screen points, pushed `pad` pixels outwards, starting leftmost and first heading right so a lasso along it asks for full containment. */
export function lassoPath(points: readonly Point[], pad: number): Point[] {
  const spread = points.flatMap(point => [[-pad, -pad], [pad, -pad], [pad, pad], [-pad, pad]].map(([dx, dy]) => ({ x: point.x + dx!, y: point.y + dy! })));
  const sorted = [...spread].sort((a, b) => a.x - b.x || a.y - b.y);
  const turn = (o: Point, a: Point, b: Point) => (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
  const half = (list: readonly Point[]) => list.reduce<Point[]>((hull, point) => {
    while (hull.length > 1 && turn(hull.at(-2)!, hull.at(-1)!, point) <= 0) hull.pop();
    return [...hull, point];
  }, []).slice(0, -1);
  const hull = [...half(sorted), ...half([...sorted].reverse())];
  const start = hull.findIndex((point, index) => point.x === sorted[0]!.x && hull[(index + 1) % hull.length]!.x > point.x);
  return [...hull.slice(start), ...hull.slice(0, start), hull[start]!];
}

/** 🎯️ Even-odd containment of a screen point. */
export const insidePolygon = (point: Point, polygon: readonly Point[]): boolean => polygon.reduce((inside, a, index) => {
  const b = polygon[(index + polygon.length - 1) % polygon.length]!;
  return a.y > point.y !== b.y > point.y && point.x < ((b.x - a.x) * (point.y - a.y)) / (b.y - a.y) + a.x ? !inside : inside;
}, false);

/** 🎹️ Chord to command id as an editor's Rust source binds them: literal pairs and the step and number-key tables. */
export function bindings(source: string): ReadonlyMap<string, string> {
  const listed = (name: string) => [...(new RegExp("const " + name + "\\b[^=]*=\\s*\\[([^\\]]*)\\]", "u").exec(source)?.[1] ?? "").matchAll(/"([^"]+)"/gu)].map(found => found[1]!);
  const found = new Map<string, string>();
  const bind = (chords: string, command: string) => chords.split(",").forEach(chord => found.set(chord, command));
  for (const [, chords, command] of source.matchAll(/\.keybinding\("([^"]+)",\s*"([^"]+)"\)/gu)) bind(chords!, command!);
  if (/STEP_IDS\.iter\(\)\.zip\(STEP_KEYS\)/u.test(source)) listed("STEP_KEYS").forEach((chords, index) => bind(chords, listed("STEP_IDS")[index]!));
  if (/CANDIDATE_IDS\.iter\(\)\.zip\(1\.\.\)/u.test(source)) listed("CANDIDATE_IDS").forEach((command, index) => bind(String(index + 1), command));
  return found;
}

/** ⌨️ A source chord as Playwright spells it. */
export const playwrightChord = (chord: string, mod: string): string =>
  chord.split("+").map((part, index, parts) => part === "mod" ? mod : part.startsWith("arrow") ? "Arrow" + part[5]!.toUpperCase() + part.slice(6) : part.length > 1 ? part[0]!.toUpperCase() + part.slice(1) : parts.includes("shift") ? part.toUpperCase() : part).join("+");

/** 🏋️ Per-axis size holding the older scenario's floor and one step per example cell for every single step taken, doubled per retry. */
export function workloadSize(example: readonly number[], steps: number, attempt: number, floor: number): number[] {
  const cells = example.reduce((product, size) => product * size, 1);
  const factor = Math.pow(Math.max(floor, cells * steps) * 2 ** attempt / cells, 1 / example.length);
  return example.map(size => Math.ceil(size * factor - 1e-9));
}
