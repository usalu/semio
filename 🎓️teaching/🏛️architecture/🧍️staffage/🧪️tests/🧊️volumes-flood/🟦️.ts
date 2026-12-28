/** 🌊️ The flood from outside of the thermal outer area (C31) and the contents of closed and glazed cavities (E3) against hand values and an independent voxel flood.
 *
 * THE REFERENCES are the hand-computed areas of `🧫️fixtures/🧊️volumes-flood` and trimesh with scipy in `🐍️.py`, fed with the very triangles of the kernel that the subject hands over as raw bytes.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🔨️modules/🗂️catalog/🧊️volumes/🌊️flood/🟦️.ts — the flood
 * @see ../🧊️volumes-thermal/🟦️.ts — the other area measures of the rule
 * @see https://trimesh.org/trimesh.voxel.html */
import { expect } from "vitest";
import { Box3, Ray, Vector3 } from "three";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { checkVolumes, measureVolumes } from "../../🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { FLOOD_LIMITS, floodOutside } from "../../🔨️modules/🗂️catalog/🧊️volumes/🌊️flood/🟦️.ts";
import { COVER_FEATURES, FLOOD_FEATURES, exposedArea, exposedShares, outerOfShares, outsideOf, seenFromOutside } from "../../🔨️modules/🗂️catalog/🧊️volumes/🧮️measures/🟦️.ts";
import { worldSolids, type World } from "../../🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { tessellateSolid } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Solid = { region: string; kind: "tube"; outerRadiusM: number; innerRadiusM: number; segments: number; from: number; to: number } | { region: string; kind: "box"; min: number[]; max: number[] };
type Case = { name: string; hand: string; solids: Solid[]; target: string; areaM2: number; unfloodedM2?: number; transparent?: string[]; seenM2?: number; opaqueSeenM2?: number };
type Vectors = { featureM: number; cellM: number; probeM: number; seamM: number; coverM: number; toleranceFraction: number; toleranceM2: number; cases: Case[]; sample: { scale: 50; region: string; remove: string; rod: { id: string }; tube: { id: string }; caps: { id: string }[]; open: string; openGainM2: number; toleranceFraction: number; unresolvedPassageM: number; resolvedPassageM: number }; poses: { scale: 50; pose: { id: string; bone: string; angleDeg: number }; insert: { region: string; areaM2: number }; casing: { region: string; areaM2: number }; solids: (Record<string, unknown> & { region: string })[] } };

const vectors = fixture<Vectors>("🧊️volumes-flood");
const sample: Asset = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const quality = { chordM: 0.002, minSegments: 32, maxSegments: 64 };
const circle = (r: number, n: number): [number, number][] => Array.from({ length: n }, (_, i) => [r * Math.cos((2 * Math.PI * i) / n), r * Math.sin((2 * Math.PI * i) / n)]);
const kernel = (id: string, solid: Record<string, unknown>): World => {
  const g = tessellateSolid({ id, bone: "b", material: "m", role: "body", tone: 0.5, node: "b", ...solid } as never, quality);
  return { id, positions: Float64Array.from(g.positions), indices: Uint32Array.from(g.indices) };
};
const worldOf = (solid: Solid, k: number): World =>
  solid.kind === "tube"
    ? kernel(`${solid.region}-${k}`, { kind: "extrude", plane: "xy", profile: circle(solid.outerRadiusM, solid.segments), ...(solid.innerRadiusM > 0 ? { holes: [circle(solid.innerRadiusM, solid.segments).reverse()] } : {}), from: solid.from, to: solid.to })
    : kernel(`${solid.region}-${k}`, { kind: "extrude", plane: "xy", profile: [[solid.min[0], solid.min[1]], [solid.max[0], solid.min[1]], [solid.max[0], solid.max[1]], [solid.min[0], solid.max[1]]], from: solid.min[2], to: solid.max[2] });
const built = (c: Case): { worlds: World[]; own: World[] } => {
  const worlds = c.solids.map(worldOf);
  return { worlds, own: worlds.filter((_, k) => c.solids[k]!.region === c.target) };
};
const flooded = (c: Case): number => {
  const { worlds, own } = built(c);
  const outside = outsideOf(worlds, vectors.featureM, vectors.probeM);
  expect(outside.cellM).toBeCloseTo(vectors.cellM, 12);
  return outerOfShares(exposedShares(own, own, [], () => false, vectors.probeM, vectors.seamM, (base, normal) => outside.reach(base, normal, (solid) => own.includes(solid))));
};
const seen = (c: Case, transparent: readonly string[]): number => {
  const { worlds, own } = built(c);
  const clear = new Set(worlds.filter((_, k) => transparent.includes(c.solids[k]!.region)));
  return exposedArea(own, own, [], () => false, vectors.probeM, vectors.seamM, seenFromOutside(worlds, (solid) => clear.has(solid), vectors.featureM, vectors.probeM));
};
const unflooded = (c: Case): number => {
  const { own } = built(c);
  return exposedArea(own, own, [], () => false, vectors.probeM, vectors.seamM);
};
const within = (value: number, hand: number): boolean => Math.abs(value - hand) <= Math.max(vectors.toleranceFraction * hand, vectors.toleranceM2);
const nm = (metres: number): number => Math.round(metres * 1e9);
const rawOf = (document: unknown): Uint8Array => new TextEncoder().encode(JSON.stringify(document));
const named = (names: readonly string[]): Case[] => names.map((name) => vectors.cases.find((c) => c.name === name)!);

const CLOSED = ["a tube capped at both ends", "an open tube", "a tube capped at one end", "a casing of six panels", "a casing with a slot of 20 mm", "a casing with a slit of 1 mm"];
const COVERS = ["a tube closed by caps of another region", "the caps that close a tube of another region", "a block on a slab of another region", "a block 1 mm above a slab of another region", "a casing around a core of another region"];
const THROUGH = ["a casing with a bar of another region reaching in over its floor"];
const GLAZED = vectors.cases.map((c) => c.name).filter((name) => ![...CLOSED, ...COVERS, ...THROUGH].includes(name));

function judged(c: Case): Record<string, unknown> {
  const area = flooded(c);
  expect(within(area, c.areaM2), `${c.name}: ${area} against ${c.areaM2} (${c.hand})`).toBe(true);
  const row: Record<string, unknown> = { name: c.name, area: within(area, c.areaM2) };
  if (c.unfloodedM2 !== undefined) {
    const without = unflooded(c);
    expect(within(without, c.unfloodedM2), `${c.name} without the flood: ${without} against ${c.unfloodedM2}`).toBe(true);
    if (c.unfloodedM2 !== c.areaM2) expect(within(c.unfloodedM2, c.areaM2)).toBe(false);
    row.unflooded = within(without, c.unfloodedM2);
    row.floodChangesArea = !within(c.unfloodedM2, c.areaM2);
  }
  if (c.seenM2 !== undefined) {
    const through = seen(c, c.transparent ?? []);
    expect(within(through, c.seenM2), `${c.name}: seen ${through} against ${c.seenM2}`).toBe(true);
    row.seen = within(through, c.seenM2);
    if (c.opaqueSeenM2 !== undefined) {
      const opaque = seen(c, []);
      expect(within(opaque, c.opaqueSeenM2), `${c.name}: seen with the glazing opaque`).toBe(true);
      row.opaqueSeen = within(opaque, c.opaqueSeenM2);
    }
  }
  return row;
}

const s = vectors.sample;
const variant = (solids: readonly unknown[]): Asset => {
  const copy = structuredClone(sample) as any;
  const list = copy.volumes[String(s.scale)].thermal as { id: string }[];
  list.splice(list.findIndex((x) => x.id === s.remove), 1, ...(solids as { id: string }[]));
  return copy as Asset;
};
const measured = (asset: Asset, operation = {}) => measureVolumes(asset, { scale: s.scale, rules: ["volumes-thermal-coverage"] }, operation);
const outer = (asset: Asset): number => measured(asset).find((m) => m.name === `info:outerAreaM2:${s.region}`)!.value;
const arms = () => {
  const closed = variant([s.tube, ...s.caps]);
  return { rod: variant([s.rod]), closed, open: variant([s.tube, ...s.caps.filter((cap) => cap.id !== s.open)]) };
};

const p = vectors.poses;
const inserted = (poses: readonly string[]): Asset => {
  const copy = structuredClone(sample) as any;
  const like = copy.thermal.regions[0];
  for (const region of [p.casing, p.insert]) copy.thermal.regions.push({ ...like, id: region.region, areaM2: region.areaM2 });
  copy.poses = copy.poses.filter((pose: { id: string }) => pose.id === copy.presentation.defaultPose);
  copy.poses.push(...poses.map((id) => ({ ...copy.poses[0], id, bones: { [p.pose.bone]: { angleDeg: p.pose.angleDeg } } })));
  copy.volumes[String(p.scale)].thermal = p.solids;
  return copy as Asset;
};
const cavityReported = (asset: Asset): boolean => checkVolumes(asset, { scale: p.scale, rules: ["volumes-thermal-coverage"] }, {}).some((finding) => finding.message.en.includes(`"${p.insert.region}"`) && finding.message.en.includes("closed cavity"));
const posedSolids = (asset: Asset, pose: string) => {
  const bones = evaluate(asset, { kind: "pose", pose }).bones;
  const body = worldSolids(asset, bones, p.scale, "body");
  return worldSolids(asset, bones, p.scale, "thermal", body).map((w) => ({ region: p.solids.find((solid) => solid.id === w.id)!.region, positions: [...w.positions], indices: [...w.indices] }));
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "closed-cavities": { subject: () => ({ projection: named(CLOSED).map(judged) }) },
    "other-region-covers": { subject: () => ({ projection: named(COVERS).map(judged) }) },
    "passes-through-shell": { subject: () => ({ projection: named(THROUGH).map(judged) }) },
    "glazed-cavities": { subject: () => ({ projection: named(GLAZED).map(judged) }) },
    "independent-flood": {
      subject: () => {
        const cases = vectors.cases.map((c) => {
          const { worlds } = built(c);
          return { name: c.name, target: c.target, transparent: c.transparent ?? [], solids: worlds.map((w, k) => ({ region: c.solids[k]!.region, positions: [...w.positions], indices: [...w.indices] })), ownedAreaM2: flooded(c) };
        });
        return {
          raw: rawOf({ pitch: vectors.cellM, eps: vectors.probeM, cover: vectors.coverM, seam: vectors.seamM, cases }),
          projection: vectors.cases.map((c) => ({ name: c.name, oracleAreaWithinHand: true, ownedAgreesWithOracle: true, ...(c.seenM2 === undefined ? {} : { oracleSeenWithinHand: true }) })),
        };
      },
    },
    "open-in-another-pose": {
      subject: () => {
        const home = sample.presentation.defaultPose;
        const open = inserted([p.pose.id]);
        return {
          raw: rawOf({ pitch: vectors.cellM, eps: vectors.probeM, target: p.insert.region, poses: [home, p.pose.id].map((id) => ({ id, solids: posedSolids(open, id) })) }),
          projection: { reportedWithoutThePose: cavityReported(inserted([])), reportedWithThePose: cavityReported(open) },
        };
      },
    },
    "hollow-arm": {
      subject: () => {
        const { rod, closed, open } = arms();
        const likeRod = Math.abs(outer(closed) / outer(rod) - 1) < s.toleranceFraction;
        expect(Math.abs(outer(closed) / outer(rod) - 1)).toBeLessThan(s.toleranceFraction);
        const grows = Math.abs((outer(open) - outer(closed)) / s.openGainM2 - 1) < 3 * s.toleranceFraction;
        expect(Math.abs((outer(open) - outer(closed)) / s.openGainM2 - 1)).toBeLessThan(3 * s.toleranceFraction);
        const cell = measured(closed).find((m) => m.name === "info:floodCellM")!.value;
        expect(cell).toBeCloseTo(vectors.cellM, 12);
        const controller = new AbortController();
        controller.abort();
        let stops = false;
        try {
          measured(closed, { signal: controller.signal });
        } catch {
          stops = true;
        }
        expect(stops).toBe(true);
        return { projection: { closedLikeSolidRod: likeRod, openGrowsByTheBore: grows, floodCellNm: nm(cell), abortedStops: stops } };
      },
    },
    "flood-budget": {
      subject: () => {
        expect(FLOOD_FEATURES * vectors.featureM).toBeCloseTo(vectors.cellM, 12);
        expect(COVER_FEATURES * vectors.featureM).toBeCloseTo(vectors.coverM, 12);
        const { worlds } = built(vectors.cases.find((x) => x.name === "a casing of six panels")!);
        const coarse = floodOutside(worlds, vectors.cellM, () => {}, { fineBlocks: 2000, coarseBlocks: FLOOD_LIMITS.coarseBlocks });
        expect(coarse.cellM).toBeGreaterThan(vectors.cellM);
        const reaches = [coarse.reaches([0, 0, 0.12], [0, 0, 1]), coarse.reaches([0, 0, 0.0899], [0, 0, -1]), coarse.reaches([0, 0, 0], [0, 0, 1])];
        expect(reaches).toEqual([true, false, false]);
        const firstHit = [coarse.firstHit([0, 0, 0], [0, 0, 0.2]), coarse.firstHit([0, 0, 0], [0, 0, 0.05])];
        expect(firstHit).toEqual([1, -1]);
        let stops = false;
        try {
          floodOutside(built(vectors.cases[0]!).worlds, vectors.cellM, () => { throw new Error("cancelled"); });
        } catch (error) {
          stops = (error as Error).message === "cancelled";
        }
        expect(stops).toBe(true);
        return { projection: { cellNm: nm(FLOOD_FEATURES * vectors.featureM), coverNm: nm(COVER_FEATURES * vectors.featureM), budgetRaisesCell: coarse.cellM > vectors.cellM, reaches, firstHit, tickStops: stops } };
      },
    },
    "narrow-lid": {
      subject: () => {
        const box = (min: number[], max: number[]): Solid => ({ kind: "box", region: "casing", min, max });
        const walls = [box([-.15, -.15, 0], [.15, .15, .006]), box([-.15, -.15, 0], [-.144, .15, .3]), box([.144, -.15, 0], [.15, .15, .3]), box([-.15, -.15, 0], [.15, -.144, .3]), box([-.15, .144, 0], [.15, .15, .3])];
        return {
          projection: [.014, 0].map((width) => {
            const solids = [...walls, box([-.15, -.15, .294], [-width / 2, .15, .3]), box([width / 2, -.15, .294], [.15, .15, .3])];
            const ray = new Ray(new Vector3(0, 0, .007), new Vector3(0, 0, 1));
            const blocked = solids.some((x) => x.kind === "box" && ray.intersectsBox(new Box3(new Vector3().fromArray(x.min), new Vector3().fromArray(x.max))));
            expect(blocked).toBe(width === 0);
            const worlds = solids.map(worldOf);
            const reach = seenFromOutside(worlds, () => false, .075, .0015, undefined, .014);
            expect(reach([0, 0, .006], [0, 0, 1]) === "air").toBe(!blocked);
            const flood = outsideOf(worlds, .075, .0015, undefined, .014).reach([0, 0, .006], [0, 0, 1], () => true) === "air";
            expect(flood).toBe(!blocked);
            return { slitUm: Math.round(width * 1e6), blocked, seenAir: reach([0, 0, .006], [0, 0, 1]) === "air", floodAir: flood };
          }),
        };
      },
    },
    "air-passage": {
      subject: () => {
        const { closed } = arms();
        const narrow = { ...closed, thermal: { ...closed.thermal, minimumAirPassageM: s.unresolvedPassageM } } as Asset;
        const cell = measured(narrow).find((m) => m.name === "airPassageCellM")!;
        expect(cell.limit).toBeCloseTo(s.unresolvedPassageM / 3, 9);
        expect(cell.value).toBeGreaterThan(cell.limit);
        expect(cell.ok).toBe(false);
        const wide = { ...closed, thermal: { ...closed.thermal, minimumAirPassageM: s.resolvedPassageM } } as Asset;
        const kept = measured(wide).find((m) => m.name === "airPassageCellM")!;
        expect(kept.value).toBeCloseTo(s.resolvedPassageM / 3, 9);
        expect(kept.ok).toBe(true);
        return { projection: { unresolved: { limitNm: nm(cell.limit), cellAboveLimit: cell.value > cell.limit, ok: cell.ok }, resolved: { cellNm: nm(kept.value), ok: kept.ok } } };
      },
    },
  },
});
