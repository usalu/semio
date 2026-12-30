/** 🌳️ Site coordinates in metres, with positive Y up and X,Z on the plan. */
import type { Asset, DrawingText, Material, ScaleVolume, Shape, Text, Vector2, Vector3, VolumeSolid } from "../../../../🧬️schema/🟦️.ts";
import { getHouseSite, housePlantSeasonAtDay, houseViewVector, type HousePhenologyClimate, type HousePlantRole, type HousePlantState, type HouseSite } from "../🌍️context/🟦️.ts";
import { climateOrdinal } from "../../../🌍️climate/📅️calendar/🟦️.ts";
import type { HouseWeather } from "../🌦️weather/🟦️.ts";
import { copyMesh } from "../../../🧊️volume/🥽️posed/🟦️.ts";
import type { Styling } from "../../../🔗️contracts/🟦️.ts";
import plantingZones from "./🌱️planting/🔣️.json";
import { groupedGround, openGround, type OpenGround } from "./🌨️snow/🟦️.ts";
import { treeForm } from "./🌳️tree/🟦️.ts";
import { floralDisplay } from "./🌸️bloom/🟦️.ts";

type ArrayField = readonly [x: number, z: number, height: number, columns: number, rows: number, yaw: number, columnPitch?: number, rowPitch?: number];
type Planting = {
  border: readonly [width: number, curve: number, edgeHeight: number, mulch: string, edging: string, edgeName: Text];
  keyX: number;
  activity: Vector2;
  court?: readonly [sport: "football" | "badminton" | "basketball", position: Vector3, heading: Vector2];
  grade?: (x: number, z: number) => number;
  roof?: readonly ArrayField[];
  rackHeights?: readonly (readonly [firstM: number, columnRiseM: number, rowRiseM: number])[];
  sculpture?: readonly [form: "fan" | "pergola" | "butterfly" | "sail" | "helix" | "wave" | "wing", x: number, z: number];
};

const layouts: Record<string, Planting> = {
  "corner-football-house": {
    border: [1.32, 0, 0.075, "#735746", "#a65842", { en: "Clay brick edging", de: "Klinkereinfassung" }],
    keyX: 45, activity: [10, 16],
    court: ["football", [8, 6.75, 0.6], [-1, 0]],
    sculpture: ["fan", 5.25, -8.8],
  },
  "courtyard-pool-house": {
    border: [1.82, 0.18, 0.14, "#c8b79c", "#e0d1b3", { en: "Limestone kerb", de: "Kalksteinkante" }],
    keyX: 34, activity: [22, -3],
    roof: [[8.25, -8.1, 4.15, 2, 8, 90, 1.72, 1.73], [5.25, 7.3, 4.15, 2, 6, 90, 1.72, 1.52], [4.75, 0, 4.15, 3, 6, 90, 1.72, 1.32]],
    sculpture: ["pergola", 21, -10],
  },
  "garden-veranda-house": {
    border: [1.74, 0.42, 0.055, "#886c53", "#a87f55", { en: "Oak edging", de: "Eichenkante" }],
    keyX: 23, activity: [7, 11.8],
    roof: [[-6.3, -3.05, 4.15, 6, 4, 90, 1.83], [-4.46, 5.65, 4.15, 5, 3, 0, 1.83, 1.37]],
    sculpture: ["butterfly", 13, 6],
  },
  "hillside-badminton-house": {
    border: [1.26, 0, 0.26, "#b3a68a", "#827f74", { en: "Dry stone course", de: "Trockensteinlage" }],
    keyX: 18, activity: [6.5, -12],
    court: ["badminton", [1.05, 12.25, 0.4], [0, -1]],
    grade: (_, z) => Math.max(0, 0.4 * (z + 8.5)),
    sculpture: ["sail", -7.7, -11.5],
  },
  "slope-cantilever-house": {
    border: [0.86, 0, 0.22, "#80746b", "#595863", { en: "Schist edging", de: "Schiefereinfassung" }],
    keyX: 21, activity: [4.6, 12.6],
    grade: x => 0.75 - 0.25 * x,
    roof: [[1, 0, 6.5, 8, 3, 0, 2.08], [-4, 9.05, 3.4, 3, 4, 0, 2.23, 1.13]],
  },
  "stacked-box-house": {
    border: [1.54, 0.12, 0.18, "#987f5b", "#888680", { en: "Gneiss edging", de: "Gneiseinfassung" }],
    keyX: 24, activity: [10, -10],
    grade: (_, z) => z > 6 ? 0.15 * z - 0.6 : Math.min(-3.05, 0.15 * z - 0.6),
    roof: [[-0.07, 1.48, 9.45, 8, 3, 30]],
    rackHeights: [[0.32, 0, 0.12]],
    sculpture: ["helix", 13, -2.8],
  },
  "street-court-house": {
    border: [1.04, 0, 0.07, "#766454", "#91614c", { en: "Weathering steel border", de: "Beetkante aus Wetterstahl" }],
    keyX: 25, activity: [-14, -4],
    court: ["basketball", [7.7, 9.5, 0.6], [1, 0]],
    sculpture: ["wave", -16.5, 0.69],
  },
  "twin-cantilever-house": {
    border: [1.44, 0.24, 0.23, "#756657", "#838887", { en: "Fieldstone edging", de: "Feldsteineinfassung" }],
    keyX: 29, activity: [16, 12],
    roof: [[10.12, -3.15, 9.1, 3, 1, 90], [8.98, -3.35, 9.1, 3, 1, 90], [7.05, -10.2, 6.55, 3, 3, 0], [5.15, -7.3, 6.55, 1, 1, 90]],
    rackHeights: [[0.58, -0.13, 0], [0.67, -0.13, 0], [1.16, -0.14, -0.096], [0.855, 0, 0]],
    sculpture: ["wing", 18, 8],
  }
};

type Zone = Readonly<{ id: string; name: Text }>;
type Border = Zone & {
  code: "A" | "B" | "C";
  labelAt: "start" | "end" | "left";
  start: Vector2;
  end: Vector2;
  runs: readonly (readonly [role: Exclude<HousePlantRole, "tree">, count: number, endPercent: number])[];
};
type GardenZones = { canopy: Zone & { trees: readonly Vector2[] }; borders: readonly Border[] };
const gardens = plantingZones as unknown as Readonly<Record<string, GardenZones>>;

export type HousePlantingPosition = Readonly<{
  role: HousePlantRole;
  zone: string;
  zoneName: Text;
  zoneCode?: Border["code"];
  x: number;
  z: number;
  index: number;
}>;

function borderFrame({ start: [ax, az], end: [bx, bz] }: Border, row: number, curve: number) {
  const length = Math.hypot(bx - ax, bz - az);
  const position = (t: number, offset: number): Vector2 => {
    const side = offset + curve * Math.sin(t * Math.PI * 2 + row);
    return [ax + (bx - ax) * t - side * (bz - az) / length, az + (bz - az) * t + side * (bx - ax) / length];
  };
  return { length, position };
}

/** 🌱️ Count planted positions even during seasonal dieback. The renderer applies terrain grade at each XZ point. */
export function housePlantingPlan(assetId: string): readonly HousePlantingPosition[] {
  const layout = layouts[assetId], garden = gardens[assetId];
  if (!layout || !garden || !Object.hasOwn(gardens, assetId)) return [];
  const [width, curve] = layout.border;
  const { canopy, borders } = garden;
  const plants: HousePlantingPosition[] = canopy.trees.map(([x, z], index) => ({
    role: "tree", zone: canopy.id, zoneName: canopy.name, x, z, index,
  }));
  for (const [row, bed] of borders.entries()) {
    const { position } = borderFrame(bed, row, curve);
    let from = 0, index = 100 * row;
    for (const [role, count, end] of bed.runs) {
      const sway = width * (role === "shrub" ? 0.08 : 0.22);
      for (let j = 0; j < count; j++) {
        const t = (from + (end - from) * (j + 0.5) / count) / 100;
        const [x, z] = position(t, sway * Math.sin(index * 2.35 + row));
        plants.push({ role, zone: bed.id, zoneName: bed.name, zoneCode: bed.code, x, z, index });
        index++;
      }
      from = end;
    }
  }
  return plants;
}

const rad = Math.PI / 180;
const around = <T>(n: number, make: (angle: number, i: number) => T): T[] => Array.from({ length: n }, (_, i) => make(i * 2 * Math.PI / n, i));
const frame = { en: "Solar support", de: "Solarträger" };
const panel = { en: "Photovoltaic module", de: "Photovoltaikmodul" };
const bark = { en: "Bark", de: "Rinde" };
type GardenModel = { solids: VolumeSolid[]; plan: Shape[]; materials: Material[] };
type GardenSeason = { readonly plants: ReadonlyMap<HousePlantRole, HousePlantState>; readonly key: string };

/** 🌿️ Resolve one garden's visual stages for the selected date and site climate. */
export function houseGardenSeason(site: HouseSite, day: number, climate?: HousePhenologyClimate): GardenSeason {
  const roles = Object.keys(site.garden.plants) as HousePlantRole[];
  const plants = new Map(roles.map((role) => [role, housePlantSeasonAtDay(site, site.garden.plants[role], day, climate)] as const));
  const key = [...plants.values()].map(({ color, foliage, flowerProgress }) => [color.slice(1), foliage, flowerProgress].join("_")).join("-");
  return { plants, key };
}
type Finish = "clear" | "damp" | "snow";
const contexts = new WeakMap<Asset, GardenModel & { finish: Finish; snowM: number; month: number; activity: OutdoorActivity; season: GardenSeason; landscape?: "landscape" | "outlook" }>();

/** 🏷️ Distinguish derived scenes in model and image caches. */
export function houseContextTag(asset: Asset): string {
  const context = contexts.get(asset);
  return context ? [context.month, context.activity, context.finish, ...(context.snowM ? [context.snowM] : []), context.season.key, context.landscape ?? "parcel"].join("-") : "";
}

/** 🗓️ Current appearance for the optional off-parcel layer. */
export const houseAppearance = (asset: Asset) => {
  const context = contexts.get(asset);
  return context && !context.landscape ? { plants: context.season.plants, finish: context.finish } : undefined;
};
const exposed = new Set(["lawn", "gravel", "asphalt", "paving", "roof-gravel", "roof-finish", "roof-turf", "roofing", "court-surface", "sports-floor", "epdm", "site-bed", "site-edging"]);

/** 🌨️ Resolve the material treatment once per weather band, before rebuilding a house. */
export function houseFinish(weather?: HouseWeather): Finish {
  if ((weather?.snowM ?? 0) > 0.02) return "snow";
  const damp = weather?.rainMm === undefined ? (weather?.rainShare ?? 1) > 1.2 : weather.rainMm >= 2.5;
  return damp ? "damp" : "clear";
}

function weathered(material: Material, finish: Finish): Material {
  if (finish === "clear" || !exposed.has(material.id) || !material.colour) return material;
  const tint = finish === "snow" ? [239, 246, 252] : [22, 44, 64];
  const mix = finish === "snow" ? 0.88 : 0.30;
  const colour = "#" + tint.map((target, i) => {
    const channel = parseInt(material.colour!.slice(1 + i * 2, 3 + i * 2), 16);
    return Math.round(channel + (target - channel) * mix).toString(16).padStart(2, "0");
  }).join("");
  return { ...material, colour };
}
const snowMaterial = (id: string) => "site-snow-" + id;

const contour = (points: readonly Vector2[]) => "M " + points.map(p => p.join(" ")).join(" L ") + " Z";

function snowPlan<T extends Shape | DrawingText>(shapes: readonly T[], finish: Finish, ground?: OpenGround): readonly T[] {
  if (finish !== "snow") return shapes;
  return shapes.flatMap<T>(s => {
    if (s.kind === "text" || !s.material || !exposed.has(s.material)) return [s];
    const material = snowMaterial(s.material);
    const patches = ground?.[s.id];
    if (!patches) return [{ ...s, material }];
    const group = s.kind === "path" ? groupedGround[s.id] : undefined;
    const remainder = group && s.kind === "path" ? [{ ...s, id: "snow-" + s.id + "-rest", material, d: s.d + " " + Object.values(group).map(face => contour(face.points)).join(" ") }] : [];
    const overlays = (group ? Object.keys(group) : [s.id]).flatMap(id => (ground?.[id] ?? []).map(({ points, hole }, i) => {
      const d = contour(points) + (hole ? " " + contour(hole) : "");
      return { ...s, id: "snow-" + id + "-open-" + i, material, kind: "path" as const, d };
    }));
    return [s, ...remainder, ...overlays];
  });
}

/** 🌨️ Clip before tessellation so each open patch forms a single connected shell, including voids and sloped approaches. */
function snowSurfaces(solid: VolumeSolid, ground?: OpenGround): VolumeSolid[] {
  const patches = ground?.[solid.id];
  if (!patches) return [solid];
  if (solid.kind !== "extrude" && solid.kind !== "box") return [];
  const zx = ([x, z]: Vector2): Vector2 => [z, x];
  return patches.map(({ points, hole }, i) => {
    const id = solid.id + "-open-" + i;
    const face = { id, plane: "zx" as const, profile: points.map(zx), holes: hole ? [hole.map(zx)] : [] };
    if (solid.kind === "box") {
      const top = (solid.transform?.translation?.[1] ?? 0) + solid.size[1] / 2;
      return { ...face, kind: "extrude", bone: solid.bone, material: solid.material, role: solid.role, tone: solid.tone, from: top - solid.size[1], to: top };
    }
    const plate: VolumeSolid = { ...solid, ...face };
    if (solid.plane === "zx") return plate;
    const { positions, indices } = copyMesh({ ...plate, from: -0.1, to: 0 }, { chordM: 0.01, minSegments: 8, maxSegments: 32 });
    const [x0, y0] = solid.profile[3]!, [x1, y1] = solid.profile[2]!;
    const vertices: Vector3[] = [], triangles: Vector3[] = [];
    for (let j = 0; j < positions.length; j += 3) {
      const x = positions[j]!;
      vertices.push([x, positions[j + 1]! + y0 + (x - x0) * (y1 - y0) / (x1 - x0), positions[j + 2]!]);
    }
    for (let j = 0; j < indices.length; j += 3) triangles.push([indices[j]!, indices[j + 1]!, indices[j + 2]!]);
    return { kind: "polyhedron", id, bone: solid.bone, material: solid.material, role: solid.role, tone: solid.tone, vertices, triangles };
  });
}

/** 🪜 Vertical profiles can leave separate treads after the risers are excluded. Emit one shell per connected component. */
function snowShells(vertices: Vector3[], triangles: Vector3[]) {
  const parent = vertices.map((_, i) => i);
  const root = (i: number) => {
    while (parent[i] !== i) i = parent[i]!;
    return i;
  };
  for (const [a, b, c] of triangles) {
    parent[root(b)] = root(a);
    parent[root(c)] = root(a);
  }
  const shells = new Map<number, { vertices: Vector3[]; triangles: Vector3[] }>();
  const indices = vertices.map((vertex, i) => {
    const key = root(i);
    if (!shells.has(key)) shells.set(key, { vertices: [], triangles: [] });
    const shell = shells.get(key)!;
    return shell.vertices.push(vertex) - 1;
  });
  for (const [a, b, c] of triangles) shells.get(root(a))!.triangles.push([indices[a]!, indices[b]!, indices[c]!]);
  return [...shells.values()];
}

/** ❄️ Nominal vertical snow depth on surfaces sloping up to 45 degrees. Only boundary edges need a skirt. */
function snowLayers(solids: readonly VolumeSolid[], snowM: number, ground?: OpenGround): VolumeSolid[] {
  const layers: VolumeSolid[] = [];
  const surfaces = solids.filter(s => exposed.has(s.material)).flatMap(s => snowSurfaces(s, ground));
  for (const solid of surfaces) {
    const { positions, indices } = copyMesh(solid, { chordM: 0.01, minSegments: 8, maxSegments: 32 });
    const vertices: Vector3[] = [], triangles: Vector3[] = [];
    const corners = new Map<number, number>(), boundary = new Map<string, Vector2>();
    const top = (i: number) => {
      const known = corners.get(i);
      if (known !== undefined) return known;
      const x = positions[i]!, y = positions[i + 1]!, z = positions[i + 2]!, index = vertices.length;
      vertices.push([x, y + snowM, z], [x, y, z]);
      corners.set(i, index);
      return index;
    };
    const edge = (a: number, b: number) => {
      if (!boundary.delete(b + ":" + a)) boundary.set(a + ":" + b, [a, b]);
    };
    for (let i = 0; i < indices.length; i += 3) {
      const a = indices[i]! * 3, b = indices[i + 1]! * 3, c = indices[i + 2]! * 3;
      const ux = positions[b]! - positions[a]!, uy = positions[b + 1]! - positions[a + 1]!, uz = positions[b + 2]! - positions[a + 2]!;
      const vx = positions[c]! - positions[a]!, vy = positions[c + 1]! - positions[a + 1]!, vz = positions[c + 2]! - positions[a + 2]!;
      const up = uz * vx - ux * vz;
      if (up <= 0 || up < Math.hypot(uy * vz - uz * vy, ux * vy - uy * vx)) continue;
      const p = top(a), q = top(b), r = top(c);
      triangles.push([p, q, r], [r + 1, q + 1, p + 1]);
      edge(p, q); edge(q, r); edge(r, p);
    }
    for (const [a, b] of boundary.values()) triangles.push([b, a, a + 1], [b, a + 1, b + 1]);
    if (!triangles.length) continue;
    const shells = solid.kind === "extrude" && solid.plane !== "zx" ? snowShells(vertices, triangles) : [{ vertices, triangles }];
    for (const [index, shell] of shells.entries()) layers.push({ id: "snow-" + solid.id + (index ? "-part-" + index : ""), bone: solid.bone, material: snowMaterial(solid.material), role: solid.role, tone: 0.94, kind: "polyhedron", ...shell, creaseDeg: 35, repeat: solid.repeat });
  }
  return layers;
}

/** 🥾 Illustrative limits for the ordinary walking pose, with a knee height of 0.47 m. */
const walkingSnowLimitM = 0.25;
const compressedSnowHeight = (depthM: number) => depthM - Math.min(0.03, depthM / 4);

export type OutdoorActivity = "sheltered" | "walk" | "garden" | "play" | "harvest" | "snow";

/** 🧺️ Outdoor use responds to daylight, weather and season. */
export function outdoorActivity(month: number, hour: number, weather?: HouseWeather, daylight = true): OutdoorActivity {
  const heavyRain = weather?.rainMm === undefined ? (weather?.rainShare ?? 1) > 1.4 : weather.rainMm >= 8;
  if ((weather?.snowM ?? 0) > walkingSnowLimitM || !daylight || hour < 7 || hour >= 21 || (weather?.windMS ?? 0) > 12 || heavyRain) return "sheltered";
  if ((weather?.snowM ?? 0) > 0.02) return "snow";
  if (hour < 10 || hour > 18 || month < 3 || month > 11) return "walk";
  return month < 6 ? "garden" : month < 9 ? "play" : "harvest";
}

/** 🌻️ A single planting and panel schedule generates both the site plan and the posed body. */
export function houseContext(asset: Pick<Asset, "id">, month: number, activity = outdoorActivity(month, 12), season?: GardenSeason, snowM = 0): GardenModel {
  const layout = layouts[asset.id];
  const site = getHouseSite(asset.id);
  const solids: VolumeSolid[] = [], plan: Shape[] = [], materials: Material[] = [];
  if (!layout || !site) return { solids, plan, materials };
  const garden = season ?? houseGardenSeason(site, climateOrdinal({ month, day: 15 }));
  const paint = (colour: string, title: Text) => {
    const id = "site-" + colour.slice(1).toLowerCase();
    if (!materials.some(m => m.id === id)) materials.push({ id, title, colour: colour.toLowerCase(), emissivity: 0.92, source: "illustrative" });
    return id;
  };
  const grade = layout.grade ?? (() => 0);
  const base = (id: string, material: string, tone: number) => ({ id, material, tone, bone: "site", role: "detail" as const });
  const outline = (id: string, material: string, tone: number, points: readonly Vector2[], z: number) => {
    plan.push({ ...base(id, material, tone), kind: "poly", points, closed: true, filled: true, z: 10000 + z, penMm: 0.15 });
  };
  const rod = (id: string, material: string, p0: Vector3, p1: Vector3, r0: number, r1 = r0) => {
    solids.push({ ...base(id, material, 0.36), kind: "capsule", p0, p1, r0, r1 });
  };
  const trunk = paint("#715440", bark);
  const plant = (slot: HousePlantRole, x: number, z: number, i: number) => {
    const species = site.garden.plants[slot];
    const { color, foliage, flowerProgress } = garden.plants.get(slot)!;
    const y = grade(x, z), tree = slot === "tree", grass = species.habit === "grass", flower = species.habit === "forb" && slot !== "groundcover";
    const scale = 0.76 + 0.19 * Math.sin(2.4 * i + 1);
    const h = Math.min(tree ? 7 : slot === "shrub" ? 2 : 1.4, species.matureHeight) * scale * (grass || flower ? foliage : 1);
    const r = Math.min(tree ? 2.45 : slot === "shrub" ? 1.25 : 0.55, species.matureSpread / 2) * scale;
    const id = "garden-" + slot + "-" + i;
    const bare = foliage === 0;
    if (bare && species.habit === "forb") return;
    const leaf = paint(color, species.name);
    const colour = flowerProgress ? paint(species.flowerColor, species.name) : leaf;
    if (tree) {
      const form = treeForm(species.scientificName, [x, y, z], i, h, r, foliage);
      const flowers = floralDisplay(form.crowns.length, true, i, flowerProgress, color, species.flowerColor);
      const wood = paint(form.bark, bark), t = form.girth;
      rod(id + "-trunk", wood, [x, y - 0.06, z], form.leader, t, t * 0.21);
      for (const [k, limb] of form.limbs.entries()) {
        const fork = id + "-fork-" + k;
        rod(fork, wood, limb.base, limb.elbow, t * 0.57, t * 0.31);
        rod(id + "-tip-" + k, wood, limb.elbow, limb.tip, t * 0.31, t * 0.09);
        rod(id + "-lateral-" + k, wood, limb.elbow, limb.lateral, t * 0.23, t * 0.07);
        if (bare) {
          for (const [part, path] of [[fork, [limb.base, limb.elbow, limb.tip]], [id + "-lateral-" + k, [limb.elbow, limb.lateral]]] as const) {
            plan.push({ ...base(part, trunk, 0.45), kind: "poly", points: path.map(([u, , v]): Vector2 => [u, v]), closed: false, filled: false, z: 10990, penMm: 0.18 });
          }
        }
      }
      if (!bare) outline(id, paint(flowers.plan, species.name), 0.54, form.outline, 990);
      plan.push({ ...base(id + "-trunk", trunk, 0.38), kind: "ellipse", cx: x, cy: z, rx: t, ry: t, z: 10991, filled: true, penMm: 0.15 });
      for (const [k, { at, radius, height }] of form.crowns.entries()) {
        solids.push({ ...base(id + "-crown-" + k, flowers.indices.includes(k) ? colour : leaf, 0.55), kind: "ellipsoid", radii: [radius, height, radius], transform: { translation: at } });
      }
      return;
    }
    const ring = around(16, (a, k): Vector2 => {
      const radius = r * (1 + 0.12 * Math.sin(5 * a + i) + 0.05 * (k % 2));
      return [x + radius * Math.cos(a), z + radius * Math.sin(a)];
    });
    const lobes = grass ? 7 : 3;
    const sheepBit = species.scientificName === "Jasione montana";
    const flowers = floralDisplay(lobes, !grass && !flower, i, flowerProgress, color, species.flowerColor);
    outline(id, bare ? trunk : paint(flowers.plan, species.name), bare ? 0.86 : 0.54, ring, 980);
    for (let k = 0; k < lobes; k++) {
      const a = 2.4 * i + k * 2 * Math.PI / lobes, dx = r * Math.cos(a), dz = r * Math.sin(a);
      const tip: Vector3 = [x + dx * 0.64, y + h * (0.78 + 0.15 * Math.sin(k * 4 + i)), z + dz * 0.64];
      if (bare) rod(id + "-fork-" + k, trunk, [x, y, z], tip, 0.023, 0.014);
      if (grass || flower) {
        rod(id + "-stem-" + k, leaf, [x, y - 0.025, z], tip, sheepBit ? 0.003 : grass ? 0.066 : 0.031, sheepBit ? 0.0015 : 0.012);
        if (sheepBit) solids.push({ ...base(id + "-rosette-" + k, leaf, 0.55), kind: "ellipsoid", radii: [r * 0.57, 0.022, r * 0.46], transform: { translation: [x + dx * 0.36, y + 0.032, z + dz * 0.36] } });
        if (flowers.indices.includes(k)) solids.push({ ...base(id + "-head-" + k, colour, 0.74), kind: "ellipsoid", radii: sheepBit ? [0.012, 0.012, 0.012] : [0.082, grass ? 0.11 : 0.065, 0.082], transform: { translation: tip } });
      } else if (!bare) {
        const center: Vector3 = [x + dx * 0.43, y + h * (0.4 + 0.09 * Math.sin(i + k)), z + dz * 0.43];
        solids.push({ ...base(id + "-crown-" + k, flowers.indices.includes(k) ? colour : leaf, 0.55), kind: "ellipsoid", radii: [r * 0.65, h * 0.48, r * 0.6], transform: { translation: center } });
      }
    }
  };
  for (const { role, x, z, index } of housePlantingPlan(asset.id)) plant(role, x, z, index);
  const [width, curve, edgeHeight, mulch, edging, edgeName] = layout.border;
  materials.push(
    { id: "site-bed", title: { en: "Planting bed", de: "Pflanzbeet" }, colour: mulch, emissivity: 0.92, source: "illustrative" },
    { id: "site-edging", title: edgeName, colour: edging, emissivity: 0.92, source: "illustrative" },
  );
  const band = (id: string, material: string, tone: number, rise: number, left: Vector2[], right: Vector2[]) => {
    const points = [...left, ...right.slice().reverse()];
    const n = points.length, vertices = [rise, -0.004].flatMap(h => points.map(([x, z]): Vector3 => [x, grade(x, z) + h, z]));
    const triangles: Vector3[] = [];
    for (let i = 0; i < left.length - 1; i++) {
      const j = n - 1 - i;
      triangles.push([i, j, j - 1], [i, j - 1, i + 1], [i + n, j + n - 1, j + n], [i + n, i + n + 1, j + n - 1]);
    }
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n;
      triangles.push([i, j, j + n], [i, j + n, i + n]);
    }
    outline(id, material, tone, points, 960);
    solids.push({ ...base(id, material, tone), kind: "polyhedron", vertices, triangles, creaseDeg: 35 });
  };
  gardens[asset.id]!.borders.forEach((bed, row) => {
    const { length, position } = borderFrame(bed, row, curve);
    const sections = curve === 0 ? 1 : Math.ceil(length / 1.4);
    const line = (offset: number) => Array.from({ length: sections + 1 }, (_, j) => position(j / sections, offset));
    const left = line(-width / 2), right = line(width / 2);
    const edge = Math.min(0.18, 0.04 + edgeHeight * 0.7);
    band("bed-" + row, "site-bed", 0.55, 0.018, left, right);
    if (grade(...left[0]!) < grade(...right[0]!)) band("edging-" + row, "site-edging", 0.44, edgeHeight, line(-width / 2 - edge), left);
    else band("edging-" + row, "site-edging", 0.44, edgeHeight, right, line(width / 2 + edge));
  });
  if (activity !== "sheltered") {
    const court = activity === "play" ? layout.court : undefined;
    const sport = court?.[0];
    const [gx, gz] = layout.activity;
    const [x, ground, z] = court?.[1] ?? [gx, asset.id === "slope-cantilever-house" ? 0 : grade(gx, gz), gz];
    const y = ground + compressedSnowHeight(snowM);
    const [fx, fz] = court?.[2] ?? houseViewVector(site);
    const at = (f: number, h: number, l: number): Vector3 => [x + fx * f - fz * l, y + h, z + fz * f + fx * l];
    const title = sport ? { en: "Rooftop sport", de: "Dachsport" } : { en: "Garden visitor", de: "Gartenbesuch" };
    const coat = paint(activity === "play" ? "#d5733c" : activity === "garden" ? "#527e68" : activity === "harvest" ? "#a94835" : "#c89b3a", title);
    const jeans = paint("#354353", title), skin = paint("#b77854", title);
    const oval = (part: string, material: string, center: Vector3, radii: Vector3) => {
      solids.push({ ...base("visitor-" + part, material, 0.42), kind: "ellipsoid", radii, transform: { translation: center } });
    };
    const walking = activity === "walk" || activity === "snow";
    rod("visitor-jacket", coat, at(0, 0.90, 0), at(0.03, 1.31, 0), 0.17, 0.19);
    oval("head", skin, at(0.05, 1.61, 0), [0.112, 0.143, 0.108]);
    oval("cap", walking ? coat : trunk, at(0.03, 1.69, 0), [0.121, 0.09, 0.116]);
    for (const side of [-1, 1]) {
      const limb = side < 0 ? "left" : "right";
      const step = (walking ? 0.21 : sport ? 0.17 : 0.065) * side;
      const knee = at(step / 2 + 0.07, 0.47, side * 0.095), ankle = at(step, 0.09, side * 0.105);
      rod("visitor-thigh-" + limb, jeans, at(0, 0.89, side * 0.09), knee, 0.096, 0.071);
      rod("visitor-calf-" + limb, jeans, knee, ankle, 0.077, 0.049);
      rod("visitor-shoe-" + limb, trunk, ankle, at(step + 0.14, 0.06, side * 0.105), 0.077, 0.061);
      const swing = sport === "badminton" && side > 0;
      const elbow = swing ? at(0.13, 1.41, 0.41) : sport === "basketball" ? at(0.19, 1.12, side * 0.24) : at(-step * 0.8, 1.11, side * 0.25);
      const hand = swing ? at(0.34, 1.59, 0.39) : sport === "basketball" ? at(0.39, 1.32, side * 0.135) : at(0.15 - step, 0.92, side * 0.26);
      rod("visitor-sleeve-" + limb, coat, at(0, 1.34, side * 0.16), elbow, 0.078, 0.063);
      rod("visitor-forearm-" + limb, coat, elbow, hand, 0.064, 0.046);
      oval("hand-" + limb, skin, hand, [0.052, 0.072, 0.052]);
    }
    if (activity === "garden" || activity === "harvest") {
      const basket = activity === "garden" ? jeans : trunk;
      oval(activity, basket, at(0.085, 0.65, 0.28), [0.16, 0.125, 0.16]);
      for (const side of [-1, 1]) rod(side < 0 ? "visitor-handle-back" : "visitor-handle-front", basket, at(0.085, 0.92, 0.28), at(0.085 + side * 0.14, 0.68, 0.28), 0.016);
      if (activity === "garden") rod("visitor-spout", basket, at(0.18, 0.62, 0.28), at(0.45, 0.78, 0.28), 0.032);
    }
    if (sport === "badminton") {
      const rim = (i: number) => at(0.52, 2.08 + 0.13 * Math.cos(i * Math.PI / 6), 0.39 + 0.10 * Math.sin(i * Math.PI / 6));
      rod("visitor-racket", jeans, at(0.31, 1.53, 0.39), rim(6), 0.014, 0.006);
      for (let i = 0; i < 12; i++) rod("visitor-rim-" + i, jeans, rim(i), rim(i + 1), 0.007);
      for (let i = 1; i < 6; i++) {
        rod("visitor-weft-" + i, trunk, rim(i), rim(12 - i), 0.002);
        rod("visitor-warp-" + i, trunk, rim(3 + i), rim(3 - i), 0.002);
      }
      const cork = at(0.60, 2.09, 0.38);
      oval("cork", trunk, cork, [0.013, 0.013, 0.013]);
      rod("visitor-shuttle", paint("#faf4dc", title), cork, at(0.66, 2.12, 0.38), 0.012, 0.033);
    } else if (sport === "basketball") {
      oval("basketball", paint("#bd5424", title), at(0.425, 1.34, 0), [0.12, 0.12, 0.12]);
    } else if (activity === "play") oval(sport ?? "ball", paint("#ebe5d6", title), at(0.48, 0.11, 0), [0.11, 0.11, 0.11]);
    if (activity === "snow") oval("pompom", coat, at(0.03, 1.8, 0), [0.05, 0.05, 0.05]);
    outline("visitor-" + activity, coat, 0.35, around(12, a => [x + 0.25 * Math.cos(a), z + 0.25 * Math.sin(a)]), 998);
  }
  const post = paint("#687781", frame);
  const corners: Vector2[] = [[-1, -1], [-1, 1], [1, 1], [1, -1]];
  const panelAt = (id: string, x: number, y: number, z: number, yaw: number, tilt: number, foot: Vector3, w = 1.62, d = 1) => {
    const u = Math.cos(yaw * rad), v = Math.sin(yaw * rad), c = Math.cos(tilt * rad), s = Math.sin(tilt * rad);
    const south = site.northAzimuth * rad;
    const vertex = (a: number, b: number, t: number): Vector3 => {
      if (!id.startsWith("pv-roof-")) return [x + a * u - (b * c + t * s) * v, y - b * s + t * c, z + a * v + (b * c + t * s) * u];
      const dx = a * u - b * v, dz = a * v + b * u;
      const run = dx * Math.sin(south) + dz * Math.cos(south), offset = run * (c - 1) + t * s;
      return [x + dx + offset * Math.sin(south), y - run * s + t * c, z + dz + offset * Math.cos(south)];
    };
    const vertices = [0, -0.05].flatMap(t => corners.map(([a, b]) => vertex(a * w / 2, b * d / 2, t)));
    const material = paint("#254562", panel);
    const triangles: Vector3[] = [[0, 1, 2], [0, 2, 3], [4, 6, 5], [4, 7, 6]];
    for (let i = 0; i < 4; i++) {
      const j = (i + 1) % 4;
      triangles.push([i, i + 4, j], [j, i + 4, j + 4]);
    }
    solids.push({ ...base(id, material, 0.22), kind: "polyhedron", vertices, triangles, creaseDeg: 20 });
    outline(id, material, 0.22, vertices.slice(0, 4).map(([a, , b]) => [a, b]), 995);
    rod("mount-" + id, post, foot, vertex(0, 0, -0.065), 0.055);
    solids.push({ ...base("bus-" + id, paint("#adc2cd", frame), 0.72), kind: "capsule", p0: vertex(0, -d / 2, 0), p1: vertex(0, d / 2, 0), r0: 0.012, r1: 0.012 });
  };
  layout.roof?.forEach(([cx, cz, level, cols, rows, yaw, columnPitch = 1.72, rowPitch = 1.27], index) => {
    const c = Math.cos(yaw * rad), s = Math.sin(yaw * rad);
    const [first, columnRise, rowRise] = layout.rackHeights?.[index] ?? [0.32, 0, 0];
    for (let i = 0; i < cols * rows; i++) {
      const column = i % cols, row = Math.floor(i / cols);
      const a = (column - (cols - 1) / 2) * columnPitch, b = (row - (rows - 1) / 2) * rowPitch;
      const x = cx + a * c - b * s, z = cz + a * s + b * c;
      panelAt("pv-roof-" + index + "-" + i, x, level + first + column * columnRise + row * rowRise, z, yaw, 12, [x, level, z]);
    }
  });
  if (layout.sculpture) {
    const [form, cx, cz] = layout.sculpture;
    const floor = grade(cx, cz);
    const mast: Vector3 = [cx, floor + 2.25, cz];
    const petal = (i: number, x: number, h: number, z: number, angle: number, tilt: number, independent = false, w = 1.62, d = 1) => {
      const foot: Vector3 = independent ? [cx + x, grade(cx + x, cz + z), cz + z] : mast;
      panelAt("pv-" + form + "-" + i, cx + x, floor + h, cz + z, angle, tilt, foot, w, d);
    };
    if (form !== "wave" && form !== "pergola") rod("solar-mast", post, [cx, floor, cz], mast, 0.14, 0.09);
    switch (form) {
      case "fan":
        for (let i = 0; i < 5; i++) {
          const sweep = (i - 2) * 35, a = site.northAzimuth + sweep;
          const radius = 2.18;
          petal(i, radius * Math.sin(a * rad), 3.12 + 0.2 * Math.cos(sweep * rad), radius * Math.cos(a * rad), -a, 28, false, 0.76, 1.65);
        }
        break;
      case "pergola":
        for (let i = 0; i < 6; i++) petal(i, (i % 2 - 0.5) * 1.8, 2.9 + 0.23 * Math.floor(i / 2), (Math.floor(i / 2) - 1) * 1.35, 0, 15, true);
        break;
      case "butterfly":
        for (let i = 0; i < 4; i++) {
          const yaw = 82 - site.northAzimuth, axis = yaw * rad;
          const along = (i % 2 - 0.5) * 1.90, across = i < 2 ? -0.58 : 0.58;
          petal(i, along * Math.cos(axis) - across * Math.sin(axis), 3.2, along * Math.sin(axis) + across * Math.cos(axis), yaw, i < 2 ? 19 : -19);
        }
        break;
      case "sail":
        for (let i = 0; i < 3; i++) petal(i, (i - 1) * 1.52, 4.04 - i * 0.52, 0, -site.northAzimuth + (i - 1) * 12, 56, false, 1.03, 1.65);
        break;
      case "helix":
        for (let i = 0; i < 6; i++) {
          const azimuth = (-27 - i * 60) * rad;
          petal(i, 2.1 * Math.cos(azimuth), 2.72 + i * 0.28, 2.1 * Math.sin(azimuth), -site.northAzimuth, 22, false, 1.52, 0.68);
        }
        break;
      case "wave":
        for (let i = 0; i < 5; i++) {
          const crest = Math.sin(i * 1.3), run = (i - 2) * 1.94;
          const yaw = -site.northAzimuth + 2;
          petal(i, run * Math.cos(yaw * rad), 3.2 + 0.34 * crest, run * Math.sin(yaw * rad), yaw, 25 + 6 * crest, true);
        }
        break;
      case "wing":
        for (let i = 0; i < 4; i++) petal(i, (i % 2 - 0.5) * 2.06, i < 2 ? 3.5 : 2.94, (i < 2 ? -1 : 1) * 0.9, i % 2 ? 25 : -25, 18);
        break;
    }
  }
  return { solids, plan, materials };
}

/** 🖋️ Keep individual forms when a 24 mm grass tip fits two 0.13 mm outlines plus a 0.15 mm ink gap. Otherwise the planting plan carries the low borders and elevations use centre lines for supports. */
function elevationDetail(shapes: readonly Shape[], denominator: number): readonly Shape[] {
  const detailed = 24 / denominator >= 2 * 0.13 + 0.15;
  return shapes.flatMap((s): Shape[] => {
    if (detailed && (s.kind !== "capsule" || 2000 * Math.min(s.r0, s.r1) / denominator >= 2 * 0.13 + 0.15)) return [s];
    if (s.id.startsWith("pv-")) return [s];
    const tree = s.id.startsWith("garden-tree-");
    if (tree && s.kind === "ellipse") return [{ ...s, z: s.z - 30000 }];
    if (s.kind !== "capsule" || !(detailed || tree || s.id.startsWith("mount-") || s.id === "solar-mast")) return [];
    const { id, bone, material, role, tone, z } = s;
    return [{ id, bone, material, role, tone, z: tree && !detailed ? z - 30000 : z, kind: "poly", points: [[s.x0, s.y0], [s.x1, s.y1]], closed: false, filled: false, penMm: 0.18 }];
  });
}

function elevationOf(solids: readonly VolumeSolid[], axis: 0 | 2): Shape[] {
  const result: Shape[] = [];
  for (const s of solids) {
    const { id, bone, material, role, tone } = s;
    const common = (at: Vector3) => {
      const depth = axis === 0 ? -at[2] : at[0];
      return { id, bone, material, role, tone, z: depth + (depth > 0 ? 11000 : -11000), filled: true, penMm: 0.13 };
    };
    if (s.kind === "ellipsoid" && s.transform?.translation) {
      const at = s.transform.translation;
      result.push({ ...common(at), kind: "ellipse", cx: at[axis], cy: at[1], rx: s.radii[axis], ry: s.radii[1] });
    } else if (s.kind === "capsule" && !id.startsWith("bus-")) {
      const { p0, p1, r0, r1 } = s;
      if (Math.hypot(p0[axis] - p1[axis], p0[1] - p1[1]) > Math.abs(r0 - r1)) result.push({ ...common(p0), kind: "capsule", x0: p0[axis], y0: p0[1], x1: p1[axis], y1: p1[1], r0, r1 });
    } else if (s.kind === "polyhedron" && (material === "site-bed" || material === "site-edging")) {
      const n = s.vertices.length / 2;
      for (let i = 0; i < n; i++) {
        const j = (i + 1) % n, a = s.vertices[i]!, b = s.vertices[j]!;
        if (b[axis] <= a[axis] + 0.001) continue;
        const points = [i, j, j + n, i + n].map((k): Vector2 => [s.vertices[k]![axis], s.vertices[k]![1]]);
        result.push({ ...common(a), id: id + "-side-" + i, kind: "poly", points, closed: true });
      }
    } else if (s.kind === "polyhedron") {
      const points = s.vertices.slice(0, 4).map((p): Vector2 => [p[axis], p[1]]);
      const area = points.reduce((sum, [x, y], i) => sum + x * points[(i + 1) % 4]![1] - y * points[(i + 1) % 4]![0], 0);
      if (Math.abs(area) > 1e-5) result.push({ ...common(s.vertices[0]!), kind: "poly", points, closed: true });
      else result.push({ ...common(s.vertices[0]!), kind: "poly", points: [points[0]!, points[2]!], closed: false, filled: false });
    }
  }
  return result;
}

/** 🧾️ Clear space for the existing bilingual annotations around the planted plot and the PV modules. */
function siteAnnotations(id: string, geometry: readonly (Shape | DrawingText)[]): (Shape | DrawingText)[] {
  const shifts: Record<string, Record<string, Vector2>> = {
    "corner-football-house": { "site-name": [0, 4] },
    "courtyard-pool-house": { "house-name": [0, -5], "level-roof": [0, 1.4] },
    "garden-veranda-house": { "house-name": [-9.2, -13.1], "spot-level-1": [0, 0.88], "spot-level-2": [-2, 0] },
    "hillside-badminton-house": { "text-garden": [1.32, 0], "text-level-garden": [-0.85, 0] },
    "slope-cantilever-house": { "house-name-12": [-2.5, 18.4] },
    "stacked-box-house": { "label-house-name-0": [0, 3.75] },
    "street-court-house": { "site-garden": [4.5, 0] },
    "twin-cantilever-house": { "text-house-name": [0, 3.9], "dimension-3": [-6, 0], "dimension-4": [-6, 0], "level-lawn": [0, -2.05], "level-upper-roof": [3.5, 0.6] },
  };
  const output: (Shape | DrawingText)[] = [];
  for (const shape of geometry) {
    if (/^north-(arrow|circle|needle|mask|ring|half|letter|13)|^text-north$/.test(shape.id)) continue;
    const [dx, dy] = Object.entries(shifts[id] ?? {}).find(([key]) => shape.id === key || shape.id.startsWith(key + "-") || shape.id.startsWith("text-" + key + "-") || shape.id === "text-" + key)?.[1] ?? [0, 0];
    if (shape.kind === "text") {
      const x = shape.x + dx, y = shape.y + dy;
      if (/^(level-9|level-10|label-roof-0|text-street-name|text-street|text-level-street|text-level-upper-roof)$/.test(shape.id)) {
        const street = shape.id.includes("street") && !shape.id.includes("level");
        const width = street ? 4.8 : 3.25;
        const left = x - (shape.anchor === "middle" ? width / 2 : 0.24);
        const bottom = y - 0.22, top = y + (street ? 1.1 : 0.94);
        output.push({ id: shape.id + "-paper", kind: "poly", bone: "site", role: "detail", mask: true, filled: true, tone: 1, z: 12001, closed: true, points: [[left, bottom], [left + width, bottom], [left + width, top], [left, top]] });
      }
      output.push({ ...shape, x, y });
    } else if (shape.kind === "poly" && (dx || dy)) output.push({ ...shape, points: shape.points.map(([x, y]) => [x + dx, y + dy]) });
    else output.push(shape);
  }
  return output;
}

function plantingLabels(id: string): (Shape | DrawingText)[] {
  const [width, curve] = layouts[id]!.border;
  const labels: (Shape | DrawingText)[] = [];
  for (const [row, bed] of gardens[id]!.borders.entries()) {
    const { length, position } = borderFrame(bed, row, curve);
    const end = bed.labelAt === "end";
    const [u, v] = position(end ? 1 : 0, 0);
    const step = (end ? 1.22 : -1.22) / length;
    const [x, y]: Vector2 = bed.labelAt === "left" ? position(0.5, width / 2 + 1.22) : [u + step * (bed.end[0] - bed.start[0]), v + step * (bed.end[1] - bed.start[1])];
    const key = "planting-zone-" + bed.code.toLowerCase();
    const circle = { kind: "ellipse" as const, bone: "site", role: "detail" as const, cx: x, cy: y, rx: 0.9, ry: 0.9 };
    labels.push(
      { ...circle, id: key + "-paper", mask: true, filled: true, tone: 1, z: 12002 },
      { ...circle, id: key + "-ring", filled: false, tone: 0.1, z: 12003, penMm: 0.18 },
      { id: key, kind: "text", x, y: y - 0.44, sizeMm: 2.5, text: { en: bed.code, de: bed.code }, anchor: "middle", weight: "bold" },
    );
  }
  return labels;
}

function directions(asset: Asset): (Shape | DrawingText)[] {
  const site = getHouseSite(asset.id)!;
  const x = layouts[asset.id]!.keyX;
  const az = site.northAzimuth * rad;
  const arrow = (id: string, [dx, dz]: Vector2, z: number, text: Text): (Shape | DrawingText)[] => {
    const point = (along: number, across: number): Vector2 => [x + along * dx - across * dz, z + along * dz + across * dx];
    const base = { bone: "site", role: "detail" as const, z: 12000, tone: 0.1, penMm: 0.2 };
    return [
      { ...base, id: id + "-ring", kind: "ellipse", cx: x, cy: z, rx: 2, ry: 2, filled: false },
      { ...base, id: id + "-arrow", kind: "poly", points: [point(1.95, 0), point(-1.6, -0.65), point(-0.88, 0), point(-1.6, 0.65)], closed: true, filled: true },
      { id: id + "-letter", kind: "text", x, y: z - 3.6, sizeMm: 2.5, text, anchor: "middle", weight: "bold" }
    ];
  };
  return [...arrow("north", [-Math.sin(az), -Math.cos(az)], 5, { en: "N", de: "N" }), ...arrow("view", houseViewVector(site), -3, { en: "View", de: "Blick" })];
}

function extendVolumes(asset: Asset, solids: readonly VolumeSolid[], snowM = 0): Asset["volumes"] {
  const volumes = { ...asset.volumes };
  for (const key of Object.keys(volumes) as (keyof Asset["volumes"])[]) {
    let memo: ScaleVolume | undefined;
    Object.defineProperty(volumes, key, {
      enumerable: true, get() {
        const source = asset.volumes[key];
        if (source.status !== "authored" || !Object.prototype.propertyIsEnumerable.call(source, "body")) return source;
        if (memo) return memo;
        const body = [...source.body, ...solids];
        if (snowM > 0) body.push(...snowLayers(body, snowM, openGround[asset.id]));
        return memo = { ...source, body };
      }
    });
  }
  return volumes;
}

/** 🏡️ Draw the local season over the original house, keeping unloaded volume bodies lazy. */
export function withHouseContext(asset: Asset, month: number, requestedActivity = outdoorActivity(month, 12), treatment: Finish = "clear", garden?: GardenSeason, depthM = 0.02): Asset {
  const site = getHouseSite(asset.id);
  if (asset.category !== "houses" || !site || !layouts[asset.id]) return asset;
  const season = garden ?? houseGardenSeason(site, climateOrdinal({ month, day: 15 }));
  const snowM = treatment === "snow" && depthM > 0 ? depthM : 0;
  const activity = snowM > walkingSnowLimitM ? "sheltered" : requestedActivity;
  const context = houseContext(asset, month, activity, season, snowM);
  const { solids } = context;
  const finish = treatment === "snow" && !snowM ? "clear" : treatment;
  const plan = snowPlan(context.plan, finish);
  const volumes = extendVolumes(asset, solids, snowM);
  const representations = { ...asset.representations };
  const elevation = elevationOf(solids, 0), front = elevationOf(solids, 2);
  for (const key of Object.keys(representations) as (keyof Asset["representations"])[]) {
    const rep = asset.representations[key];
    if (rep.status !== "authored") continue;
    const drawings = rep.drawings?.map(d => {
      if (d.kind !== "site-plan" && d.kind !== "roof-plan") return d;
      if (d.kind === "roof-plan") return { ...d, geometry: [...snowPlan(d.geometry, finish, openGround[asset.id]), ...plan.filter(s => s.id.startsWith("pv-roof-") || s.id === "visitor-play" && layouts[asset.id]?.court)] };
      const retained = siteAnnotations(asset.id, d.geometry);
      return { ...d, geometry: [...snowPlan(retained, finish, openGround[asset.id]), ...plan, ...directions(asset), ...plantingLabels(asset.id)] };
    });
    let geometry: typeof rep.geometry | undefined;
    const view = Object.create(Object.getPrototypeOf(rep), Object.getOwnPropertyDescriptors(rep));
    Object.defineProperties(view, {
      geometry: { enumerable: true, get: () => geometry ??= { plan: [...snowPlan(rep.geometry.plan, finish, openGround[asset.id]), ...plan], elevation: [...rep.geometry.elevation, ...elevationDetail(elevation, rep.denominator)], front: [...rep.geometry.front, ...elevationDetail(front, rep.denominator)] } },
      drawings: { enumerable: true, value: drawings }
    });
    representations[key] = view;
  }
  const materials = [...asset.materials, ...context.materials].flatMap(m => {
    const painted = weathered(m, finish);
    return finish === "snow" && painted !== m ? [m, { ...painted, id: snowMaterial(m.id) }] : [painted];
  });
  const result = { ...asset, volumes, representations, materials };
  contexts.set(result, { ...context, finish, snowM, month, activity, season });
  return result;
}

function nearestSwatches(materials: readonly Material[], style: Styling["style"]) {
  const palette = Object.entries(style.swatches);
  const swatches = new Map<string, string>();
  const channel = (hex: string, i: number) => parseInt(hex.slice(i, i + 2), 16);
  for (const { id, colour } of materials) {
    if (!colour) continue;
    let best = Infinity;
    for (const [name, { light }] of palette) {
      const distance = [1, 3, 5].reduce((sum, i) => sum + (channel(light, i) - channel(colour, i)) ** 2, 0);
      if (distance < best) { best = distance; swatches.set(id, name); }
    }
  }
  return swatches;
}

/** 🏞️ Add the optional landscape only to body volumes, leaving every drawing and analysis unchanged. */
export function extendHouseScene(source: Asset, styling: Styling | undefined, materials: Material[], solids: VolumeSolid[], landscape: "landscape" | "outlook") {
  const context = contexts.get(source);
  if (!context || context.landscape) return { asset: source, styling };
  const asset = { ...source, volumes: extendVolumes(source, solids), materials: [...source.materials, ...materials] };
  contexts.set(asset, { ...context, landscape });
  if (!styling) return { asset, styling };
  const swatches = nearestSwatches(materials, styling.style);
  const body = solids.map(s => ({ ...s, swatch: swatches.get(s.material)! }));
  const volumes = { ...styling.rendition.volumes };
  for (const key of Object.keys(volumes) as (keyof Asset["volumes"])[]) {
    const volume = volumes[key];
    if (volume) volumes[key] = { ...volume, body: [...volume.body, ...body] };
  }
  return { asset, styling: { ...styling, rendition: { ...styling.rendition, volumes } } };
}

/** 🎨️ Map the seasonal materials to each rendition's own closed colour palette. */
export function withHouseStyle(asset: Asset, styling: Styling): Styling {
  const context = contexts.get(asset);
  if (!context) return styling;
  const { style, rendition } = styling;
  const swatches = nearestSwatches(asset.materials.filter(({ id }) => id.startsWith("site-") || context.finish === "damp" && exposed.has(id)), style);
  const styled = <T extends { readonly material?: string }>(source: readonly T[]) => source.flatMap(s => {
    const swatch = swatches.get(s.material ?? "");
    return swatch ? [{ ...s, swatch }] : [];
  });
  const representations = { ...rendition.representations }, volumes = { ...rendition.volumes };
  const surface = <T extends { readonly material?: string; readonly swatch: string }>(source: readonly T[]) => context.finish === "clear" ? source : source.map(s => {
    const swatch = swatches.get(s.material ?? "");
    return swatch ? { ...s, swatch } : s;
  });
  const plan = styled(snowPlan(context.plan, context.finish)), front = elevationOf(context.solids, 2), elevation = elevationOf(context.solids, 0), body = styled(context.solids);
  for (const key of Object.keys(representations) as (keyof Asset["representations"])[]) {
    const ref = asset.representations[key], rep = representations[key];
    if (rep && ref.status === "authored") representations[key] = {
      ...rep, geometry: {
        plan: [...surface(snowPlan(rep.geometry.plan, context.finish, openGround[asset.id])), ...plan],
        elevation: [...surface(rep.geometry.elevation), ...styled(elevationDetail(elevation, rep.denominator))],
        front: [...surface(rep.geometry.front), ...styled(elevationDetail(front, rep.denominator))],
      }
    };
  }
  for (const key of Object.keys(volumes) as (keyof Asset["volumes"])[]) {
    const vol = volumes[key];
    if (!vol) continue;
    const posed = [...surface(vol.body), ...body];
    if (context.finish === "snow") posed.push(...styled(snowLayers(posed, context.snowM, openGround[asset.id])));
    volumes[key] = { ...vol, body: posed };
  }
  return { style, rendition: { ...rendition, representations, volumes } };
}
