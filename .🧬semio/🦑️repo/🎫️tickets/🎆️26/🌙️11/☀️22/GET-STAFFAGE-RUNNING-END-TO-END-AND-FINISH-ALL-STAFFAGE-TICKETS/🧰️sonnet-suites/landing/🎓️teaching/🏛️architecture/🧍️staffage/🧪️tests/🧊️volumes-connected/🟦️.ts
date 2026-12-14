/** 🔗️ `volumes-connected` and the per-scale, sheet-aware `volumes-feature`: the exact distance between triangles, the groups of touching parts, the load paths of a structure, the rule on the sample figure and the judgement and the declaration of thin sheets, against hand values and an independent contact graph.
 *
 * A member solid that spans several bones (`members`) is measured here too: the distance of a bone from the solid that names it, the relation of the named bones in the rig and the three rules on the sample figure.
 *
 * THE REFERENCES are the hand-derived distances, groups and gaps of `🧫️fixtures/🧊️volumes-connected` and trimesh (closest points, containment, rays) with scipy (connected components) and numpy in `🐍️.py`, fed with the same triangles that the subject hands over as raw bytes.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🔨️modules/🗂️catalog/🧊️volumes/🔗️connected/🟦️.ts — the contact measure
 * @see ../🧊️volumes-rules/🟦️.ts — the other rules
 * @see https://trimesh.org/trimesh.proximity.html */
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, ScaleDenominator } from "../../🧬️schema/🟦️.ts";
import { VOLUME_LIMITS, checkVolumes, connectedRule, featureOf, looseGroups, measureVolumes, partsOf, touchingGroups, triangleDistance2, type Loose, type Part } from "../../🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { collector, featureRule, isSheet, spanGap } from "../../🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { insideAny } from "../../🔨️modules/🗂️catalog/🧊️volumes/🧮️measures/🟦️.ts";
import { Mask, SMALL_OBJECT_CELLS, comparisonCell, type World } from "../../🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Cuboid = { id: string; part?: "member" | "joint" | "support" | "mass"; centre?: number[]; size: number[]; turnZDeg?: number; copies?: number[][] };
type Expected = { reason: Loose["reason"]; ids: string[]; parts: number; gapM: number; nearest?: string };
type Vectors = {
  featureM: number; toleranceM: number; apartM: number; capM: number; limits: Record<string, number>; distanceToleranceM: number; oracleSpacingM: number; oracleToleranceM: number;
  triangles: { name: string; hand: string; a: number[][]; b: number[][]; distanceM: number }[];
  cases: { name: string; hand: string; solids: Cuboid[]; groups: string[][]; loose: Expected[] }[];
  structures: { name: string; hand: string; solids: Cuboid[]; groups: number; loose: Expected[]; en?: string[]; de?: string[]; absent?: string[] }[];
  spans: { gapToleranceM: number; rod: Cuboid; segments: { name: string; hand: string; from: [number, number, number]; to: [number, number, number]; gapM: number }[]; cases: { name: string; hand: string; scale: ScaleDenominator; operations: Operation[]; coverage: number; feature: number; slender: number; gaps?: Record<string, number>; en: string[]; de: string[] }[] };
  sheets: { limitM: number; cases: { name: string; solid: Record<string, unknown>; gaugeM?: number; sheet: boolean }[]; declarations: { cases: { name: string; scale: ScaleDenominator; solid: Record<string, unknown>; bound?: { region: string; layer: string }; thin: number; hint: boolean; declaration: number; both: number; ratio?: number }[] } };
};

const vectors = fixture<Vectors>("🧊️volumes-connected");
const sample: Asset = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const SCALES: readonly ScaleDenominator[] = [50, 100, 200, 500];
const QUADS = [[0, 2, 6, 4], [1, 5, 7, 3], [0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6]];

function worldOf(solid: Cuboid): World {
  const centres = solid.copies ?? [solid.centre!];
  const [c, s] = [Math.cos(((solid.turnZDeg ?? 0) * Math.PI) / 180), Math.sin(((solid.turnZDeg ?? 0) * Math.PI) / 180)];
  const positions: number[] = [];
  const indices: number[] = [];
  centres.forEach((centre, copy) => {
    for (let k = 0; k < 8; k++) {
      const [x, y, z] = [((k & 4 ? 1 : -1) * solid.size[0]!) / 2, ((k & 2 ? 1 : -1) * solid.size[1]!) / 2, ((k & 1 ? 1 : -1) * solid.size[2]!) / 2];
      positions.push(centre[0]! + c * x - s * y, centre[1]! + s * x + c * y, centre[2]! + z);
    }
    for (const [p, q, r, t] of QUADS) indices.push(copy * 8 + p!, copy * 8 + q!, copy * 8 + r!, copy * 8 + p!, copy * 8 + r!, copy * 8 + t!);
  });
  return { id: solid.id, positions: Float64Array.from(positions), indices: Uint32Array.from(indices) };
}

const built = (solids: readonly Cuboid[]): readonly Part[] => partsOf(solids.map(worldOf), solids.map((solid) => solid.copies?.length ?? 1));
const options = (solids: readonly Cuboid[], structure: boolean) => ({ toleranceM: vectors.toleranceM, apartM: vectors.apartM, capM: vectors.capM, rests: (part: Part) => part.min[1] <= vectors.toleranceM, structure, kind: (part: Part) => { const kind = solids.find((solid) => solid.id === part.id)?.part; return kind === "mass" || kind === "support" ? kind : undefined; } });
const partition = (parts: readonly Part[], group: ArrayLike<number>): string[] => {
  const sets = new Map<number, number[]>();
  parts.forEach((_, i) => sets.set(group[i]!, [...(sets.get(group[i]!) ?? []), i]));
  return [...sets.values()].map((set) => set.join(",")).sort();
};
function expectLoose(found: readonly Loose[], expected: readonly Expected[], name: string): void {
  expect(found.map((x) => [x.reason, x.ids, x.parts, x.nearest]), name).toEqual(expected.map((x) => [x.reason, x.ids, x.parts, x.nearest]));
  found.forEach((x, k) => expect(Math.abs(x.gapM - expected[k]!.gapM), `${name}: gap ${x.gapM} against ${expected[k]!.gapM}`).toBeLessThanOrEqual(vectors.distanceToleranceM));
}

type Operation = { op: "replace" | "add" | "remove"; path: string; value?: unknown };
function patch(document: unknown, operations: readonly Operation[]): Asset {
  const root = structuredClone(document) as any;
  for (const { op, path, value } of operations) {
    const segments = path.split("/").slice(1);
    let node = root;
    const at = (n: any, s: string) => (Array.isArray(n) ? (s.startsWith("id=") ? n.findIndex((i: any) => i.id === s.slice(3)) : Number(s)) : s);
    for (const segment of segments.slice(0, -1)) node = node[at(node, segment)];
    const key = at(node, segments[segments.length - 1]!);
    if (op === "remove") Array.isArray(node) ? node.splice(key as number, 1) : delete node[key];
    else if (op === "add" && Array.isArray(node)) node.push(structuredClone(value));
    else node[key] = structuredClone(value);
  }
  return root as Asset;
}

const nm = (metres: number): number => Math.round(metres * 1e9);
const um = (metres: number): number => Math.round(metres * 1e6);
const rawOf = (document: unknown): Uint8Array => new TextEncoder().encode(JSON.stringify(document));
const MASS_CASES: readonly string[] = ["a bracket beside a mass marker that reaches nothing", "a post on the ground beside a mass marker"];
const firstBody = (scale: ScaleDenominator): { bone: string; material: string } => (sample.volumes![`${scale}`] as unknown as { body: { bone: string; material: string }[] }).body[0]!;
const hasMass = (solids: readonly Cuboid[]): ((part: Part) => boolean) => (part) => solids.find((solid) => solid.id === part.id)?.part === "mass";

const looseRows = (found: readonly Loose[], expected: readonly Expected[]) => found.map((x, k) => ({ reason: x.reason, ids: x.ids, parts: x.parts, ...(x.nearest === undefined ? {} : { nearest: x.nearest }), gapAgrees: Math.abs(x.gapM - expected[k]!.gapM) <= vectors.distanceToleranceM }));

function judgedStructure(c: Vectors["structures"][number]) {
  const result = looseGroups(built(c.solids), options(c.solids, true));
  expect(result.groups, c.name).toBe(c.groups);
  expectLoose(result.loose, c.loose, c.name);
  const row: Record<string, unknown> = { name: c.name, groups: result.groups, loose: looseRows(result.loose, c.loose) };
  if (c.en === undefined && c.absent === undefined) return row;
  const found = collector("volumes-connected");
  connectedRule(found, 50, "structure", built(c.solids), vectors.featureM, [], new Map(c.solids.map((solid) => [solid.id, solid.part ?? "member"] as const)));
  expect(found.findings.map((f) => f.data?.reason)).toEqual([...new Set(c.loose.map((x) => x.reason))]);
  const [english, german] = [found.findings.map((f) => f.message.en).join("\n"), found.findings.map((f) => f.message.de).join("\n")];
  for (const fragment of c.en ?? []) expect(english).toContain(fragment);
  for (const fragment of c.de ?? []) expect(german).toContain(fragment);
  for (const fragment of c.absent ?? []) expect(english + german).not.toContain(fragment);
  row.wording = { reasons: found.findings.map((f) => f.data?.reason), en: (c.en ?? []).map((f) => english.includes(f)), de: (c.de ?? []).map((f) => german.includes(f)), absent: (c.absent ?? []).map((f) => !(english + german).includes(f)) };
  return row;
}

function judgedGroups(c: Vectors["cases"][number]) {
  const parts = built(c.solids);
  const found = touchingGroups(parts, vectors.toleranceM);
  const ids = new Map<number, string[]>();
  parts.forEach((part, i) => ids.set(found.group[i]!, [...(ids.get(found.group[i]!) ?? []), part.id]));
  const groups = [...ids.entries()].sort((p, q) => p[0] - q[0]).map(([, list]) => list);
  expect(groups, c.hand).toEqual(c.groups);
  const loose = looseGroups(parts, options(c.solids, false)).loose;
  expectLoose(loose, c.loose, c.name);
  const signature = (solids: readonly Cuboid[]) => looseGroups(built(solids), options(solids, false)).loose.map((x) => [x.reason, [...x.ids].sort(), x.gapM.toFixed(9)]);
  const reversed = [...c.solids].reverse();
  expect(signature(reversed), c.name).toEqual(signature(c.solids));
  const sets = (solids: readonly Cuboid[]) => { const p = built(solids); const g = touchingGroups(p, vectors.toleranceM).group; return partition(p, g).map((set) => set.split(",").map((i) => p[Number(i)]!.id).sort().join("|")).sort(); };
  return { name: c.name, groups, loose: looseRows(loose, c.loose), orderIndependent: JSON.stringify(sets(reversed)) === JSON.stringify(sets(c.solids)) };
}

const rule = { rules: ["volumes-connected"] as const };
const lifted = (): Asset => patch(sample, [{ op: "replace", path: "/volumes/500/body/id=head/transform/translation", value: [1.103, 0, 0] }]);

function iouAt(raster: { rectangles: { a: number[]; b: number[] } }, cell: number): number {
  const { a, b } = raster.rectangles;
  const ring = (r: readonly number[]) => [[{ x: r[0]!, y: r[1]! }, { x: r[2]!, y: r[1]! }, { x: r[2]!, y: r[3]! }, { x: r[0]!, y: r[3]! }]];
  const box = { minX: a[0]! - 2 * cell, minY: a[1]! - 2 * cell, maxX: a[2]! + 2 * cell, maxY: a[3]! + 2 * cell };
  const [first, second] = [new Mask(box, cell), new Mask(box, cell)];
  first.fill(ring(a), true);
  second.fill(ring(b), true);
  let [both, either] = [0, 0];
  for (let k = 0; k < first.cells.length; k++) {
    both += first.cells[k]! & second.cells[k]!;
    either += first.cells[k]! | second.cells[k]!;
  }
  return both / either;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "limits-of-the-rule": {
      subject: () => {
        for (const [name, value] of Object.entries(vectors.limits)) expect((VOLUME_LIMITS as Record<string, unknown>)[name], name).toBe(value);
        expect(VOLUME_LIMITS.connectedToleranceFeatures * featureOf(50)).toBeCloseTo(vectors.toleranceM, 12);
        expect(VOLUME_LIMITS.connectedApartFeatures * featureOf(50)).toBeCloseTo(vectors.apartM, 12);
        expect(VOLUME_LIMITS.connectedGapCapFeatures * featureOf(50)).toBeCloseTo(vectors.capM, 12);
        expect([VOLUME_LIMITS.memberSpanFeatures, VOLUME_LIMITS.memberSpanSamples]).toEqual([vectors.limits.memberSpanFeatures, vectors.limits.memberSpanSamples]);
        return { projection: { limits: Object.fromEntries(Object.keys(vectors.limits).map((name) => [name, (VOLUME_LIMITS as Readonly<Record<string, unknown>>)[name]])), featureNm: nm(featureOf(50)), toleranceNm: nm(VOLUME_LIMITS.connectedToleranceFeatures * featureOf(50)), apartNm: nm(VOLUME_LIMITS.connectedApartFeatures * featureOf(50)), capNm: nm(VOLUME_LIMITS.connectedGapCapFeatures * featureOf(50)) } };
      },
    },
    "triangle-distance": {
      subject: () => ({
        projection: vectors.triangles.map(({ name, a, b, distanceM, hand }) => {
          const [forward, backward] = [Math.sqrt(triangleDistance2(a.flat(), b.flat())), Math.sqrt(triangleDistance2(b.flat(), a.flat()))];
          expect(Math.abs(forward - distanceM), hand).toBeLessThanOrEqual(vectors.distanceToleranceM);
          expect(Math.abs(backward - distanceM), hand).toBeLessThanOrEqual(vectors.distanceToleranceM);
          return { name, distanceNm: nm(forward), reversedNm: nm(backward) };
        }),
      }),
    },
    "touching-groups": { subject: () => ({ projection: vectors.cases.map(judgedGroups) }) },
    "load-paths": { subject: () => ({ projection: vectors.structures.filter((c) => !MASS_CASES.includes(c.name)).map(judgedStructure) }) },
    "contact-graph": {
      subject: () => {
        const all = [...vectors.cases, ...vectors.structures];
        const rod = worldOf(vectors.spans.rod);
        const cases = all.map((c) => {
          const parts = built(c.solids);
          const owned = touchingGroups(parts, vectors.toleranceM);
          const structure = "groups" in c && typeof c.groups === "number";
          const judged = looseGroups(parts, options(c.solids, structure));
          const loose = owned.count === 1 ? [] : judged.loose.map((x) => {
            const group = Array.from({ length: owned.count }, (_, g) => g).find((g) => {
              const own = parts.filter((_, i) => owned.group[i] === g);
              return own.length === x.parts && [...new Set(own.map((part) => part.id))].join() === x.ids.join();
            })!;
            return { members: parts.flatMap((_, i) => (owned.group[i] === group ? [i] : [])), gapM: x.gapM };
          });
          return { name: c.name, structure, mass: parts.map(hasMass(structure ? (c.solids as readonly Cuboid[]) : [])), parts: parts.map((part) => ({ positions: [...part.positions], indices: [...part.indices] })), partition: partition(parts, owned.group), count: owned.count, loose };
        });
        const ownedSpans = Object.fromEntries(vectors.spans.segments.map(({ name, from, to }) => [name, spanGap(rod, from, to, (point) => insideAny([rod], point))]));
        const spans = { mesh: { positions: [...rod.positions], indices: [...rod.indices] }, samples: VOLUME_LIMITS.memberSpanSamples, segments: vectors.spans.segments.map(({ name, from, to }) => ({ name, from, to })) };
        return {
          raw: rawOf({ tolerance: vectors.toleranceM, cap: vectors.capM, spacing: vectors.oracleSpacingM, oracleTolerance: vectors.oracleToleranceM, cases, spans, ownedSpans }),
          projection: { cases: Object.fromEntries(cases.map((c) => [c.name, { groups: c.count, samePartition: true, gapsAgree: true }])), spans: Object.fromEntries(vectors.spans.segments.map(({ name }) => [name, true])) },
        };
      },
    },
    "sample-figure": {
      subject: () => {
        const clean = checkVolumes(sample, rule);
        expect(clean).toEqual([]);
        const scales = SCALES.map((scale) => {
          const measured = measureVolumes(sample, { scale, ...rule });
          const groups = measured.filter((m) => m.name === "info:groups").map((m) => [m.list, m.value]);
          expect(groups).toEqual([["body", 1], ["structure", 1]]);
          const loose = measured.filter((m) => m.name.startsWith("looseGroups:")).every((m) => m.value === 0 && m.limit === 0 && m.ok);
          expect(loose).toBe(true);
          return { scale, groups, looseGroupsZero: loose };
        });
        const head = checkVolumes(lifted(), { scale: 500, ...rule });
        expect(head.map((f) => [f.rule, f.scale, f.list, f.data?.reason, f.data?.solids])).toEqual([["volumes-connected", 500, "body", "floating", ["head"]]]);
        expect(head[0]!.message.en).toContain('"head" at least 450.0 mm');
        expect(head[0]!.message.de).toContain('"head" mindestens 450.0 mm');
        expect(head[0]!.measurements.map((m) => [m.name, m.value, m.limit, m.ok])).toEqual([["looseGroups:floating", 1, 0, false]]);
        const coarser = checkVolumes(lifted(), { scale: 200, ...rule });
        expect(coarser).toEqual([]);
        const shoe = checkVolumes(patch(sample, [{ op: "replace", path: "/volumes/500/body/id=shoe-l/transform/translation", value: [0.075, -0.0725, 0.39] }]), { scale: 500, ...rule });
        expect(shoe.map((f) => [f.list, f.data?.reason, f.data?.solids])).toEqual([["body", "detached", ["shoe-l"]]]);
        expect(shoe[0]!.message.en).toContain("joint foot-l — shank-l");
        expect(shoe[0]!.message.de).toContain("Gelenk foot-l — shank-l");
        const gap = Number((shoe[0]!.data!.gapsM as readonly string[])[0]);
        expect(gap).toBeGreaterThan(featureOf(500));
        expect(gap).toBeLessThan(0.3 - 0.045);
        const arm = checkVolumes(patch(sample, [{ op: "replace", path: "/volumes/100/structure/id=member-arm-l/p0", value: [0, 0, 0.5] }, { op: "replace", path: "/volumes/100/structure/id=member-arm-l/p1", value: [0.6, 0, 0.5] }]), { scale: 100, ...rule });
        expect(arm.map((f) => [f.list, f.data?.reason, f.data?.solids])).toEqual([["structure", "unsupported", ["member-arm-l"]]]);
        expect(arm[0]!.message.en).toContain('"member-arm-l"');
        expect(arm[0]!.message.de).toContain("offenen Lastpfad");
        return {
          projection: {
            clean: clean.length,
            scales,
            head: { found: head.map((f) => [f.rule, f.scale, f.list, f.data?.reason, f.data?.solids]), en: head[0]!.message.en.includes('"head" at least 450.0 mm'), de: head[0]!.message.de.includes('"head" mindestens 450.0 mm'), measurements: head[0]!.measurements.map((m) => [m.name, m.value, m.limit, m.ok]), coarserScaleFindings: coarser.length },
            shoe: { found: shoe.map((f) => [f.list, f.data?.reason, f.data?.solids]), en: shoe[0]!.message.en.includes("joint foot-l — shank-l"), de: shoe[0]!.message.de.includes("Gelenk foot-l — shank-l"), gapAboveFeature: gap > featureOf(500), gapBelowBound: gap < 0.3 - 0.045 },
            arm: { found: arm.map((f) => [f.list, f.data?.reason, f.data?.solids]), en: arm[0]!.message.en.includes('"member-arm-l"'), de: arm[0]!.message.de.includes("offenen Lastpfad") },
          },
        };
      },
    },
    "thin-sheet-extents": {
      subject: () => ({
        projection: vectors.sheets.cases.map(({ name, solid, gaugeM, sheet }) => {
          const found = isSheet({ id: "s", bone: "b", material: "m", role: "body", tone: 0.5, ...solid } as never, vectors.sheets.limitM, gaugeM);
          expect(found, name).toBe(sheet);
          return { name, sheet: found };
        }),
      }),
    },
    "declared-sheets": {
      subject: () => ({
        projection: vectors.sheets.declarations.cases.map(({ name, scale, solid, bound, thin, hint, declaration, both, ratio }) => {
          const first = firstBody(scale);
          const sheet = { id: "sheet-test", bone: first.bone, material: first.material, role: "body", tone: 0.5, ...solid };
          const asset = patch(sample, [{ op: "add", path: `/volumes/${scale}/body/-`, value: sheet }, ...(bound === undefined ? [] : [{ op: "add" as const, path: `/volumes/${scale}/thermal/-`, value: { id: "sheet-test-surface", of: sheet.id, ...bound } }])]);
          const measured = featureRule(asset, [scale]);
          const found = measured.findings.filter((f) => f.data?.solid === "sheet-test");
          for (const f of found) expect([f.rule, f.code, f.message.de.includes('"sheet-test"')]).toEqual(["volumes-feature", "volumes-feature", true]);
          const of = (text: string) => found.filter((f) => f.message.en.includes(text));
          expect(of("mm thin, below").length).toBe(thin);
          expect(of("declare `sheet: true`").length).toBe(hint ? 1 : 0);
          expect(of("declares `sheet` but is no thin sheet").length).toBe(declaration);
          expect(of("declares both `sheet` and `slender`").length).toBe(both);
          expect(found.length).toBe(thin + declaration + both);
          const m = measured.measurements.find((x) => x.name === "sheetRatio:sheet-test");
          if (ratio === undefined) expect(m).toBeUndefined();
          else {
            expect(m!.value).toBeCloseTo(ratio, 9);
            expect([m!.limit, m!.bound, m!.ok]).toEqual([VOLUME_LIMITS.sheetRatio, "min", ratio >= VOLUME_LIMITS.sheetRatio]);
          }
          return { name, scale, findingsNamed: found.every((f) => f.rule === "volumes-feature" && f.code === "volumes-feature" && f.message.de.includes('"sheet-test"')), thin: of("mm thin, below").length, hint: of("declare `sheet: true`").length, declaration: of("declares `sheet` but is no thin sheet").length, both: of("declares both `sheet` and `slender`").length, total: found.length, ratioMicro: m === undefined ? null : um(m.value), ratioBound: m === undefined ? null : [m.limit, m.bound, m.ok] };
        }),
      }),
    },
    "per-scale-feature": {
      subject: () => {
        const first = firstBody(50);
        const cube = { id: "carried-test", kind: "box", bone: first.bone, material: first.material, role: "body", tone: 0.5, size: [0.02, 0.02, 0.02] };
        const asset = patch(sample, [{ op: "add", path: "/volumes/50/body/-", value: cube }, { op: "add", path: "/volumes/500/body/-", value: cube }]);
        const fine = checkVolumes(asset, { scale: 50, rules: ["volumes-feature"] }).filter((f) => f.message.en.includes('"carried-test"'));
        expect(fine).toEqual([]);
        const coarse = checkVolumes(asset, { scale: 500, rules: ["volumes-feature"] }).filter((f) => f.message.en.includes('"carried-test"'));
        expect(coarse.length).toBe(1);
        expect(coarse[0]!.measurements[0]!.value).toBeCloseTo(0.02, 12);
        expect(coarse[0]!.measurements[0]!.limit).toBeLessThanOrEqual(featureOf(500));
        expect(coarse[0]!.data).toEqual({ solid: "carried-test" });
        return { projection: { findingsAt50: fine.length, findingsAt500: coarse.length, valueUm: um(coarse[0]!.measurements[0]!.value), limitWithinFeature: coarse[0]!.measurements[0]!.limit <= featureOf(500), data: coarse[0]!.data } };
      },
    },
    "deterministic-cancellable": {
      subject: () => {
        const text = (asset: Asset): string => JSON.stringify(measureVolumes(asset, rule));
        const controller = new AbortController();
        controller.abort();
        let stops = false;
        try {
          checkVolumes(sample, rule, { signal: controller.signal });
        } catch {
          stops = true;
        }
        expect(text(sample)).toBe(text(structuredClone(sample)));
        expect(stops).toBe(true);
        return { projection: { identical: text(sample) === text(structuredClone(sample)), abortedStops: stops } };
      },
    },
    "hollow-vessel": {
      subject: () => ({
        projection: fixture<{ vessels: { cases: { name: string; solid: Record<string, unknown>; finding: boolean }[] } }>("🧊️volumes-connected").vessels.cases.map(({ name, solid, finding }) => {
          const first = firstBody(50);
          const found = checkVolumes(patch(sample, [{ op: "add", path: "/volumes/50/body/-", value: { id: "vessel-test", bone: first.bone, material: first.material, role: "body", tone: 0.5, ...solid } }]), { scale: 50, rules: ["volumes-feature"] });
          const reported = found.some((f) => f.message.en.includes('"vessel-test"'));
          expect(reported, name).toBe(finding);
          return { name, finding: reported };
        }),
      }),
    },
    "rule-raster": {
      subject: () => {
        const raster = fixture<{ raster: { cells: number; floorM: number; cases: { featureM: number; longM: number; cellM: number }[]; rectangles: { a: number[]; b: number[]; featureM: number; iou: number; toleranceIou: number } } }>("🧊️volumes-connected").raster;
        expect(SMALL_OBJECT_CELLS).toBe(raster.cells);
        const cells = raster.cases.map(({ featureM, longM, cellM }) => {
          expect(comparisonCell(featureM, longM)).toBeCloseTo(cellM, 12);
          return { featureM, longM, cellNm: nm(comparisonCell(featureM, longM)) };
        });
        const { a, featureM, iou, toleranceIou } = raster.rectangles;
        const long = Math.max(a[2]! - a[0]!, a[3]! - a[1]!);
        expect(Math.abs(iouAt(raster, comparisonCell(featureM, long)) - iou)).toBeLessThanOrEqual(toleranceIou);
        expect(Math.abs(iouAt(raster, featureM / 4) - iou)).toBeGreaterThan(toleranceIou);
        return { projection: { cells: SMALL_OBJECT_CELLS, rows: cells, iouWithinTolerance: Math.abs(iouAt(raster, comparisonCell(featureM, long)) - iou) <= toleranceIou, quarterFeatureMisses: Math.abs(iouAt(raster, featureM / 4) - iou) > toleranceIou } };
      },
    },
    "mass-marker": { subject: () => ({ projection: vectors.structures.filter((c) => MASS_CASES.includes(c.name)).map(judgedStructure) }) },
    "member-spans": {
      subject: () => {
        const spans = vectors.spans;
        const rod = worldOf(spans.rod);
        const segments = spans.segments.map(({ name, from, to, gapM, hand }) => {
          const forward = spanGap(rod, from, to, (point) => insideAny([rod], point));
          const backward = spanGap(rod, to, from, (point) => insideAny([rod], point));
          expect(Math.abs(forward - gapM), hand).toBeLessThanOrEqual(vectors.distanceToleranceM);
          expect(Math.abs(backward - gapM), hand).toBeLessThanOrEqual(vectors.distanceToleranceM);
          return { name, gapUm: um(forward), reversedUm: um(backward) };
        });
        const cases = spans.cases.map(({ name, scale, operations, coverage, feature, slender, gaps, en, de, hand }) => {
          const asset = patch(sample, operations);
          const rules = ["volumes-structure-coverage", "volumes-feature", "volumes-slender"] as const;
          const found = checkVolumes(asset, { scale, rules }).filter((f) => !f.measurements.some((m) => m.name.startsWith("outsideBodyM:")));
          const of = (r: string) => found.filter((f) => f.rule === r);
          expect(rules.map((r) => of(r).length), `${hand}\n${found.map((f) => f.message.en).join("\n")}`).toEqual([coverage, feature, slender]);
          const [english, german] = [of(rules[0]).map((f) => f.message.en).join("\n"), of(rules[0]).map((f) => f.message.de).join("\n")];
          for (const fragment of en) expect(english).toContain(fragment);
          for (const fragment of de) expect(german).toContain(fragment);
          const row: Record<string, unknown> = { name, scale, counts: rules.map((r) => of(r).length), en: en.map((f) => english.includes(f)), de: de.map((f) => german.includes(f)) };
          if (gaps === undefined) return row;
          const measured = measureVolumes(asset, { scale, rules: [rules[0]] }).filter((m) => m.name.startsWith("spanGapM:"));
          expect(measured.map((m) => m.name).sort()).toEqual(Object.keys(gaps).map((key) => `spanGapM:${key}`).sort());
          row.gaps = measured.map((m) => {
            expect(Math.abs(m.value - gaps[m.name.slice("spanGapM:".length)]!), `${m.name} ${m.value}`).toBeLessThanOrEqual(spans.gapToleranceM);
            const limit = VOLUME_LIMITS.memberSpanFeatures * featureOf(scale);
            expect([m.limit, m.bound, m.ok]).toEqual([limit, "max", m.value <= limit]);
            return { key: m.name.slice("spanGapM:".length), withinTolerance: Math.abs(m.value - gaps[m.name.slice("spanGapM:".length)]!) <= spans.gapToleranceM, limitBoundOk: m.limit === limit && m.bound === "max" && m.ok === m.value <= limit, ok: m.ok };
          }).sort((p, q) => p.key.localeCompare(q.key));
          return row;
        });
        const none = measureVolumes(sample, { rules: ["volumes-structure-coverage"] }).filter((m) => m.name.startsWith("spanGapM:"));
        expect(none).toEqual([]);
        return { projection: { segments, cases, sampleFigureSpanMeasurements: none.length } };
      },
    },
    "long-members": {
      subject: () => {
        type Long = { scale: ScaleDenominator; femur: Record<string, unknown>; radius: Record<string, unknown>; finger: Record<string, unknown>; hoopWide: Record<string, unknown>; hoopNarrow: Record<string, unknown>; cases: { name: string; list: "body" | "structure"; solid: "femur" | "radius" | "finger" | "hoopWide" | "hoopNarrow"; slender: boolean; feature: boolean; slenderFinding: boolean }[] };
        const long = fixture<{ longMembers: Long }>("🧊️volumes-connected").longMembers;
        return {
          projection: long.cases.map(({ name, list, solid, slender, feature, slenderFinding }) => {
            const member = (sample.volumes![`${long.scale}`] as unknown as { structure: { bone: string; material: string; member: string }[] }).structure[0]!;
            const value = { id: "long-test", bone: member.bone, material: member.material, role: "body", tone: 0.5, ...long[solid], ...(slender ? { slender: true } : {}), ...(list === "structure" ? { member: member.member, part: "member" } : {}) };
            const found = checkVolumes(patch(sample, [{ op: "add", path: `/volumes/${long.scale}/${list}/-`, value }]), { scale: long.scale, rules: ["volumes-feature", "volumes-slender"] }).filter((f) => f.message.en.includes('"long-test"'));
            expect(found.some((f) => f.rule === "volumes-feature"), found.map((f) => f.message.en).join("\n")).toBe(feature);
            expect(found.some((f) => f.rule === "volumes-slender"), found.map((f) => f.message.en).join("\n")).toBe(slenderFinding);
            for (const f of found) expect(f.message.de).toContain('"long-test"');
            return { name, feature: found.some((f) => f.rule === "volumes-feature"), slenderFinding: found.some((f) => f.rule === "volumes-slender"), bilingual: found.every((f) => f.message.de.includes('"long-test"')) };
          }),
        };
      },
    },
  },
});
