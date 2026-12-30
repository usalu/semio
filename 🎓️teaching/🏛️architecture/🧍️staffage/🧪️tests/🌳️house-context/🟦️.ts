/** 🌳️ Compare site-plan tree and panel geometry against independent Three.js projections. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { Box3, Color, Ray, Triangle, Vector2 as Point, Vector3 } from "three";
import { floralDisplay } from "../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🌸️bloom/🟦️.ts";
import { getHouseSite, houseViewVector, type HouseSite } from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import Ajv2020 from "ajv/dist/2020";
import zones from "../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🌱️planting/🔣️.json";
import zoneSchema from "../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🌱️planting/🧬️schema/🔣️.json";
import { houseScene } from "../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { houseContextTag, housePlantingPlan, houseContext, outdoorActivity, withHouseContext } from "../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import type { Asset, DrawingText, Shape, Vector2, VolumeSolid } from "../../🧬️schema/🟦️.ts";
import { copyMesh } from "../../🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { houseSun } from "../../🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { inside, point } from "../../🔨️modules/🗂️catalog/🏠️house/🗺️layout/📐️geometry/🟦️.ts";
import { evaluate, flattenPath } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

type Vectors = {
  readonly solar: {
    readonly samples: readonly (readonly [month: number, hour: number, utcOffset: number])[];
    readonly roofSamples: readonly (readonly [month: number, hour: number, utcOffset: number])[];
    readonly sites: readonly { readonly id: string; readonly prefix: string; readonly modules: number; readonly minimumIncidence: number; readonly utcOffsetShift?: number; readonly winterShade?: { readonly trees: readonly string[]; readonly maximumRays: number } }[];
  };
  readonly zoneCodes: readonly string[];
  readonly focalRuns: Record<string, readonly (readonly [string, number])[]>;
  readonly months: readonly number[];
  readonly courts: readonly { house: string; floor: string; level: number; equipment: string; heading: Vector2 }[];
  readonly strata: readonly string[];
  readonly heathAccent: { house: string; species: string; source: string; heightM: readonly [number, number]; headDiameterM: readonly [number, number]; bloomMonths: readonly number[] };
  readonly minimumPanelSeparationM: number;
  readonly dormant: readonly { house: string; role: string; months: readonly number[] }[];
  readonly bloomIntensity: readonly number[];
  readonly bloomSamples: readonly { parts: number; crowns: boolean; counts: readonly number[] }[];
  readonly treeScaffolds: readonly { species: string; limbs: number; drooping: boolean }[];
  readonly sites: readonly (readonly [string, string | null, number, number])[];
};
type Polyhedron = Extract<VolumeSolid, { kind: "polyhedron" }>;

const data = fixture<Vectors>("🌳️house-context");
const round = (value: number): number => Math.round(value * 1e5) / 1e5;

function planArea(points: readonly Vector2[]): number {
  return Math.abs(points.reduce((sum, [x, z], i) => {
    const [nextX, nextZ] = points[(i + 1) % points.length]!;
    return sum + x * nextZ - z * nextX;
  }, 0)) / 2;
}

function faceTriangles(panel: Polyhedron): Triangle[] {
  return panel.triangles.slice(0, 2).map(([a, b, c]) => new Triangle(new Vector3(...panel.vertices[a]!), new Vector3(...panel.vertices[b]!), new Vector3(...panel.vertices[c]!)));
}

/** ☀️ A positive separating interval on a box axis or a cross product of two panel edges gives a lower bound on 3D clearance. */
function sculptureGap(p: Polyhedron, q: Polyhedron) {
  const points = (panel: Polyhedron) => panel.vertices.map(v => new Vector3(...v));
  const a = points(p), b = points(q);
  const edges = (points: Vector3[]) => [1, 3, 4].map(i => points[i]!.clone().sub(points[0]!).normalize());
  const u = edges(a), v = edges(b);
  let gap = -Infinity;
  for (const axis of [...u, ...v, ...u.flatMap(e => v.map(f => new Vector3().crossVectors(e, f)))]) {
    if (axis.lengthSq() < 1e-14) continue;
    axis.normalize();
    const ap = a.map(point => axis.dot(point)), bp = b.map(point => axis.dot(point));
    gap = Math.max(gap, Math.min(...ap) - Math.max(...bp), Math.min(...bp) - Math.max(...ap));
  }
  return gap;
}

function checkTrees(species: string, solids: readonly VolumeSolid[], plan: readonly Shape[]) {
  const form = data.treeScaffolds.find((tree) => tree.species === species);
  assert.ok(form, species);
  const trunks = solids.filter((solid) => solid.id.endsWith("-trunk"));
  assert.ok(trunks.length, species);
  for (const trunk of trunks) {
    const id = trunk.id.slice(0, -6);
    const limbs = solids.filter((solid) => solid.id.startsWith(id + "-tip-"));
    assert.equal(limbs.length, form.limbs, id);
    for (const limb of limbs) {
      assert.ok(limb.kind === "capsule");
      assert.equal(limb.p1[1] < limb.p0[1], form.drooping, limb.id);
    }
    const crowns = solids.filter((solid) => solid.id.startsWith(id + "-crown-"));
    if (!crowns.length) {
      assert.equal(plan.filter((s) => s.id.startsWith(id + "-fork-") && s.kind === "poly" && !s.filled).length, form.limbs, id);
      continue;
    }
    assert.equal(crowns.length, form.limbs + 1, id);
    const ring = plan.find((s) => s.id === id);
    assert.ok(ring?.kind === "poly", id);
    const circles = crowns.map((crown) => {
      assert.ok(crown.kind === "ellipsoid" && crown.transform?.translation);
      const [x, , z] = crown.transform.translation;
      return { centre: new Point(x, z), radius: crown.radii[0] };
    });
    for (const point of ring.points) {
      const edge = new Point(...point);
      assert.equal(round(Math.abs(Math.min(...circles.map(({ centre, radius }) => centre.distanceTo(edge) - radius)))), 0, id);
    }
  }
}

function checkBloom() {
  for (const { parts, crowns, counts } of data.bloomSamples) {
    let previous: number[] = [];
    for (const [j, progress] of data.bloomIntensity.entries()) {
      const { indices, plan } = floralDisplay(parts, crowns, 0, progress, "#345678", "#c5e1fd");
      assert.equal(indices.length, counts[j]);
      assert.equal(new Set(indices).size, indices.length);
      assert.ok(previous.every(i => indices.includes(i)));
      const target = new Color("#345678").convertLinearToSRGB().lerp(new Color("#c5e1fd").convertLinearToSRGB(), indices.length / parts).toArray();
      assert.ok(new Color(plan).convertLinearToSRGB().toArray().every((channel, i) => Math.abs(channel - target[i]!) < 0.002));
      previous = indices;
    }
  }
}

function checkPlantOutlook(site: HouseSite, solids: readonly VolumeSolid[]) {
  const { eye, depressionDeg } = site.outlook;
  const [x, z] = houseViewVector(site);
  const ray = new Ray(new Vector3(...eye), new Vector3(x, -Math.tan(depressionDeg * Math.PI / 180), z).normalize());
  for (const solid of solids) {
    if (!solid.id.startsWith("garden-") || !solid.material.startsWith("site-")) continue;
    if (solid.kind === "capsule") {
      const distance = ray.distanceSqToSegment(new Vector3(...solid.p0), new Vector3(...solid.p1));
      assert.ok(distance > Math.max(solid.r0, solid.r1) ** 2, solid.id);
    } else if (solid.kind === "ellipsoid") {
      assert.ok(solid.transform?.translation);
      const radii = new Vector3(...solid.radii);
      const local = ray.clone();
      local.origin.sub(new Vector3(...solid.transform.translation)).divide(radii);
      local.direction.divide(radii).normalize();
      assert.ok(local.distanceSqToPoint(new Vector3()) > 1, solid.id);
    }
  }
}

function checkPlanting(id: string) {
  const { canopy, borders } = zones[id as keyof typeof zones];
  const positions = housePlantingPlan(id);
  assert.equal(new Set(positions.map(p => p.zone)).size, borders.length + 1);
  assert.deepEqual(positions.filter(p => p.role === "tree").map(({ x, z }) => [x, z]), canopy.trees);
  for (const [row, bed] of borders.entries()) {
    assert.equal(bed.code, data.zoneCodes[row]);
    const [role, count] = data.focalRuns[id]![row]!;
    const plants = positions.filter(p => p.zone === bed.id);
    assert.ok(bed.runs.some(run => run[0] === role && run[1] === count), bed.id);
    const start = new Point().fromArray(bed.start), axis = new Point().fromArray(bed.end).sub(start);
    let offset = 0, previous = 0;
    for (const run of bed.runs) {
      const end = Number(run[2]), n = Number(run[1]);
      assert.ok(end > previous);
      for (let j = 0; j < n; j++) {
        const plant = plants[offset++]!;
        assert.equal(plant.role, run[0]);
        assert.deepEqual(plant.zoneName, bed.name);
        assert.equal(plant.zoneCode, bed.code);
        const percent = 100 * new Point(plant.x, plant.z).sub(start).dot(axis) / axis.lengthSq();
        assert.equal(round(percent), round(previous + (j + 0.5) * (end - previous) / n));
        if (id === "stacked-box-house" && row === 2 && plant.x >= -4.5 && plant.x <= 1.5) assert.equal(plant.role, "groundcover");
        if (id === "street-court-house" && row === 2 && Math.abs(plant.z) <= 1) assert.notEqual(plant.role, "shrub");
      }
      previous = end;
    }
    assert.equal(previous, 100);
    assert.equal(offset, plants.length);
  }
  return positions;
}

function measure(reference: boolean) {
  checkBloom();
  const validate = new Ajv2020().compile(zoneSchema);
  assert.ok(validate(zones), JSON.stringify(validate.errors));
  assert.deepEqual(Object.keys(zones).sort(), data.sites.map(s => s[0]).sort());
  assert.equal(outdoorActivity(6, 23), "sheltered");
  assert.equal(outdoorActivity(6, 12, { rainShare: 2 }), "sheltered");
  assert.equal(outdoorActivity(2, 12, { rainShare: 1, snowM: 0.1 }), "snow");
  return { projection: data.sites.map(([id, sculpture, roofCount, petalCount]) => {
    const asset = JSON.parse(readFileSync(new URL(`../../🗂️catalog/🏠️houses/${id}/🔣️.json`, import.meta.url), "utf8")).asset as Asset;
    const site = getHouseSite(id);
    assert.ok(site, id);
    const positions = checkPlanting(id);
    const bearing = site.northAzimuth * Math.PI / 180;
    const south = new Vector3(Math.sin(bearing), 0, Math.cos(bearing));
    const palettes = new Set<string>();
    const volumes = data.months.map((month) => {
      const { solids, plan, materials } = houseContext(asset, month);
      const court = data.courts.find(c => c.house === id);
      if (court) {
        const prop = solids.find(s => s.id === "visitor-" + court.equipment);
        assert.equal(!!prop, month === 7, id);
        if (prop) {
          const shoe = solids.find(s => s.id === "visitor-shoe-left");
          assert.ok(shoe?.kind === "capsule");
          assert.equal(round(shoe.p0[1] - 0.09), court.level);
          const step = new Vector3(...shoe.p1).sub(new Vector3(...shoe.p0)).setY(0).normalize();
          assert.ok(step.dot(new Vector3(court.heading[0], 0, court.heading[1])) > 0.999);
          assert.ok(!houseContext(asset, month, "sheltered").solids.some(s => s.id.startsWith("visitor-")));
        }
      }
      if (id === data.heathAccent.house) {
        const { species, source, heightM, headDiameterM, bloomMonths } = data.heathAccent;
        const accent = site.garden.plants.accent;
        assert.equal(accent.scientificName, species);
        assert.ok(site.references.includes(source));
        assert.deepEqual(accent.bloomMonths, bloomMonths);
        assert.ok(accent.matureHeight >= heightM[0] && accent.matureHeight <= heightM[1]);
        const heads = solids.filter(s => s.id.startsWith("garden-accent-") && s.id.includes("-head-"));
        assert.equal(heads.length > 0, bloomMonths.includes(month));
        for (const head of heads) {
          assert.ok(head.kind === "ellipsoid");
          const d = 2 * head.radii[0];
          assert.ok(d >= headDiameterM[0] && d <= headDiameterM[1]);
          assert.ok(head.radii.every(r => r === d / 2));
        }
      }
      checkPlantOutlook(site, solids);
      checkTrees(site.garden.plants.tree.scientificName, solids, plan);
      palettes.add(materials.map((material) => material.colour).join(","));
      assert.equal(new Set(solids.map((solid) => solid.id)).size, solids.length);
      const shapes = new Set(plan.map(s => s.id));
      const models = new Set(solids.map(s => s.id.split("-").slice(0, 3).join("-")));
      for (const stratum of data.strata) {
        const visible = !data.dormant.some(d => d.house === id && d.role === stratum && d.months.includes(month));
        const prefix = `garden-${stratum}-`;
        const group = positions.filter(p => p.role === stratum);
        assert.ok(group.length > 0);
        for (const { index } of group) {
          const key = prefix + index;
          assert.equal(shapes.has(key + (stratum === "tree" ? "-trunk" : "")), visible, key);
          assert.equal(models.has(key), visible, key);
        }
      }
      const roof = solids.filter((solid) => solid.id.startsWith("pv-roof-"));
      const sculptural = sculpture === null ? [] : solids.filter((solid) => solid.id.startsWith(`pv-${sculpture}-`));
      assert.equal(roof.length, roofCount, id);
      assert.equal(sculptural.length, petalCount, id);
      for (const [j, first] of sculptural.entries()) {
        assert.ok(first.kind === "polyhedron");
        if (first.id === "pv-fan-2") {
          const normal = faceTriangles(first)[0]!.getNormal(new Vector3());
          assert.equal(round(normal.dot(south)), round(Math.sin(28 * Math.PI / 180)));
        }
        if (first.id.startsWith("pv-sail-")) {
          const normal = faceTriangles(first)[0]!.getNormal(new Vector3());
          const horizontal = normal.clone().setY(0).normalize();
          assert.ok(horizontal.angleTo(south) <= Math.PI / 15 + 1e-8, first.id);
          for (const month of [3, 6]) {
            const sun = houseSun(site, { year: 2026, month, day: 21, hour: 12 });
            assert.ok(sun && normal.dot(new Vector3(...sun.direction).normalize()) > 0.65, first.id);
          }
          const mast = solids.find(s => s.id === "solar-mast"), mount = solids.find(s => s.id === "mount-" + first.id);
          assert.ok(mast?.kind === "capsule" && mount?.kind === "capsule");
          assert.deepEqual(mount.p0, mast.p1);
          const back = new Vector3(...first.vertices[4]!).lerp(new Vector3(...first.vertices[6]!), 0.5);
          assert.ok(back.distanceTo(new Vector3(...mount.p1)) < mount.r1);
        }
        for (const other of sculptural.slice(0, j)) {
          assert.ok(other.kind === "polyhedron");
          const gap = sculptureGap(first, other);
          assert.ok(gap >= data.minimumPanelSeparationM, `${first.id} / ${other.id} gap ${gap} m`);
        }
      }
      return [...roof, ...sculptural].map((solid) => {
        if (solid.kind !== "polyhedron") throw Error(solid.id);
        const footprint = plan.find((shape) => shape.id === solid.id);
        if (footprint?.kind !== "poly") throw Error(solid.id);
        const triangles = faceTriangles(solid);
        if (solid.id.startsWith("pv-roof-")) assert.equal(round(triangles[0]!.getNormal(new Vector3()).dot(south)), round(Math.sin(Math.PI / 15)), solid.id);
        const area = reference ? triangles.reduce((sum, triangle) => sum + triangle.getArea() * triangle.getNormal(new Vector3()).y, 0) : planArea(footprint.points);
        return [solid.id, round(area)];
      });
    });
    assert.ok(palettes.size > 1, id);
    const contextual = withHouseContext(asset, 6);
    const scale = contextual.representations["500"];
    if (scale.status !== "authored") throw Error(id);
    const sitePlan = scale.drawings?.find((drawing) => drawing.kind === "site-plan");
    assert.ok(sitePlan, id);
    for (const code of data.zoneCodes) {
      const markerId = "planting-zone-" + code.toLowerCase();
      const marker: Shape | DrawingText | undefined = sitePlan.geometry.find((shape) => shape.id === markerId);
      assert.ok(marker?.kind === "text");
      assert.deepEqual(marker.text, { en: code, de: code });
      const ring = sitePlan.geometry.find((shape) => shape.id === markerId + "-ring");
      assert.ok(ring?.kind === "ellipse");
      const at = new Point(ring.cx, ring.cy);
      for (const shape of sitePlan.geometry) {
        if (shape.kind !== "poly" || !/^(bed-|pv-|north-arrow|view-arrow)/.test(shape.id)) continue;
        for (const [j, point] of shape.points.entries()) {
          const start = new Point(...point);
          const edge = new Point(...shape.points[(j + 1) % shape.points.length]!).sub(start);
          const t = at.clone().sub(start).dot(edge) / (edge.lengthSq() || 1);
          assert.ok(at.distanceTo(start.addScaledVector(edge, Math.max(0, Math.min(1, t)))) > ring.rx, id + code + shape.id);
        }
      }
    }
    assert.equal(sitePlan.geometry.filter((shape) => shape.id === "north-arrow" || shape.id === "view-arrow").length, 2, id);
    return [id, volumes];
  }) };
}

function referenceUpperArea(solid: VolumeSolid) {
  const { positions, indices } = copyMesh(solid, { chordM: 0.01, minSegments: 8, maxSegments: 32 });
  const point = (i: number) => new Vector3().fromArray(positions, indices[i]! * 3);
  let area = 0;
  for (let i = 0; i < indices.length; i += 3) {
    const triangle = new Triangle(point(i), point(i + 1), point(i + 2));
    const y = triangle.getNormal(new Vector3()).y;
    if (y >= Math.SQRT1_2) area += y * triangle.getArea();
  }
  return round(area);
}

function snowArea(cap: VolumeSolid) {
  assert.ok(cap.kind === "polyhedron");
  let area = 0;
  const edges = new Set<string>();
  for (const [i, j, k] of cap.triangles) {
    for (const [a, b] of [[i, j], [j, k], [k, i]] as const) {
      const key = a + ":" + b;
      assert.ok(!edges.has(key), cap.id);
      edges.add(key);
    }
    const a = cap.vertices[i]!, b = cap.vertices[j]!, c = cap.vertices[k]!;
    area += Math.max(0, (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])) / 2;
  }
  for (const key of edges) assert.ok(edges.has(key.split(":").reverse().join(":")), cap.id);
  return round(area);
}

const pavingAreas: Record<string, Record<string, number>> = {
  "corner-football-house": { "terrain-terrace": 87.895, "terrain-forecourt": 46.4334 },
  "courtyard-pool-house": { "terrain-courtyard": 79.769 },
  "hillside-badminton-house": { "terrain-paving": 23.11, "terrain-front-lawn-west": 40.65, "terrain-front-lawn-middle": 5.85, "terrain-front-lawn-east": 35.39, "entrance-step": 0, "garage-ramp": 0 },
  "slope-cantilever-house": { paving: 44.38, "lower-paving": 10.92 },
  "stacked-box-house": { "terrace-paving": 94.2733, "forecourt-paving": 66.7979 },
  "street-court-house": { "terrain-forecourt": 2.0011 },
  "twin-cantilever-house": { "terrain-paving": 35.43, "terrain-entrance-step": 0, "terrain-entrance-podium": 0 },
};

const exposureSamples: Record<string, readonly (readonly [string, Vector2, Vector2])[]> = {
  "corner-football-house": [["terrain-terrace", [1, -6], [3, 10]], ["terrain-forecourt", [20, 0], [30, 0]]],
  "courtyard-pool-house": [["terrain-courtyard", [8, 0], [10, 0]], ["terrain-courtyard", [16.7, 7], [20.7, 7]]],
  "hillside-badminton-house": [["terrain-paving", [2, -11.49], [2, -11.51]], ["terrain-paving", [4.49, -9], [4.51, -9]], ["terrain-front-lawn-west", [-4.25, -10], [-4.7, -10]], ["terrain-front-lawn-middle", [1, -11.49], [1, -11.51]], ["terrain-front-lawn-east", [4.25, -10], [4.7, -10]]],
  "slope-cantilever-house": [["paving", [2, 0], [2, 4]], ["lower-paving", [9.8, 0], [10.2, 0]]],
  "stacked-box-house": [["terrace-paving", [4, -4], [4, -7]], ["forecourt-paving", [8, 5], [-12, 5]]],
  "street-court-house": [["terrain-forecourt", [12, 2], [12, 4.7]]],
  "twin-cantilever-house": [["terrain-paving", [5, -11], [7, -13]]],
};

function parcelFinish(reference: boolean) {
  return { projection: data.sites.map(([id]) => {
    const asset = JSON.parse(readFileSync(new URL(`../../🗂️catalog/🏠️houses/${id}/🔣️.json`, import.meta.url), "utf8")).asset as Asset;
    const scene = (finish: "clear" | "damp" | "snow") => {
      const current = withHouseContext(asset, 6, "sheltered", finish);
      if (finish === "snow") for (const [scale, detail] of Object.entries(current.volumes)) {
        if (detail.status !== "authored") continue;
        assert.equal(new Set(detail.body.map(s => s.id)).size, detail.body.length, id + "/" + scale);
        for (const shell of detail.body) {
          if (!shell.id.startsWith("snow-")) continue;
          assert.ok(shell.kind === "polyhedron");
          const adjacent = shell.vertices.map(() => new Set<number>());
          for (const [a, b, c] of shell.triangles) {
            adjacent[a]!.add(b);
            adjacent[b]!.add(c);
            adjacent[c]!.add(a);
          }
          const connected = new Set([0]);
          for (const i of connected) for (const j of adjacent[i]!) connected.add(j);
          assert.equal(connected.size, shell.vertices.length, id + "/" + scale + "/" + shell.id);
        }
      }
      const volume = current.volumes["500"], rep = current.representations["500"];
      assert.ok(volume.status === "authored" && rep.status === "authored");
      const plan = rep.drawings?.find(d => d.kind === "site-plan")?.geometry;
      assert.ok(plan);
      const colours = new Map(current.materials.map(m => [m.id, m.colour]));
      return { plan, body: new Map(volume.body.map(s => [s.id, s])), colours };
    };
    const clear = scene("clear"), damp = scene("damp"), snow = scene("snow");
    const caps = [...snow.body.values()].filter(s => s.id.startsWith("snow-"));
    assert.ok(caps.length > 6, id);
    const playSurfaces = data.courts.filter(court => court.house === id).map(court => court.floor);
    if (id === "corner-football-house") playSurfaces.push("terrain-pad");
    for (const floor of playSurfaces) {
      const cap = snow.body.get("snow-" + floor);
      const shape = snow.plan.find(s => s.id === floor);
      assert.ok(cap && shape && shape.kind !== "text" && shape.material === cap.material, id + "/" + floor);
      assert.ok(referenceUpperArea(cap) > 0);
    }
    for (const solid of clear.body.values()) {
      if (solid.material !== "net" && !(solid.id.startsWith("garden-") && solid.material.startsWith("site-"))) continue;
      assert.ok(!snow.body.has("snow-" + solid.id));
      for (const scene of [snow, damp]) assert.equal(scene.colours.get(scene.body.get(solid.id)!.material), clear.colours.get(solid.material));
    }
    const areas = caps.map(cap => {
      const patch = cap.id.includes("-open-");
      const base = snow.body.get(cap.id.slice(5).split(/-(open|part)-/)[0]!)!;
      const split = cap.id.includes("-part-") || snow.body.has(cap.id + "-part-1");
      if (split && !cap.id.includes("-part-")) {
        const parts = caps.filter(s => s.id === cap.id || s.id.startsWith(cap.id + "-part-"));
        assert.ok(Math.abs(parts.reduce((sum, s) => sum + snowArea(s), 0) - referenceUpperArea(base)) < parts.length * 1e-5, cap.id);
      }
      const area = reference ? referenceUpperArea(patch || split ? cap : base) : snowArea(cap);
      if (patch) {
        const footprint = snow.plan.find(s => s.id === cap.id);
        assert.ok(footprint && footprint.kind !== "text" && footprint.material === cap.material, cap.id);
        assert.deepEqual(snow.body.get(base.id), clear.body.get(base.id));
      }
      assert.equal(snow.colours.get(base.material), clear.colours.get(base.material));
      if (/^(bed|edging)-/.test(base.id)) {
        const footprint = snow.plan.find(s => s.id === base.id);
        assert.ok(footprint?.kind === "poly");
        assert.equal(footprint.material, cap.material);
        assert.equal(round(planArea(footprint.points)), area);
        const wet = damp.plan.find(s => s.id === base.id);
        assert.ok(wet?.kind === "poly" && wet.material === damp.body.get(base.id)!.material);
        const light = (hex: string) => new Color(hex).getHSL({ h: 0, s: 0, l: 0 }).l;
        const dry = light(clear.colours.get(base.material)!);
        assert.ok(light(damp.colours.get(wet.material)!) < dry && light(snow.colours.get(cap.material)!) > dry);
      }
      return [base.id, area] as const;
    });
    assert.equal(areas.filter(([name]) => /^(bed|edging)-/.test(name)).length, 6);
    const planSnow = (part: string, sample: Vector2) => snow.plan.some(shape => {
      if (shape.kind !== "path" || !(shape.id.startsWith("snow-" + part + "-open-") || part.startsWith("terrain-front-lawn-") && shape.id === "snow-terrain-front-lawn-west-rest")) return false;
      return flattenPath(shape.d).rings.filter(ring => inside(point(sample), ring)).length % 2 === 1;
    });
    if (id === "hillside-badminton-house") assert.ok(planSnow("terrain-front-lawn-west", [-9, 15]));
    for (const [part, sheltered, open] of exposureSamples[id] ?? []) {
      assert.equal(planSnow(part, sheltered), false, id + " " + part + " sheltered plan");
      assert.equal(planSnow(part, open), true, id + " " + part + " open plan");
      const covered = caps.filter(s => s.id.startsWith("snow-" + part + "-open-"));
      const hasSnow = ([x, z]: Vector2) => covered.some(s => {
        assert.ok(s.kind === "polyhedron");
        const ray = new Ray(new Vector3(x, 30, z), new Vector3(0, -1, 0));
        const points = s.vertices.map(p => new Vector3(...p));
        return s.triangles.some(([a, b, c]) => ray.intersectTriangle(points[a]!, points[b]!, points[c]!, true, new Vector3()));
      });
      assert.equal(hasSnow(sheltered), false, id + " " + part + " sheltered");
      assert.equal(hasSnow(open), true, id + " " + part + " open");
    }
    for (const [part, expected] of Object.entries(pavingAreas[id] ?? {})) {
      const covered = caps.filter(s => s.id === "snow-" + part || s.id.startsWith("snow-" + part + "-open-"));
      const actual = covered.reduce((sum, cap) => sum + referenceUpperArea(cap), 0);
      assert.ok(Math.abs(actual - expected) < 0.002, id + " " + part + " exposed area " + actual);
    }
    return [id, areas];
  }) };
}


/** 🌞️ Check representative direct rays on the photovoltaic sculpture faces in the posed site. */
function siteSolarExposure(reference: boolean, stepped = false) {
  const sunCalc = createRequire(import.meta.url)("suncalc") as {
    getPosition(utc: Date, latitude: number, longitude: number): { altitude: number; azimuth: number };
  };
  const sites: Vectors["solar"]["sites"] = stepped ? [
    { id: "stacked-box-house", prefix: "pv-roof-", modules: 24, minimumIncidence: 0.49 },
    { id: "twin-cantilever-house", prefix: "pv-roof-", modules: 16, minimumIncidence: 0.40, utcOffsetShift: -1 },
  ] : data.solar.sites;
  return { projection: sites.map(({ id, prefix, modules, minimumIncidence, utcOffsetShift = 0, winterShade }) => {
    const source = JSON.parse(readFileSync(new URL("../../🗂️catalog/🏠️houses/" + id + "/🔣️.json", import.meta.url), "utf8")).asset as Asset;
    const site = getHouseSite(id);
    assert.ok(site, id);
    const samples = stepped ? [[3, 10, 1] as const, ...data.solar.roofSamples, [12, 12, 1] as const] : prefix === "pv-roof-" ? data.solar.roofSamples : data.solar.samples;
    const snapshots = samples.map(([month, hour, offset]) => {
      const asset = withHouseContext(source, month, "walk");
      const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: 50 } });
      const meshes = worldSolids(asset, state.bones, 50, "body").map(mesh => {
        const bounds = new Box3();
        const point = new Vector3();
        for (let i = 0; i < mesh.positions.length; i += 3) bounds.expandByPoint(point.fromArray(mesh.positions, i));
        return { ...mesh, bounds };
      });
      const panels = meshes.filter(mesh => mesh.id.startsWith(prefix));
      assert.equal(panels.length, modules, id);
      const sun = houseSun(site, { year: 2026, month, day: 21, hour });
      assert.ok(sun && sun.elevation > 0, id);
      const utc = new Date(Date.UTC(2026, month - 1, 21, hour - offset - utcOffsetShift));
      const { altitude, azimuth } = sunCalc.getPosition(utc, site.latitude, site.longitude);
      const bearing = azimuth + Math.PI - site.northAzimuth * Math.PI / 180;
      const oracleDirection = new Vector3(Math.sin(bearing) * Math.cos(altitude), Math.sin(altitude), -Math.cos(bearing) * Math.cos(altitude));
      const productionDirection = new Vector3(...sun.direction);
      assert.ok(productionDirection.angleTo(oracleDirection) < Math.PI / 180, id);
      const direction = reference ? oracleDirection : productionDirection;
      let seasonalShadeRays = 0;
      for (const panel of panels) {
        const vertex = (i: number) => new Vector3().fromArray(panel.positions, panel.indices[i]! * 3);
        for (const i of stepped ? [0] : [0, 3]) {
          const face = new Triangle(vertex(i), vertex(i + 1), vertex(i + 2));
          const normal = face.getNormal(new Vector3());
          assert.ok(normal.dot(direction) >= minimumIncidence, panel.id + " at " + month + "/" + hour);
          const grid = [0.08, 0.36, 0.64, 0.92];
          const starts = stepped ? grid.flatMap(u => grid.map(v => face.a.clone().lerp(face.b, u).addScaledVector(face.c.clone().sub(face.b), v))) : [
            face.getMidpoint(new Vector3()),
            face.a.clone().multiplyScalar(0.5).addScaledVector(face.b, 0.25).addScaledVector(face.c, 0.25),
          ];
          for (const start of starts) {
            start.addScaledVector(normal, 0.001);
            const ray = new Ray(start, direction);
            let seasonalShade = false;
            for (const mesh of meshes) {
              if (mesh.id === panel.id || mesh.id === "bus-" + panel.id || !ray.intersectsBox(mesh.bounds)) continue;
              const a = new Vector3(), b = new Vector3(), c = new Vector3(), hit = new Vector3();
              for (let j = 0; j < mesh.indices.length; j += 3) {
                a.fromArray(mesh.positions, 3 * mesh.indices[j]!);
                b.fromArray(mesh.positions, 3 * mesh.indices[j + 1]!);
                c.fromArray(mesh.positions, 3 * mesh.indices[j + 2]!);
                if (!ray.intersectTriangle(a, b, c, false, hit)) continue;
                assert.ok(stepped || month === 12 && winterShade?.trees.some(tree => mesh.id.startsWith(tree)), panel.id + " at " + month + "/" + hour + " shaded by " + mesh.id);
                seasonalShade = true;
                break;
              }
            }
            if (seasonalShade) seasonalShadeRays++;
          }
        }
      }
      const allowance = stepped && id === "twin-cantilever-house" ? (month === 12 ? 50 : month === 3 && hour === 15 ? 18 : 0) : winterShade?.maximumRays ?? 0;
      assert.ok(seasonalShadeRays <= allowance, id + " shaded rays at " + month + "/" + hour + " = " + seasonalShadeRays);
      return [month, hour, panels.length];
    });
    return [id, prefix, snapshots];
  }) };
}

function snowDepth(reference: boolean) {
  const id = "hillside-badminton-house", site = getHouseSite(id);
  assert.ok(site);
  const asset = JSON.parse(readFileSync(new URL(`../../🗂️catalog/🏠️houses/${id}/🔣️.json`, import.meta.url), "utf8")).asset as Asset;
  const tags = new Set<string>();
  const projection = [0, 0.05, 0.24].map(snowM => {
    const scene = houseScene(asset, site, { year: 2026, month: 1, day: 21, hour: 12 }, { rainShare: 0, rainMm: 0, windMS: 2, snowM });
    tags.add(houseContextTag(scene));
    const volume = scene.volumes["500"], rep = scene.representations["500"];
    assert.ok(volume.status === "authored" && rep.status === "authored");
    const shape = rep.drawings?.find(d => d.kind === "site-plan")?.geometry.find(s => s.id === "court-floor");
    assert.ok(shape && shape.kind !== "text");
    const base = volume.body.find(s => s.id === "court-floor");
    assert.ok(base && base.material === "sports-floor");
    const layer = volume.body.find(s => s.id === "snow-court-floor");
    if (snowM === 0) {
      assert.equal(layer, undefined);
      assert.equal(shape.material, base.material);
      return 0;
    }
    assert.ok(layer?.kind === "polyhedron");
    assert.equal(shape.material, layer.material);
    assert.equal(shape.material, "site-snow-sports-floor");
    const box = new Box3().setFromPoints(layer.vertices.map(p => new Vector3(...p)));
    assert.equal(round(box.min.y), round(new Box3().setFromArray(copyMesh(base, { chordM: 0.01, minSegments: 8, maxSegments: 32 }).positions).max.y));
    const heights = layer.vertices.map(p => p[1]);
    const measured = round(reference ? box.getSize(new Vector3()).y : Math.max(...heights) - Math.min(...heights));
    assert.equal(measured, snowM);
    return measured;
  });
  assert.equal(tags.size, projection.length);
  return { projection };
}

function snowWalk(reference: boolean) {
  return { projection: data.sites.map(([id]) => {
    const source = JSON.parse(readFileSync(new URL("../../🗂️catalog/🏠️houses/" + id + "/🔣️.json", import.meta.url), "utf8")).asset as Asset;
    const site = getHouseSite(id);
    assert.ok(site);
    return [id, [0.04, 0.12, 0.25, 0.26, 2].map(snowM => {
      const scene = houseScene(source, site, { year: 2026, month: 1, day: 21, hour: 12 }, { rainShare: 0, rainMm: 0, windMS: 2, snowM });
      const volume = scene.volumes["500"], rep = scene.representations["500"];
      assert.ok(volume.status === "authored" && rep.status === "authored");
      const plan = rep.drawings?.find(d => d.kind === "site-plan");
      assert.ok(plan);
      const walking = snowM <= 0.25;
      assert.equal(plan.geometry.some(s => s.id.startsWith("visitor-")), walking);
      assert.equal(volume.body.some(s => s.id.startsWith("visitor-")), walking);
      const shoes = volume.body.filter(s => s.id.startsWith("visitor-shoe-"));
      assert.equal(shoes.length, walking ? 2 : 0);
      assert.ok(volume.body.some(s => s.id.startsWith("snow-")));
      if (!walking) return [];
      const pose = evaluate(scene, { kind: "pose", pose: scene.presentation.defaultPose }, { kind: "scale", scale: { denominator: 500 } });
      const bodies = worldSolids(scene, pose.bones, 500, "body");
      const layers = bodies.filter(s => s.id.startsWith("snow-"));
      return shoes.map(shoe => {
        const bounds = new Box3().setFromArray(bodies.find(s => s.id === shoe.id)!.positions);
        const point = bounds.getCenter(new Vector3());
        const ray = new Ray(point.setY(30), new Vector3(0, -1, 0));
        let surface = -Infinity;
        for (const layer of layers) {
          const vertex = (i: number) => new Vector3().fromArray(layer.positions, layer.indices[i]! * 3);
          for (let i = 0; i < layer.indices.length; i += 3) {
            const hit = ray.intersectTriangle(vertex(i), vertex(i + 1), vertex(i + 2), true, new Vector3());
            if (hit) surface = Math.max(surface, hit.y);
          }
        }
        const sole = bounds.min.y;
        const expected = Math.min(0.03, snowM / 4);
        const sink = surface - sole;
        assert.ok(Math.abs(sink - expected) < 0.003, id + " shoe sink " + sink);
        return Math.round(100 * (reference ? sink : expected));
      });
    })];
  }) };
}

export default defineTestAdapter({ implementation: "typescript", scenarios: {
  "snow-walk": { subject: () => snowWalk(false), oracle: () => snowWalk(true) },
  "parcel-snow-depth": { subject: () => snowDepth(false), oracle: () => snowDepth(true) },
  "context-projections": { subject: () => measure(false), oracle: () => measure(true) },
  "stepped-roof-sun": { subject: () => siteSolarExposure(false, true), oracle: () => siteSolarExposure(true, true) },
  "site-solar-exposure": { subject: () => siteSolarExposure(false), oracle: () => siteSolarExposure(true) },
  "parcel-finish": { subject: () => parcelFinish(false), oracle: () => parcelFinish(true) },
} });
