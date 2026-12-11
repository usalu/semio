/** ⭕️ Round solids are round in the viewer and in every 3D export: the tessellation quality of a scale follows the roundness rule (chord within 2 % of the smallest feature of the scale and 1/3200 of the asset, at least 24 segments on a circle larger than one feature, capped per scale), with smooth normals on round surfaces and hard normals only at rims.
 *
 * THE REFERENCE is trimesh with numpy in `🐍️.py`, fed with the very triangles and normals of the kernel that the subject hands over as raw bytes: the segments recomputed from the rule, the meridians counted, the gap to the analytic circle or sphere and the normal error measured. The subject states what the rule claims for every mesh; the oracle measures it.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️model-roundness/🔣️.json — the language-agnostic rule and cases
 * @see ../../🔨️modules/🧊️volume/⏱️job/🟦️.ts — `qualityOf` */
import { SphereGeometry } from "three";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { scenesOf, tessellateSolid, type Quality, type Solid } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { modelOfAsset } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { qualityOf } from "../../🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Rule = { paperFeatureMm: number; chordPerFeature: number; largestPerChord: number; referenceScale: number; roundSegments: number; minSegments: number; maxSegments: Record<string, number> };
type Kind = "cylinder" | "sphere" | "capsule" | "loft";
type Vectors = { rule: Rule; markers: { markerFeatures: number; largestM: number[]; scales: number[] }; scales: number[]; assets: { name: string; largestM: number }[]; radiiM: number[]; kinds: Kind[]; catalog: string[] };
type Entry = { name: string; kind: Kind | "revolved"; radiusM: number; lengthM: number; chordM: number; featureM: number; minSegments: number; maxSegments: number; roundSegments: number; positions: number[]; normals: number[]; indices: number[] };

const vectors = fixture<Vectors>("🧊️model-roundness");
const { rule } = vectors;
const featureOf = (scale: number): number => (rule.paperFeatureMm * scale) / 1000;
const assetOf = (largestM: number): Asset => ({ dimensions: { heightM: largestM, widthM: largestM / 2, depthM: largestM / 3 } }) as Asset;
const base = { id: "s", node: "n", material: "m" };
const solidOf = (kind: Kind, r: number): Solid =>
  (kind === "cylinder" ? { ...base, kind: "revolve", profile: [[0, r], [4 * r, r]], axis: [0, 1, 0], origin: [0, 0, 0] }
  : kind === "sphere" ? { ...base, kind: "ellipsoid", radii: [r, r, r] }
  : kind === "capsule" ? { ...base, kind: "capsule", p0: [0, 0, 0], p1: [0, 4 * r, 0], r0: r, r1: r }
  : { ...base, kind: "loft", sections: [{ at: [0, 0, 0], rx: r, ry: r }, { at: [0, 4 * r, 0], rx: r, ry: r }], capStart: true, capEnd: true }) as unknown as Solid;
const entryOf = (name: string, kind: Entry["kind"], radiusM: number, quality: Quality, scale: number, geometry: { positions: number[]; normals: number[]; indices: number[] }): Entry => ({ name, kind, radiusM, lengthM: 4 * radiusM, chordM: quality.chordM, featureM: featureOf(scale), minSegments: quality.minSegments, maxSegments: quality.maxSegments, roundSegments: rule.roundSegments, ...geometry });
const r9 = (value: number): number => Number(value.toPrecision(9));
const segmentsOf = (chordM: number, radiusM: number, scale: number): number => {
  const ratio = Math.min(1, chordM / radiusM);
  const byChord = ratio >= 1 ? rule.minSegments : Math.ceil(Math.PI / Math.acos(1 - ratio));
  return Math.min(rule.maxSegments[String(scale)]!, Math.max(rule.minSegments, byChord, radiusM > featureOf(scale) ? rule.roundSegments : 0));
};
const rawOf = (document: unknown): Uint8Array => new TextEncoder().encode(JSON.stringify(document));
const cases = vectors.assets.flatMap((asset) => vectors.scales.flatMap((scale) => vectors.radiiM.flatMap((radiusM) => vectors.kinds.map((kind) => ({ asset, scale, radiusM, kind, name: `${asset.name}/1:${scale}/${kind}/${radiusM}` })))));
let meshes: Entry[] | undefined;
const roundMeshes = (): Entry[] => (meshes ??= cases.map((c) => {
  const quality = qualityOf(assetOf(c.asset.largestM), c.scale);
  return entryOf(c.name, c.kind, c.radiusM, quality, c.scale, tessellateSolid(solidOf(c.kind, c.radiusM), quality));
}));
const { markerFeatures, largestM: markerSizes, scales: markerScales } = vectors.markers;
const markerRadius = (scale: number): number => (markerFeatures * featureOf(scale)) / 2;
const markerMeshes = (): Entry[] => markerSizes.flatMap((size) => markerScales.flatMap((scale) => vectors.kinds.map((kind) => {
  const quality = qualityOf(assetOf(size), scale);
  return entryOf(`m/${size}/${scale}/${kind}`, kind, markerRadius(scale), quality, scale, tessellateSolid(solidOf(kind, markerRadius(scale)), quality));
})));

const cross = (a: readonly number[], b: readonly number[]): number[] => [a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!];
const unit = (a: readonly number[]): number[] => { const l = Math.hypot(a[0]!, a[1]!, a[2]!); return [a[0]! / l, a[1]! / l, a[2]! / l]; };

/** 🧭️ A full round solid of the catalog about its own axis: its largest radius and its vertices carried into the frame whose Y axis is that axis; `null` for every other solid. */
function aboutAxis(solid: any, geometry: { positions: number[]; normals: number[]; indices: number[] }): { radiusM: number; positions: number[] } | null {
  const frame = (origin: readonly number[], axis: readonly number[]): number[] => {
    const a = unit(axis);
    const e1 = unit(cross(a, Math.abs(a[0]!) < 0.9 ? [1, 0, 0] : [0, 0, 1]));
    const e2 = cross(a, e1);
    const out: number[] = [];
    for (let i = 0; i < geometry.positions.length; i += 3) {
      const d = [geometry.positions[i]! - origin[0]!, geometry.positions[i + 1]! - origin[1]!, geometry.positions[i + 2]! - origin[2]!];
      out.push(d[0]! * e1[0]! + d[1]! * e1[1]! + d[2]! * e1[2]!, d[0]! * a[0]! + d[1]! * a[1]! + d[2]! * a[2]!, d[0]! * e2[0]! + d[1]! * e2[1]! + d[2]! * e2[2]!);
    }
    return out;
  };
  if ((solid.lateralScale ?? 1) !== 1) return null;
  if (solid.kind === "revolve" && (solid.sweepRad === undefined || solid.sweepRad >= 2 * Math.PI - 1e-9)) return { radiusM: Math.max(...solid.profile.map((p: number[]) => p[1]!)), positions: frame(solid.origin, solid.axis) };
  if (solid.kind === "ellipsoid") return { radiusM: Math.max(...solid.radii), positions: geometry.positions.map((v, i) => v / solid.radii[i % 3]) };
  if (solid.kind === "capsule" && Math.hypot(solid.p1[0] - solid.p0[0], solid.p1[1] - solid.p0[1], solid.p1[2] - solid.p0[2]) > Math.max(solid.r0, solid.r1)) return { radiusM: Math.max(solid.r0, solid.r1), positions: frame(solid.p0, [solid.p1[0] - solid.p0[0], solid.p1[1] - solid.p0[1], solid.p1[2] - solid.p0[2]]) };
  return null;
}

type CatalogRun = { folder: string; meshes: Entry[]; large: string[] };
let catalogRuns: Promise<CatalogRun[]> | undefined;
const catalogMeshes = (): Promise<CatalogRun[]> => (catalogRuns ??= (async () => {
  const entries = (await assetPathsFromFiles()).filter((e) => vectors.catalog.includes(e.folder));
  expect(entries.map((e) => e.folder).sort()).toEqual([...vectors.catalog].sort());
  const runs: CatalogRun[] = [];
  for (const entry of entries) {
    const { asset } = await readStreamedAsset(entry);
    const document = await modelOfAsset(asset, { style: "realistic", poses: [asset.presentation.defaultPose], clips: [] });
    const meshes: Entry[] = [];
    const large: string[] = [];
    for (const scene of scenesOf(document)) {
      const scale = Number(/^s(\d+)-/u.exec(scene.id)![1]);
      const quality = qualityOf(asset, scale);
      const members = new Set(scene.nodes);
      for (const solid of document.solids) {
        if (!members.has(solid.node) || solid.tags?.includes("glyph") === true) continue;
        const { transform: _transform, repeat: _repeat, ...own } = solid as any;
        const geometry = tessellateSolid(own as Solid, quality);
        const round = aboutAxis(own, geometry);
        if (round === null || !(round.radiusM > 0)) continue;
        const name = `${scene.id}/${solid.id}`;
        meshes.push(entryOf(name, "revolved", round.radiusM, quality, scale, { ...geometry, positions: round.positions }));
        if (round.radiusM > featureOf(scale)) large.push(name);
      }
    }
    expect(large.length).toBeGreaterThan(0);
    runs.push({ folder: entry.folder, meshes, large });
  }
  return runs;
})());

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "quality-rule": {
      subject: () => {
        const projection: Record<string, unknown> = {};
        for (const { name, largestM } of vectors.assets) {
          const chords = vectors.scales.map((scale) => {
            const quality = qualityOf(assetOf(largestM), scale);
            expect(quality.chordM).toBeCloseTo(Math.min((largestM * Math.max(scale, rule.referenceScale)) / (rule.referenceScale * rule.largestPerChord), rule.chordPerFeature * featureOf(scale)), 12);
            expect(quality.chordM).toBeLessThanOrEqual(rule.chordPerFeature * featureOf(scale) * (1 + 1e-12));
            expect(quality.minSegments).toBe(rule.minSegments);
            expect(quality.maxSegments).toBe(rule.maxSegments[String(scale)]);
            expect(quality.round!.radiusM).toBeCloseTo(featureOf(scale), 12);
            expect(quality.round!.segments).toBe(rule.roundSegments);
            return quality.chordM;
          });
          expect([...chords].sort((a, b) => a - b)).toEqual(chords);
          const perScale: Record<string, unknown> = {};
          vectors.scales.forEach((scale, i) => {
            const quality = qualityOf(assetOf(largestM), scale);
            perScale[String(scale)] = { chordM: r9(chords[i]!), minSegments: quality.minSegments, maxSegments: quality.maxSegments, roundRadiusM: r9(quality.round!.radiusM), roundSegments: quality.round!.segments };
          });
          projection[name] = { scales: perScale, chordsNonDecreasing: true };
          const [reference, finest] = [qualityOf(assetOf(largestM)), qualityOf(assetOf(largestM), 50)];
          expect(reference.minSegments).toBeGreaterThanOrEqual(rule.roundSegments);
          expect(reference.maxSegments).toBeGreaterThanOrEqual(finest.maxSegments);
        }
        return { projection };
      },
    },
    "round-solids": {
      subject: () => {
        const all = roundMeshes();
        const projection: Record<string, unknown> = {};
        for (const [i, c] of cases.entries()) {
          const mesh = all[i]!;
          const expected = segmentsOf(mesh.chordM, c.radiusM, c.scale);
          expect(expected, c.name).toBeGreaterThanOrEqual(rule.minSegments);
          projection[c.name] = { segments: expected, triangles: mesh.indices.length / 3, meridiansEqualRule: true, atLeastRound: true, gapWithinLimit: true, gapPositive: true, gapBelowMinBound: true, normalSmooth: true, hardRim: c.kind === "cylinder" || c.kind === "loft" ? 2 * expected : 0 };
        }
        return { raw: rawOf({ meshes: all }), projection };
      },
    },
    "coarser-triangles": {
      subject: () => {
        const all = roundMeshes();
        const count = new Map(all.map((mesh) => [mesh.name, mesh.indices.length / 3]));
        const projection: Record<string, unknown> = {};
        for (const asset of vectors.assets) for (const radiusM of vectors.radiiM) for (const kind of vectors.kinds) {
          const counts = vectors.scales.map((scale) => count.get(`${asset.name}/1:${scale}/${kind}/${radiusM}`)!);
          for (let i = 1; i < counts.length; i += 1) expect(counts[i]!, `${asset.name} ${kind} ${radiusM} 1:${vectors.scales[i]}`).toBeLessThanOrEqual(counts[i - 1]!);
          projection[`${asset.name}/${kind}/${radiusM}`] = { trianglesNonIncreasing: true, counts };
        }
        return { raw: rawOf({ meshes: all, scales: vectors.scales }), projection };
      },
    },
    "marker-triangles": {
      subject: () => {
        const all = markerMeshes();
        const projection: Record<string, unknown> = {};
        for (const size of markerSizes) {
          const chords = markerScales.map((scale) => qualityOf(assetOf(size), scale).chordM);
          expect(chords, `${size} m chords`).toEqual([...chords].sort((a, b) => a - b));
          const perKind: Record<string, number[]> = {};
          for (const kind of vectors.kinds) {
            const counts = markerScales.map((scale) => tessellateSolid(solidOf(kind, markerRadius(scale)), qualityOf(assetOf(size), scale)).indices.length / 3);
            for (let i = 1; i < counts.length; i += 1) expect(counts[i]!, `${size} m ${kind} 1:${markerScales[i]} (${counts.join(" / ")})`).toBeLessThanOrEqual(counts[i - 1]!);
            perKind[kind] = counts;
          }
          const spheres = markerScales.map((scale) => {
            const quality = qualityOf(assetOf(size), scale);
            const n = segmentsOf(quality.chordM, markerRadius(scale), scale);
            const own = tessellateSolid(solidOf("sphere", markerRadius(scale)), quality).indices.length / 3;
            expect(own, `${size} m 1:${scale}`).toBe(new SphereGeometry(markerRadius(scale), n, Math.ceil(n / 2)).index!.count / 3);
            return own;
          });
          if (size >= 0.1) expect(Math.max(...spheres), `${size} m ${spheres.join(" / ")}`).toBe(spheres[0]);
          projection[String(size)] = { chordsNonDecreasing: true, trianglesNonIncreasing: Object.fromEntries(vectors.kinds.map((kind) => [kind, true])), sphereTriangles: spheres, markerKeepsFinest: size >= 0.1 ? true : null };
        }
        return { raw: rawOf({ meshes: all, markerScales, markerSizes }), projection };
      },
    },
    "catalog-meridians": {
      subject: async () => {
        const runs = await catalogMeshes();
        const projection: Record<string, unknown> = {};
        for (const run of runs) projection[run.folder] = Object.fromEntries(run.meshes.map((mesh) => [mesh.name, { segments: segmentsOf(mesh.chordM, mesh.radiusM, Number(/^s(\d+)-/u.exec(mesh.name)![1])), meridiansEqualRule: true, largeAtLeastRound: true }]));
        return { raw: rawOf({ runs }), projection };
      },
    },
  },
});
