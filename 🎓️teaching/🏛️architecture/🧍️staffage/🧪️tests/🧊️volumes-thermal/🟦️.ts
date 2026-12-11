/** 🧿️ Subject of the thermal area measures of the volumes (C21 refined, C29 seams, hidden regions, `sectionFaces` on `{ of }` references): the owned `exposedArea` and `measureVolumes` against hand values and the trimesh reference (🐍️.py).
 *
 * `inputsOf` states, for every measured case, the very triangles of the kernel and the area the owned code measures; `🧫️fixtures/🔣️.json` stores them with the area trimesh sampled from them, so that the oracle answers from the same triangles without running the kernel.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../🧊️volumes-rules/🟦️.ts — the rules these measures belong to */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { expect } from "bun:test";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { exposedArea, measureVolumes } from "../../🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { worldSolids, type World } from "../../🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { tessellateSolid } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Solid = { positions: number[]; indices: number[]; sections: number[][] };
type Region = { name: string; hidden: boolean; solids: Solid[] };
type Measured = { name: string; regions: Region[]; eps: number; owned: Record<string, number>; toleranceFraction: number };
type Stored = Measured & { digest: string; referenceM2: Record<string, number> };

const sample: Asset = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const quality = { chordM: 0.002, minSegments: 32, maxSegments: 64 };
const circle = (r: number, n: number): [number, number][] => Array.from({ length: n }, (_, i) => [r * Math.cos((2 * Math.PI * i) / n), r * Math.sin((2 * Math.PI * i) / n)]);
const kernel = (id: string, solid: Record<string, unknown>): World => {
  const g = tessellateSolid({ id, bone: "b", material: "m", role: "body", tone: 0.5, node: "b", ...solid } as never, quality);
  return { id, positions: Float64Array.from(g.positions), indices: Uint32Array.from(g.indices) };
};
const ringAndDisc = (ringSegments: number, discSegments: number, discRadius: number): World[] => [
  kernel("ring", { kind: "extrude", plane: "xy", profile: circle(0.31, ringSegments), holes: [circle(0.26, ringSegments).reverse()], from: -0.11, to: 0.11 }),
  kernel("disc", { kind: "extrude", plane: "xy", profile: circle(discRadius, discSegments), from: -0.05, to: 0.05 }),
];
const PROBE = 0.00015;
const SEAM = 0.0015;
const area = (worlds: readonly World[]): number => exposedArea(worlds, worlds, [], () => false, PROBE, SEAM);
const [R, r, H, h] = [0.31, 0.26, 0.11, 0.05];
const union = 2 * Math.PI * R * 2 * H + 2 * Math.PI * (R * R - r * r) + 2 * 2 * Math.PI * r * (H - h) + 2 * Math.PI * r * r;
const gapped = 2 * Math.PI * R * 2 * H + 2 * Math.PI * (R * R - r * r) + 2 * Math.PI * r * 2 * H + 2 * Math.PI * 0.255 * 2 * h + 2 * Math.PI * 0.255 * 0.255;
const SEAM_CASES = [[64, 64], [64, 48], [64, 32], [48, 64], [32, 64], [64, 40]] as const;

type Patch = (asset: any) => void;
const patched = (...edits: Patch[]): Asset => {
  const copy = structuredClone(sample) as any;
  for (const edit of edits) edit(copy);
  return copy as Asset;
};
const region = (asset: any, id: string): any => asset.thermal.regions.find((x: any) => x.id === id);
const outer = (asset: Asset, scale: 50 | 200 | 500, id: string): number => measureVolumes(asset, { scale, rules: ["volumes-thermal-coverage"] }).find((m) => m.name === `info:outerAreaM2:${id}`)!.value;
const axes = (w: World, faces: readonly string[]): number[][] => faces.map((f) => {
  const a = w.frame![f.slice(1) as "u" | "v" | "w"];
  const s = f[0] === "-" ? -1 : 1;
  return [s * a.x, s * a.y, s * a.z];
});
const nm = (value: number): number => Math.round(value * 1e9) / 1e9;
const rounded = (solid: Solid): Solid => ({ positions: solid.positions.map(nm), indices: solid.indices, sections: solid.sections.map((axis) => axis.map(nm)) });
const regionsOf = (asset: Asset, scale: 50, regions: readonly { id: string; hidden: boolean }[]): Region[] => {
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } });
  const worlds = new Map(worldSolids(asset, state.bones as never, scale, "thermal").map((w) => [w.id, w] as const));
  const thermal = (asset.volumes as any)[String(scale)].thermal as { id: string; region: string }[];
  return regions.map(({ id, hidden }) => ({ name: id, hidden, solids: thermal.filter((s) => s.region === id).map((s) => worlds.get(s.id)!).filter((w) => w.emitter !== true).map((w) => rounded({ positions: [...w.positions], indices: [...w.indices], sections: axes(w, w.sectionFaces ?? []) })) }));
};
const solidsOf = (worlds: readonly World[]): Solid[] => worlds.map((w) => rounded({ positions: [...w.positions], indices: [...w.indices], sections: [] }));

/** 📥️ The cases whose kernel triangles the oracle measures, with the area the owned code finds. */
export function inputsOf(): Measured[] {
  const plain = sample;
  const cut = patched((a) => void (a.volumes["50"].thermal.find((s: any) => s.id === "arm-l-arms").sectionFaces = ["-v", "+v"]));
  const hidden = patched((a) => void (region(a, "legs").hidden = { en: "inside", de: "innen" }));
  return [
    { name: "ring-disc-64-64", regions: [{ name: "union", hidden: false, solids: solidsOf(ringAndDisc(64, 64, 0.26)) }], eps: PROBE, owned: { union: area(ringAndDisc(64, 64, 0.26)) }, toleranceFraction: 0.015 },
    { name: "sample-visible", regions: regionsOf(plain, 50, [{ id: "torso", hidden: false }, { id: "arms", hidden: false }]), eps: 0.02 * 0.0075, owned: { torso: outer(plain, 50, "torso"), arms: outer(plain, 50, "arms") }, toleranceFraction: 0.03 },
    { name: "sample-arms-cut", regions: regionsOf(cut, 50, [{ id: "arms", hidden: false }]), eps: 0.02 * 0.0075, owned: { arms: outer(cut, 50, "arms") }, toleranceFraction: 0.03 },
    { name: "sample-legs-hidden", regions: regionsOf(hidden, 50, [{ id: "legs", hidden: true }]), eps: 0.02 * 0.0075, owned: { legs: outer(hidden, 50, "legs") }, toleranceFraction: 1e-6 },
  ];
}

const integers = (values: readonly number[]): number[] => values.map((value) => Math.round(value * 1e9));
/** 🔢️ The digest of the triangles of a case, over nanometre integers so that no number format enters it. */
export const digestOf = (measured: Pick<Measured, "regions" | "eps">): string =>
  createHash("sha256").update(JSON.stringify([Math.round(measured.eps * 1e9), measured.regions.map((entry) => [entry.name, entry.hidden, entry.solids.map((s) => [integers(s.positions), s.indices, s.sections.map(integers)])])])).digest("hex");

const stored = (): Stored[] => JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️.json", import.meta.url), "utf8")) as Stored[];
const round4 = (value: number): number => Math.round(value * 1e4) / 1e4;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "ring-disc-seam": {
      subject: () => ({
        projection: {
          tessellations: SEAM_CASES.map(([a, b]) => ({ ring: a, disc: b, withinHand: Math.abs(area(ringAndDisc(a, b, 0.26)) / union - 1) < 0.015 })),
          gap: { withinHand: Math.abs(area(ringAndDisc(64, 64, 0.255)) / gapped - 1) < 0.015 },
        },
      }),
    },
    "kernel-triangles-reference": {
      subject: () => {
        const live = inputsOf();
        return {
          projection: stored().map((entry) => {
            const now = live.find((candidate) => candidate.name === entry.name)!;
            return { name: entry.name, digest: digestOf(now), owned: Object.fromEntries(Object.entries(now.owned).map(([key, value]) => [key, round4(value)])), withinReference: Object.fromEntries(Object.entries(now.owned).map(([key, value]) => [key, Math.abs(value / entry.referenceM2[key]! - 1) < now.toleranceFraction])) };
          }),
        };
      },
    },
    "section-faces-not-inherited": {
      subject: () => {
        const plain = sample;
        const cut = patched((a) => void (a.volumes["50"].thermal.find((s: any) => s.id === "arm-l-arms").sectionFaces = ["-v", "+v"]));
        expect(outer(cut, 50, "arms")).toBeLessThan(outer(plain, 50, "arms") - 1e-4);
        const body = patched((a) => void (a.volumes["50"].body.find((s: any) => s.id === "arm-l").sectionFaces = ["-v", "+v"]));
        expect(outer(body, 50, "arms")).toBeCloseTo(outer(plain, 50, "arms"), 9);
        return { projection: { thermalCutShrinks: outer(cut, 50, "arms") < outer(plain, 50, "arms") - 1e-4, bodyCutInherited: Math.abs(outer(body, 50, "arms") - outer(plain, 50, "arms")) > 5e-10 } };
      },
    },
    "hidden-region-full-mesh": {
      subject: () => {
        const hidden = patched((a) => void (region(a, "legs").hidden = { en: "inside", de: "innen" }));
        expect(outer(hidden, 50, "legs")).toBeGreaterThanOrEqual(outer(sample, 50, "legs") - 1e-9);
        return { projection: { hiddenKeepsFullMesh: outer(hidden, 50, "legs") >= outer(sample, 50, "legs") - 1e-9 } };
      },
    },
    "small-region-coarse-total": {
      subject: () => {
        const small = patched((a) => void (region(a, "feet").areaM2 = 0.01));
        const measures = measureVolumes(small, { scale: 500, rules: ["volumes-thermal-coverage"] });
        const get = (name: string): number => measures.find((m) => m.name === name)!.value;
        const ids = sample.thermal.regions.map((x) => x.id).filter((id) => measures.some((m) => m.name === `info:outerAreaM2:${id}`));
        expect(ids).toContain("feet");
        const declared = (id: string): number => (id === "feet" ? 0.01 : region(small, id).areaM2);
        const [others, all] = [ids.filter((id) => id !== "feet"), ids];
        const sum = (list: string[], f: (id: string) => number): number => list.reduce((s, id) => s + f(id), 0);
        const kept = Math.abs(sum(others, (id) => get(`info:outerAreaM2:${id}`)) / sum(others, declared) - 1);
        const old = Math.abs(sum(all, (id) => get(`info:outerAreaM2:${id}`)) / sum(all, declared) - 1);
        expect(get("areaDeviationTotal")).toBeCloseTo(kept, 9);
        expect(Math.abs(kept - old)).toBeGreaterThan(1e-4);
        return { projection: { tinyRegionListed: ids.includes("feet"), totalLeavesTinyRegionOut: Math.abs(get("areaDeviationTotal") - kept) < 5e-10, leavingItOutMatters: Math.abs(kept - old) > 1e-4 } };
      },
    },
  },
});
