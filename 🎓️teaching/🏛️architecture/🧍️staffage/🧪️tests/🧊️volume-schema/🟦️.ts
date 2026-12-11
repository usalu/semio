/** 🧊️ Subject of the declarative 3D volume: conformance of the sample figure's `volumes` and of broken variants to `🧬️schema/🔣️.json` (ajv) and the semantic rules of the owned validator, one invalid vector per rule.
 *
 * THE REFERENCES are python-jsonschema (schema), shapely (profile validity and segment intersection, 🐍️.py) and the hand-computed bounding box of the sample figure from its rig; the subject also holds the owned segment predicate to the exact predicates of `robust-predicates`.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️volume-schema/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { orient2d } from "robust-predicates";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import * as twin from "../../🧬️schema/🟦️.ts";
import type { Asset, AuthoredVolume, Vector2, VolumeSolid } from "../../🧬️schema/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { defaultDepictionOptions, depict, loadAxonometric } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { parseArguments } from "../../🔨️modules/📤️export/🎬️cli/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { holeInside, holesOverlap, profileVerdict, segmentsMeet, volumeIssues } from "../../🔨️modules/🗂️catalog/🧊️volume/🟦️.ts";
import { compareSolidLists } from "../../🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { solidOf as neutralSolid, listOf } from "../../🔨️modules/🧊️volume/🧊️solids/🟦️.ts";
import { restFrames } from "../../🔨️modules/🦴️rig/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Operation = { op: "replace" | "add" | "remove"; path: string; value?: unknown };
type Polygon = { name: string; points: Vector2[]; holes?: Vector2[][]; verdict: string; holesVerdict?: string; oracle: boolean };
type Polyline = { name: string; points: Vector2[]; verdict: string; oracle: boolean };
type Vectors = {
  defs: string[];
  rules: string[];
  solidKinds: string[];
  bounds: { toleranceRelative: number; toleranceM: number };
  valid: { name: string; patch: Operation[] }[];
  invalid: { name: string; rule: string | null; schema: "accepts" | "rejects"; absent?: string[]; patch: Operation[] }[];
  polygons: Polygon[];
  polylines: Polyline[];
};

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const schema = read("../../🧬️schema/🔣️.json");
const vectors = fixture<Vectors>("🧊️volume-schema");
const sample: Asset = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const validator = (name: string) => ajv.compile({ $ref: `${schema.$id}#/$defs/${name}` });
const assetSchema = validator("Asset");

function patch(document: any, operations: readonly Operation[]): any {
  const root = structuredClone(document);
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
  return root;
}

const codes = (asset: Asset): string[] => volumeIssues(asset).map((issue) => issue.code);
const body50 = (asset: Asset): readonly VolumeSolid[] => (asset.volumes["50"] as AuthoredVolume).body;
const solidOf = (id: string): VolumeSolid => body50(sample).find((solid) => solid.id === id)!;

type Box = { min: [number, number, number]; max: [number, number, number] };

function localBox(solid: VolumeSolid): Box {
  const lo: [number, number, number] = [Infinity, Infinity, Infinity];
  const hi: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  const cover = (point: readonly number[], radius: readonly [number, number, number] = [0, 0, 0]): void =>
    point.forEach((value, axis) => {
      lo[axis] = Math.min(lo[axis]!, value - radius[axis]!);
      hi[axis] = Math.max(hi[axis]!, value + radius[axis]!);
    });
  switch (solid.kind) {
    case "box":
      cover([0, 0, 0], [solid.size[0] / 2, solid.size[1] / 2, solid.size[2] / 2]);
      break;
    case "ellipsoid":
      cover([0, 0, 0], solid.radii);
      break;
    case "capsule": {
      const lateral = solid.lateralScale ?? 1;
      for (const [p, r] of [[solid.p0, solid.r0], [solid.p1, solid.r1]] as const) cover(p, [r, r, r * lateral]);
      break;
    }
    case "revolve": {
      const reach = Math.max(...solid.profile.map((q) => q[1]));
      const [min, max] = [Math.min(...solid.profile.map((q) => q[0])), Math.max(...solid.profile.map((q) => q[0]))];
      cover([solid.origin[0] + min, solid.origin[1], solid.origin[2]], [0, reach, reach * (solid.lateralScale ?? 1)]);
      cover([solid.origin[0] + max, solid.origin[1], solid.origin[2]], [0, reach, reach * (solid.lateralScale ?? 1)]);
      break;
    }
    case "extrude": {
      const a = solid.profile.map((q) => q[0]);
      const b = solid.profile.map((q) => q[1]);
      const axes = { xy: [0, 1, 2], yz: [1, 2, 0], zx: [2, 0, 1] }[solid.plane];
      const range = (axis: number, from: number, to: number): void => {
        lo[axis] = Math.min(lo[axis]!, from);
        hi[axis] = Math.max(hi[axis]!, to);
      };
      range(axes[0]!, Math.min(...a), Math.max(...a));
      range(axes[1]!, Math.min(...b), Math.max(...b));
      range(axes[2]!, solid.from, solid.to);
      break;
    }
    case "polyhedron":
      for (const vertex of solid.vertices) cover(vertex);
      break;
    case "loft":
      for (const section of solid.sections) cover(section.at, [0, section.ry, section.rx]);
      break;
  }
  const t = solid.transform?.translation ?? [0, 0, 0];
  const step = solid.repeat === undefined ? [0, 0, 0] : solid.repeat.translation?.map((value) => value * (solid.repeat!.count - 1)) ?? [0, 0, 0];
  return { min: lo.map((v, i) => v + t[i]! + Math.min(0, step[i]!)) as Box["min"], max: hi.map((v, i) => v + t[i]! + Math.max(0, step[i]!)) as Box["max"] };
}

function worldBox(asset: Asset): Box {
  const frames = restFrames(asset.rig);
  const min: [number, number, number] = [Infinity, Infinity, Infinity];
  const max: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  for (const solid of body50(asset)) {
    const { frame } = frames[solid.bone]!;
    const box = localBox(solid);
    for (const corner of [0, 1, 2, 3, 4, 5, 6, 7]) {
      const local = [corner & 1 ? box.max[0] : box.min[0], corner & 2 ? box.max[1] : box.min[1], corner & 4 ? box.max[2] : box.min[2]];
      for (let axis = 0; axis < 3; axis++) {
        const value = frame.o[axis]! + local[0]! * frame.u[axis]! + local[1]! * frame.v[axis]! + local[2]! * frame.w[axis]!;
        min[axis] = Math.min(min[axis]!, value);
        max[axis] = Math.max(max[axis]!, value);
      }
    }
  }
  return { min, max };
}

const exactSide = (a: Vector2, b: Vector2, c: Vector2): number => Math.sign(orient2d(a[0], a[1], b[0], b[1], c[0], c[1]));
const inBox = (a: Vector2, b: Vector2, c: Vector2): boolean => Math.min(a[0], b[0]) <= c[0] && c[0] <= Math.max(a[0], b[0]) && Math.min(a[1], b[1]) <= c[1] && c[1] <= Math.max(a[1], b[1]);
function exactMeet(a: Vector2, b: Vector2, c: Vector2, d: Vector2): boolean {
  const [d1, d2, d3, d4] = [exactSide(a, b, c), exactSide(a, b, d), exactSide(c, d, a), exactSide(c, d, b)];
  if (d1 * d2 < 0 && d3 * d4 < 0) return true;
  return (d1 === 0 && inBox(a, b, c)) || (d2 === 0 && inBox(a, b, d)) || (d3 === 0 && inBox(c, d, a)) || (d4 === 0 && inBox(c, d, b));
}

const passed = (check: () => void): true | string => {
  try {
    check();
    return true;
  } catch (error) {
    return String((error as Error).message).slice(0, 400);
  }
};
const uniqueCodes = (asset: Asset): string[] => [...new Set(codes(asset))].sort();
const ownedPolygon = (c: Polygon): boolean => profileVerdict(c.points, true) === "simple" && (c.holes ?? []).every((hole) => profileVerdict(hole, true) === "simple" && holeInside(c.points, hole)) && !(c.holes ?? []).some((hole, k) => c.holes!.slice(k + 1).some((other) => holesOverlap(hole, other)));
const SEGMENTS = 4000;

function segmentCases(): [Vector2, Vector2, Vector2, Vector2][] {
  let state = 20260611;
  const next = (): number => {
    state = (Math.imul(state, 1103515245) + 12345) >>> 0;
    return (state >>> 8) % 9;
  };
  const found: [Vector2, Vector2, Vector2, Vector2][] = [];
  for (let i = 0; i < SEGMENTS; i++) {
    const [a, b, c, d]: Vector2[] = [[next(), next()], [next(), next()], [next(), next()], [next(), next()]];
    if ((a[0] === b[0] && a[1] === b[1]) || (c[0] === d[0] && c[1] === d[1])) continue;
    found.push([a, b, c, d]);
  }
  return found;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "schema-contract": {
      subject: () => {
        const solids = schema.$defs.VolumeSolid.oneOf as any[];
        const kindOf = (branch: any): string => branch.properties.kind.const;
        const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
        const constants = { kinds: [...twin.VOLUME_SOLID_KINDS], planes: [...twin.VOLUME_PLANES], repeatMax: twin.VOLUME_REPEAT_MAX, weightsMax: twin.VOLUME_WEIGHTS_MAX, viewpoints: [...twin.VIEWPOINTS], exportFormats: [...twin.EXPORT_FORMATS], planar: [...twin.PLANAR_VIEWPOINTS], structuralParts: [...twin.STRUCTURAL_PARTS] };
        const facts = {
          defs: vectors.defs.map((name) => schema.$defs[name] !== undefined),
          kinds: solids.map(kindOf),
          planes: solids.find((branch) => kindOf(branch) === "extrude").properties.plane.enum,
          repeatMax: schema.$defs.VolumeRepeat.properties.count.maximum,
          weightsMax: solids[0].properties.weights.maxItems,
          viewpoints: schema.$defs.Viewpoint.enum,
          exportFormats: schema.$defs.ExportFormat.enum,
          exportFormatsModel: ["glb", "fbx", "model"].every((format) => schema.$defs.ExportFormat.enum.includes(format)),
          assetHasNoVolume: schema.$defs.Asset.properties.volume === undefined,
          assetVolumesRef: schema.$defs.Asset.properties.volumes.$ref,
          assetRequiresVolumes: schema.$defs.Asset.required.includes("volumes"),
          volumesRequired: schema.$defs.Volumes.required,
          authoredStatus: schema.$defs.AuthoredVolume.properties.status.const,
          authoredRequired: schema.$defs.AuthoredVolume.required,
          unavailableRequired: schema.$defs.UnavailableVolume.required,
          minItems: Object.fromEntries(["body", "thermal", "structure", "decisions"].map((list) => [list, schema.$defs.AuthoredVolume.properties[list].minItems])),
          thermalBranches: schema.$defs.ThermalSolid.oneOf.length,
          structuralBranches: schema.$defs.StructuralSolid.oneOf.length,
          structuralParts: schema.$defs.StructuralSolid.oneOf[0].properties.part.enum,
          solidsClosed: solids.map((branch) => branch.additionalProperties === false),
          commonRequired: solids.map((branch) => ["id", "kind", "bone", "material", "role", "tone"].every((field) => branch.required.includes(field))),
          commonOptional: solids.map((branch) => ["weights", "transform", "repeat"].every((field) => branch.properties[field] !== undefined)),
          layerFieldsAbsent: solids.map((branch) => ["region", "regions", "maxDenominator"].every((field) => branch.properties[field] === undefined)),
        };
        const twinMatches = {
          kinds: same(facts.kinds, constants.kinds),
          fixtureKinds: same(vectors.solidKinds, constants.kinds),
          planes: same(facts.planes, constants.planes),
          repeatMax: facts.repeatMax === constants.repeatMax,
          weightsMax: facts.weightsMax === constants.weightsMax,
          viewpoints: same(facts.viewpoints, constants.viewpoints),
          exportFormats: same(facts.exportFormats, constants.exportFormats),
          planar: same(constants.planar, ["elevation", "front", "plan"]),
          structuralParts: same(facts.structuralParts, constants.structuralParts),
          thermalBranches: facts.thermalBranches === constants.kinds.length + 1,
          structuralBranches: facts.structuralBranches === constants.kinds.length + 1,
        };
        return { projection: { facts, twinMatches }, raw: JSON.stringify(constants) };
      },
    },
    "figure-conforms": {
      subject: () => {
        const bones = new Set(sample.rig.bones.map((bone) => bone.id));
        const variants = [sample, ...vectors.valid.map((c) => patch(sample, c.patch) as Asset)];
        const { min, max } = worldBox(sample);
        const { heightM, widthM, depthM } = sample.dimensions;
        const measured = { heightM: max[1] - min[1], widthM: max[0] - min[0], depthM: max[2] - min[2] };
        const volume = patch(sample, vectors.valid.find((record) => record.name === "closed indexed triangular shell")!.patch).volumes["50"] as AuthoredVolume;
        return {
          projection: {
            sampleSchema: assetSchema(sample) as boolean,
            sampleIssues: codes(sample),
            sampleVolumeIssues: validateAsset(sample).filter((issue) => issue.code.startsWith("volume-")).map((issue) => issue.code),
            kinds: [...new Set(variants.flatMap((asset) => body50(asset).map((solid) => solid.kind)))].sort(),
            weighted: body50(sample).some((solid) => solid.weights !== undefined && solid.repeat === undefined),
            repeated: body50(sample).some((solid) => solid.repeat !== undefined),
            extents: Object.fromEntries(Object.entries({ heightM, widthM, depthM }).map(([name, declared]) => [name, Math.abs(measured[name as keyof typeof measured] - declared) <= Math.max(vectors.bounds.toleranceRelative * declared, vectors.bounds.toleranceM)])),
            floorY: Math.round(min[1] * 100) / 100,
            bound: body50(sample).map((solid) => bones.has(solid.bone) && sample.materials.some((material) => material.id === solid.material)).every(Boolean),
            armKind: solidOf("arm-l").kind,
            shell: passed(() => {
              const body = volume.body.find((solid) => solid.kind === "polyhedron")!;
              const scaled: VolumeSolid = { ...body, vertices: body.vertices.map(([x, y, z]) => [2 * x, 2 * y, 2 * z]) };
              expect(compareSolidLists([scaled], [body], 100, 50).kind).toBe("scaled");
              const layers: AuthoredVolume = { ...volume, thermal: [{ id: "tissue", of: body.id, region: "head" }], structure: [{ id: "bearing", of: body.id, member: "skull", part: "member" }] };
              for (const list of ["body", "thermal", "structure"] as const) {
                const surface = listOf(layers, list).find((solid) => solid.kind === "polyhedron")!;
                const solid = neutralSolid(surface, body.material);
                expect(solid).toMatchObject({ kind: "polyhedron", vertices: body.vertices, triangles: body.triangles, node: body.bone, transform: { scale: [1, 1, -1] } });
                if (list === "thermal") expect(solid.tags).toContain("region-head");
                if (list === "structure") expect(solid.tags).toContain("member-skull");
              }
            }),
            valid: Object.fromEntries(vectors.valid.map((c) => { const asset = patch(sample, c.patch) as Asset; return [c.name, { schema: assetSchema(asset) as boolean, issues: codes(asset) }]; })),
          },
          raw: JSON.stringify({ min, max, dimensions: sample.dimensions }),
        };
      },
    },
    "rule-variants": {
      subject: () => {
        const named = new Set(vectors.invalid.flatMap((c) => (c.rule === null ? [] : [c.rule])));
        const nonFinite = patch(sample, [{ op: "replace", path: "/volumes/50/body/id=arm-l/p1", value: [Infinity, 0, 0.225] }]) as Asset;
        const bone = patch(sample, [{ op: "replace", path: "/volumes/50/body/id=head/bone", value: "no-such-bone" }]) as Asset;
        return {
          projection: {
            variants: Object.fromEntries(
              vectors.invalid.filter((c) => c.rule !== null).map((c) => {
                const asset = patch(sample, c.patch) as Asset;
                const found = codes(asset);
                return [c.name, { contains: found.includes(c.rule!), absent: (c.absent ?? []).every((rule) => !found.includes(rule)), bilingual: volumeIssues(asset).every((issue) => issue.message.en.length * issue.message.de.length > 0), only: [...new Set(found)] }];
              }),
            ),
            rulesWithoutVector: vectors.rules.filter((rule) => rule !== "volume-non-finite" && !named.has(rule)),
            nonFinite: codes(nonFinite).includes("volume-non-finite"),
            boneIssuePath: validateAsset(bone).find((found) => found.code === "volume-bone")?.path,
          },
        };
      },
    },
    "schema-rejects": {
      subject: () => ({
        projection: Object.fromEntries(vectors.invalid.map((c) => [c.name, { valid: assetSchema(patch(sample, c.patch) as Asset) as boolean, expected: c.schema === "accepts" }])),
      }),
    },
    profiles: {
      subject: () => {
        const meets = segmentCases().map(([a, b, c, d]) => ({ owned: segmentsMeet(a, b, c, d), exact: exactMeet(a, b, c, d) }));
        return {
          projection: {
            polygons: Object.fromEntries(vectors.polygons.map((c) => {
              const holeVerdicts = (c.holes ?? []).map((hole) => profileVerdict(hole, true));
              const outside = (c.holes ?? []).some((hole) => !holeInside(c.points, hole));
              const overlap = (c.holes ?? []).some((hole, k) => c.holes!.slice(k + 1).some((other) => holesOverlap(hole, other)));
              return [c.name, { verdict: profileVerdict(c.points, true), holesSimple: holeVerdicts.every((verdict) => verdict === "simple"), holes: c.holes === undefined ? undefined : outside ? "hole-outside" : overlap ? "holes-overlap" : "ok" }];
            })),
            polylines: Object.fromEntries(vectors.polylines.map((c) => [c.name, profileVerdict(c.points, false)])),
            shapelyPolygons: Object.fromEntries(vectors.polygons.filter((c) => c.oracle).map((c) => [c.name, ownedPolygon(c)])),
            shapelyPolylines: Object.fromEntries(vectors.polylines.filter((c) => c.oracle).map((c) => [c.name, profileVerdict(c.points, false) === "simple"])),
            segments: meets.map(({ owned }) => (owned ? "1" : "0")).join(""),
            exactPredicates: passed(() => meets.forEach(({ owned, exact }, k) => expect(owned, `segment ${k}`).toBe(exact))),
          },
        };
      },
    },
    axonometric: {
      subject: async () => {
        await loadAxonometric();
        const pose = sample.poses[0]!.id;
        const state = evaluate(sample, { kind: "pose", pose }, { kind: "scale", scale: { denominator: 100 } });
        return {
          projection: {
            depicted: depict(state, defaultDepictionOptions("realistic", "dark-line", "en", 100, "axonometric")).metadata.viewpoint,
            parsed: parseArguments(["--style", "realistic", "--asset", sample.id, "--pose", pose, "--view", "dark-line", "--scale", "100", "--format", "svg", "--viewpoint", "axonometric", "--language", "en", "--out", "out"]).viewpoint,
          },
        };
      },
    },
  },
});
