/** 🏞️ Optional foreground studies and a compact distant elevation profile, restricted to the display model.
 *
 * @see ./🔣️relief.json — EU-DEM v1.1, produced with EU funding, via Open Topo Data
 */
import type { Asset, Material, Vector3, VolumeSolid } from "../../../../🧬️schema/🟦️.ts";
import type { Styling } from "../../../🔗️contracts/🟦️.ts";
import { getHouseSite, houseViewVector } from "../🌍️context/🟦️.ts";
import { extendHouseScene, houseAppearance } from "../🌳️context/🟦️.ts";
import relief from "./🔣️relief.json";

type Samples = { originM: number; bearings: number[]; distancesM: number[]; elevationM: (number | null)[][] };
type Study = "meadow" | "limestone" | "heath" | "lake" | "schist" | "orchard" | "allotment" | "bay";
const edges: Record<string, readonly [study: Study, x: number, z: number, grade: number, halfWidth: number]> = {
  "corner-football-house": ["meadow", -6, 1.5, 0, 17.1],
  "courtyard-pool-house": ["limestone", 26, 0, 0, 16.75],
  "garden-veranda-house": ["heath", 17, 0, 0, 16],
  "hillside-badminton-house": ["lake", 0, -18.5, 0, 11],
  "slope-cantilever-house": ["schist", 14, 4.3, -2.75, 11.3],
  "stacked-box-house": ["orchard", 1, -21, -3.75, 16],
  "street-court-house": ["allotment", -22, 0, 0, 8.5],
  "twin-cantilever-house": ["bay", 8, 17.5, 0, 14],
};

/** 🧭️ Highest sampled rise/run along each bearing in the forward 90° sector. Empty bearings remain empty. */
export function skylineOf(samples: Samples, azimuth: number) {
  return samples.bearings.flatMap((bearing, index) => {
    const angle = (bearing - azimuth + 540) % 360 - 180;
    if (Math.abs(angle) > 45.00001) return [];
    const slopes = samples.elevationM[index]!.flatMap((height, ring) => height === null ? [] : [(height - samples.originM) / samples.distancesM[ring]!]);
    return [{ angle, slope: slopes.length ? Math.max(...slopes) : null }];
  }).sort((a, b) => a.angle - b.angle);
}

/** 🏞️ Build the landscape outward from the parcel edge. The final ridge is a compressed view diagram, not a local survey. */
export function withHouseLandscape(asset: Asset, styling?: Styling, outlook = false) {
  const edge = edges[asset.id], site = getHouseSite(asset.id), appearance = houseAppearance(asset);
  if (!edge || !site || !appearance) return { asset, styling };
  const [study, x, z, grade, half] = edge;
  const [fx, fz] = houseViewVector(site);
  const local = (right: number, depth: number, height: number): Vector3 => [x - fz * right + fx * depth, grade + height, z + fx * right + fz * depth];
  const materials: Material[] = [], solids: VolumeSolid[] = [];
  const paint = (key: string, en: string, de: string, colour: string) => {
    const id = "landscape-" + key;
    materials.push({ id, title: { en, de }, colour, emissivity: 0.92, source: "illustrative" });
    return id;
  };
  const { plants, finish } = appearance;
  const winter = finish === "snow";
  const tree = plants.get("tree")!;
  const grass = plants.get("grass")!;
  const shrub = plants.get("shrub")!;
  const turf = paint("turf", "Ground vegetation", "Bodenvegetation", winter ? "#e3ebec" : finish === "damp" ? "#576c50" : grass.color);
  const foliage = paint("leaf", "Tree canopy", "Baumkrone", winter ? "#b6c4be" : tree.color);
  const low = paint("low", "Low planting", "Unterwuchs", winter ? "#dce6e6" : shrub.flowering ? site.garden.plants.shrub.flowerColor : shrub.color);
  const bark = paint("bark", "Branch wood", "Astholz", study === "heath" ? "#c7c1af" : "#715f51");
  const earth = paint("earth", "Earth and paths", "Boden und Wege", winter ? "#d7dcd9" : study === "schist" ? "#99765b" : "#bea982");
  const stone = paint("stone", "Exposed stone", "Anstehendes Gestein", study === "limestone" ? "#e3d4b8" : study === "bay" ? "#6b7378" : "#827a70");
  const water = paint("water", "Water", "Wasser", study === "lake" ? "#6199b2" : study === "bay" ? "#447d89" : "#648f8e");
  const baseDepth = { meadow: -2.15, limestone: -2.9, heath: -1.45, lake: -4.5, schist: -3.5, orchard: -2.6, allotment: -1.15, bay: -2.25 }[study];
  const base = (material: string) => ({ id: "landscape-" + study + "-" + solids.length, material, bone: "site", role: "ground" as const, tone: 0.62 });
  const point = (r: number, d: number, h: number, radii: Vector3, material: string) => {
    solids.push({ ...base(material), kind: "ellipsoid", radii, transform: { translation: local(r, d, h) } });
  };
  const drift = (r: number, d: number, count: number) => {
    const rocky = study === "limestone";
    for (let i = 0; i < count; i++) {
      const angle = 2.4 * i + r, radius = Math.sqrt(i), scale = (rocky ? 1.3 : 1.4) - i * 0.14;
      const radii: Vector3 = rocky ? [1.04 * scale, 0.61 * scale, 0.78 * scale] : [scale, 0.25 * scale, 0.61 * scale];
      point(r + radius * Math.cos(angle), d + (rocky ? 0.69 : 0.56) * radius * Math.sin(angle), rocky ? -0.2 : 0.04, radii, rocky && i === 1 ? stone : low);
    }
  };
  const trunk = (r: number, d: number, y: number, h: number) => {
    const crown = h * Math.cbrt(tree.foliage);
    solids.push({ ...base(bark), kind: "capsule", p0: local(r, d, y), p1: local(r, d, y + 0.78 * h), r0: h * 0.024, r1: h * 0.009 });
    for (const sign of [-1, 1]) {
      const arm = sign * h * 0.12;
      solids.push({ ...base(bark), kind: "capsule", p0: local(r, d, y + h * 0.38), p1: local(r + arm, d, y + h * 0.77), r0: h * 0.014, r1: h * 0.005 });
      if (crown > 0) point(r + arm, d, y + h * (0.66 + sign * 0.05), [0.2 * crown, 0.3 * crown, 0.23 * crown], foliage);
    }
  };
  const strip = (a: Vector3[], b: Vector3[], bottom: number, material: string) => {
    const n = a.length, m = 2 * n, top = [...a, ...b];
    const vertices = [...top, ...top.map(([u, , w]): Vector3 => [u, grade + bottom, w])];
    const triangles: Vector3[] = [];
    for (let i = 0; i < n - 1; i++) {
      const j = i + n;
      triangles.push([i, i + 1, j + 1], [i, j + 1, j], [i + m, j + m + 1, i + m + 1], [i + m, j + m, j + m + 1]);
    }
    const rim = [...a.map((_, i) => i), ...b.map((_, i) => m - 1 - i)];
    rim.forEach((i, k) => {
      const j = rim[(k + 1) % m]!;
      triangles.push([i, i + m, j + m], [i, j + m, j]);
    });
    solids.push({ ...base(material), kind: "polyhedron", vertices, triangles, creaseDeg: 35 });
  };
  const course = (r: number, width: number, d: number, depth: number, y: number, h: number, material: string) => {
    const section = (at: number) => [local(r - width / 2, at, y + h), local(r + width / 2, at, y + h)];
    strip(section(d), section(d + depth), y, material);
  };
  const steep = study === "lake" || study === "schist";
  const widthAtBack = steep && outlook ? 24 : 16;
  const line = (depth: number, y: number, bend: number) => Array.from({ length: 11 }, (_, i) => {
    const r = i / 5 - 1;
    const d = depth + bend * Math.sin(i * 1.13) * (1 - r * r);
    return local((half + (widthAtBack - half) * d / 16) * r, d, y);
  });
  let front = line(0, 0, 0);
  const terrace = (depth: number, y: number, material: string, bend = 0) => {
    const next = line(depth, y, bend);
    strip(front, next, baseDepth, material);
    front = next;
  };
  switch (study) {
    case "meadow":
      terrace(2, 0, earth);
      terrace(5.5, 0, turf, 1);
      terrace(6, -0.5, low, 1);
      terrace(8, -0.5, water, 1);
      terrace(8.5, 0, low, 1);
      terrace(16, 0, turf);
      for (const r of [-12, -9, 8, 11, 14]) trunk(r, 12 + Math.sin(r), 0, 4 + Math.cos(r));
      break;
    case "limestone":
      terrace(3, -0.25, earth, 0.8);
      terrace(9, -0.25, turf, 1);
      terrace(12, 0.25, stone, 1);
      terrace(16, 0.25, turf);
      for (const [r, d, n] of [[-13, 6, 6], [-8, 5, 4], [-4, 6.8, 3], [6.8, 6.5, 6], [12.5, 5, 5]] as const) drift(r, d, n);
      for (const r of [-12, -7, 11]) trunk(r, 14, 0.25, 4.1);
      break;
    case "heath":
      terrace(5, 0, turf, 1.3);
      terrace(6.6, 0, earth, 1.3);
      terrace(16, 0, turf);
      for (const [r, d, n] of [[-13.6, 2.2, 6], [-8.7, 3, 5], [-5.9, 2, 3], [4.6, 2.5, 4], [10.5, 1.9, 5], [13.5, 3.2, 3]] as const) drift(r, d, n);
      for (const [r, d, h] of [
        [-14, 9.4, 5.2], [-13, 13.8, 4.7], [-11.2, 11.6, 6.7], [-9.7, 8.8, 3.8],
        [-8.6, 13.8, 7.1], [-6.6, 10.4, 5.5], [-5.2, 13.1, 4.2],
        [6.5, 11.8, 4.6], [8.2, 8.8, 3.6], [9.6, 13.5, 6.9],
        [11.4, 10.1, 5.6], [13.5, 13.4, 5.2], [14.2, 9.2, 3.9]
      ] as const) trunk(r, d, 0, h);
      break;
    case "lake":
    case "schist":
    case "orchard": {
      const vineyard = study !== "orchard";
      const fall = study === "lake" ? 1.23 : vineyard ? 0.93 : 0.62;
      for (let i = 0; i < 3; i++) {
        const d = i * 3, h = -i * fall;
        terrace(d + 2.66, h, vineyard ? earth : turf);
        terrace(d + 3, h - fall, stone);
        if (vineyard) {
          for (let row = 0; row < 2; row++) {
            const start = d + 0.43 + row * 1.15;
            course(0, half * 1.8, start, 0.42, h, 0.71, low);
            for (let j = -3; j <= 3; j++) course(j * half * 0.29, 0.08, start - 0.07, 0.09, h, 0.96, bark);
          }
        } else {
          const rows = [[-12, -7.8, 7.5], [-10, 5.2, 11], [-13.5, -8.7, 8.5]];
          rows[i]!.forEach((r, j) => trunk(r, d + 1.25, h, 3 + 0.4 * j));
        }
      }
      terrace(11, -3 * fall, turf);
      terrace(12, -3 * fall - 0.3, stone, 0.6);
      terrace(16, -3 * fall - 0.3, study === "schist" ? turf : water);
      break;
    }
    case "allotment":
      terrace(1.7, 0, earth);
      terrace(16, 0, turf);
      for (const side of [-1, 1]) {
        course(side * 4.3, 7.7, 2.2, 0.45, 0, 1.18, low);
        for (let i = 0; i < 5; i++) {
          course(side * 4.4, 6.3, 3.7 + i * 1.24, 0.9, 0, 0.18, earth);
          course(side * 4.4, 6.15, 3.9 + i * 1.24, 0.5, 0.18, 0.28, i % 2 ? low : foliage);
        }
        trunk(side * 8, 12, 0, 5.2);
      }
      course(0, 1.15, 1.7, 14, 0, 0.035, earth);
      break;
    case "bay":
      terrace(4, 0, turf, 1.3);
      terrace(6, -1.35, stone, 1.3);
      terrace(7, -1.55, earth, 1.3);
      if (!outlook) terrace(16, -1.55, water);
      for (const side of [-1, 1]) course(7.5 * side, 12.6, 1.15, 0.52, 0, 0.7, stone);
      for (let i = 0; i < 10; i++) point(12 * Math.sin(i * 1.91), 9 + Math.cos(i), -1.45, [0.84, 0.39 + 0.2 * Math.sin(i), 0.62], stone);
      break;
  }
  if (!outlook) return extendHouseScene(asset, styling, materials, solids, "landscape");
  const plain = study === "meadow";
  const horizon = study === "bay" ? "#a4bfbc" : study === "meadow" ? "#bfd0b1" : "#b9cdd2";
  const distant = paint("relief", "Sampled skyline", "Höhenprofil", winter ? "#dee6e9" : horizon);
  const samples = relief[asset.id as keyof typeof relief];
  const sky = skylineOf(samples, site.viewAzimuth);
  const [ex, ey, ez] = site.outlook.eye;
  const lateral = (ez - z) * fx - (ex - x) * fz;
  const eyeDepth = (ex - x) * fx + (ez - z) * fz;
  if (study === "bay") {
    const radius = 200, ridgeRadius = radius + 3;
    const shore = sky.map(({ angle, slope }) => {
      const bearing = angle * Math.PI / 180;
      const at = (range: number, height: number) => local(lateral + range * Math.sin(bearing), eyeDepth + range * Math.cos(bearing), height);
      return {
        waterline: at(radius, front[0]![1] - grade),
        crest: slope === null ? null : at(ridgeRadius, ey - grade + ridgeRadius * slope)
      };
    });
    const far: Vector3[] = [shore[0]!.waterline];
    for (let i = 1; i < shore.length; i++) {
      const a = shore[i - 1]!, b = shore[i]!;
      const end = Math.round(i * (front.length - 1) / (shore.length - 1));
      const divisions = end + 1 - far.length;
      for (let j = 1; j < divisions; j++) {
        const lerp = (axis: 0 | 2) => a.waterline[axis] + (b.waterline[axis] - a.waterline[axis]) * j / divisions;
        far.push([lerp(0), a.waterline[1], lerp(2)]);
      }
      far.push(b.waterline);
      if (a.crest && b.crest) strip([a.waterline, b.waterline], [a.crest, b.crest], baseDepth, distant);
    }
    strip(front, far, baseDepth, water);
    return extendHouseScene(asset, styling, materials, solids, "outlook");
  }
  const distance = 20 - eyeDepth;
  const middle = steep ? [
    paint("foothill", "Near relief", "Nahes Relief", winter ? "#a4b7c0" : study === "lake" ? "#6998ab" : "#6f8466"),
    paint("foothill-far", "Middle relief", "Mittleres Relief", winter ? "#c4d2d7" : study === "lake" ? "#9dbcca" : "#91a699")
  ] : plain ? [
    paint("plain", "Distant foreground", "Ferne Ebene", winter ? "#e3ebec" : "#9bb687")
  ] : [];
  for (let i = 1; i < sky.length; i++) {
    const segment = sky.slice(i - 1, i + 1);
    if (segment.some(s => s.slope === null)) continue;
    const ridge = segment.map(({ angle, slope }) => {
      const r = distance * Math.tan(angle * Math.PI / 180);
      return local(lateral + r, 20, ey - grade + Math.hypot(distance, r) * slope!);
    });
    let foot = segment.map(({ angle }) => local(lateral + (distance - 4) * Math.tan(angle * Math.PI / 180), 16, front[0]![1] - grade));
    for (const [k, material] of middle.entries()) {
      const ring = k === 0 ? 0 : study === "lake" ? 2 : 1;
      const band: Vector3[] = [];
      for (const { angle } of segment) {
        const depth = 17 + k;
        const r = (distance + depth - 20) * Math.tan(angle * Math.PI / 180);
        const index = samples.bearings.findIndex(b => Math.abs((b - site.viewAzimuth + 540) % 360 - 180 - angle) < 1e-5);
        const height = samples.elevationM[index]?.[ring];
        if (height == null && !plain) continue;
        const rise = plain ? (front[0]![1] - ey) / 100 : (height! - samples.originM) / samples.distancesM[ring]!;
        band.push(local(lateral + r, depth, ey - grade + Math.hypot(distance + depth - 20, r) * rise));
      }
      if (band.length !== 2) continue;
      strip(foot, band, Math.min(baseDepth, ...[...foot, ...band].map(p => p[1] - grade - 0.5)), material);
      foot = band;
    }
    strip(foot, ridge, Math.min(baseDepth, ...[...foot, ...ridge].map(p => p[1] - grade - 0.5)), distant);
  }
  return extendHouseScene(asset, styling, materials, solids, "outlook");
}
