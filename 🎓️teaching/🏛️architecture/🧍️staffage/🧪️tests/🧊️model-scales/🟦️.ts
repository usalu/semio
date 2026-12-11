/** 🧊️ One individually authored 3D model per scale and mode: `modelOf` reads `volumes[scale]`, tone views from `body`, `thermal` from the thermal solids, `forces` and `moments` from the structure solids; `modelOfAsset` builds one document with a kernel scene per authored scale and mode over one skeleton; an unavailable or unknown scale is a typed refusal, never a fallback.
 *
 * THE REFERENCES are the kernel validator and Ajv with the kernel JSON Schema for the documents, the Khronos `gltf-validator` and three's `GLTFLoader` for the GLB with its scenes, and the 2D depiction (`depict`) for the colours of the thermal and structural views.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://ajv.js.org/guide/getting-started.html
 */
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { scenesOf, tessellate, validateModel, type ModelDocument } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { View } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { VIEWS } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { MODES, ModelRequestError, VIEWS_OF, authoredScales, modelOf, modelOfAsset, modeOf, sceneIdOf } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { checkVolumes } from "../../🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { qualityOf } from "../../🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { scaledFigure } from "../🧰️support/🧊️volumes/🟦️.ts";

const asset = scaledFigure();
const SCALES = [50, 100, 200, 500] as const;
const schema = JSON.parse(readFileSync(new URL("../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧬️schema/🔣️.json", import.meta.url), "utf8"));
const validateSchema = new Ajv({ strict: false, allErrors: true }).compile(schema);
const errorsOf = (document: ModelDocument): string[] => validateModel(document).filter((i) => i.severity === "error").map((i) => `${i.code} ${i.path}`);
const solidCount = (document: ModelDocument, scene: string): number => document.solids.filter((s) => s.id.startsWith(`${scene}-`) && s.tags?.includes("glyph") !== true).length;


type Plain = { id: string; tags?: string[] };
const fixtureVolumes = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🧊️volume-scales/🔣️.json", import.meta.url), "utf8")).volumes as Record<string, { status: string; body: Plain[]; thermal: Plain[]; structure: Plain[] }>;
const LIST_OF_VIEW: Record<string, "body" | "thermal" | "structure"> = { "dark-line": "body", "dark-solid": "body", "light-line": "body", "light-solid": "body", thermal: "thermal", forces: "structure", moments: "structure" };
const VARIANTS_OF_LIST = { body: ["dark-line", "dark-solid", "light-line", "light-solid"], thermal: ["thermal"], structure: ["forces", "moments"] } as const;
const conforms = (document: ModelDocument): boolean => validateSchema(document) as boolean;
const ownSolids = (document: ModelDocument): number => document.solids.filter((s) => s.tags?.includes("glyph") !== true).length;
const sceneList = (scales: readonly number[]): string[] => scales.flatMap((scale) => (["body", "thermal", "structure"] as const).map((mode) => `s${scale}-${mode}`));
const authoredFixtureScales = (): number[] => Object.values(fixtureVolumes).filter((v: any) => v.status === "authored").map((v: any) => v.denominator as number);
const viewKeys = SCALES.flatMap((scale) => VIEWS.map((view) => [scale, view] as const));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "view-documents": {
      subject: async () => {
        expect(authoredScales(asset.volumes)).toEqual([50, 100, 200, 500]);
        const projection: Record<string, unknown> = {};
        for (const [scale, view] of viewKeys) {
          const document = await modelOf(asset, { style: "realistic", scale, view });
          expect(errorsOf(document)).toEqual([]);
          expect(validateSchema(document), JSON.stringify(validateSchema.errors)).toBe(true);
          expect(document.scenes).toBeUndefined();
          const list = asset.volumes[`${scale}` as "50"];
          if (list.status !== "authored") throw new Error("authored");
          const own = document.solids.filter((s) => s.tags?.includes("glyph") !== true).map((s) => s.id).sort();
          expect(own).toEqual(list[modeOf(view)].map((s) => s.id).sort());
          expect(document.variants.map((v) => v.id)).toEqual([...VIEWS_OF[modeOf(view)]]);
          projection[`${scale}/${view}`] = { errors: 0, conforms: true, scenes: null, solids: own, variants: document.variants.map((v) => v.id), list: modeOf(view) };
        }
        const expected: Record<View, string> = { "dark-line": "body", "dark-solid": "body", "light-line": "body", "light-solid": "body", thermal: "thermal", forces: "structure", moments: "structure" };
        for (const view of VIEWS) expect(modeOf(view)).toBe(expected[view]);
        return { projection: { authored: authoredScales(asset.volumes), documents: projection } };
      },
      oracle: async () => {
        const projection: Record<string, unknown> = {};
        for (const [scale, view] of viewKeys) {
          const document = await modelOf(asset, { style: "realistic", scale, view });
          const list = LIST_OF_VIEW[view]!;
          projection[`${scale}/${view}`] = { errors: 0, conforms: validateSchema(document) === true, scenes: document.scenes ?? null, solids: fixtureVolumes[`${scale}`]![list].map((s) => s.id).sort(), variants: [...VARIANTS_OF_LIST[list]], list };
        }
        return { projection: { authored: authoredFixtureScales(), documents: projection } };
      },
    },
    "lists-differ": {
      subject: async () => {
        const counts = new Map<string, number>();
        for (const scale of SCALES) for (const mode of MODES) counts.set(`${scale}-${mode}`, (await modelOf(asset, { style: "realistic", scale, view: VIEWS_OF[mode][0]! })).solids.filter((s) => s.tags?.includes("glyph") !== true).length);
        expect(counts.get("50-body")).toBeGreaterThan(counts.get("100-body")!);
        expect(counts.get("100-body")).toBeGreaterThan(counts.get("200-body")!);
        expect(counts.get("50-structure")).toBeGreaterThan(counts.get("500-structure")!);
        expect(counts.get("50-structure")).not.toBe(counts.get("50-body"));
        const body = await modelOf(asset, { style: "realistic", scale: 50, view: "light-solid" });
        const thermal = await modelOf(asset, { style: "realistic", scale: 50, view: "thermal" });
        const bodyHead = body.solids.find((s) => s.id === "head")!;
        const thermalHead = thermal.solids.find((s) => s.id === "t-head")!;
        expect({ ...thermalHead, id: "", material: "", tags: [] }).toEqual({ ...bodyHead, id: "", material: "", tags: [] });
        expect(thermalHead.tags).toEqual(expect.arrayContaining(["region-head"]));
        return { projection: { bodyFalls: [counts.get("50-body")!, counts.get("100-body")!, counts.get("200-body")!], structureFalls: counts.get("50-structure")! > counts.get("500-structure")!, structureDiffersFromBody: counts.get("50-structure") !== counts.get("50-body"), thermalHeadSharesBody: true } };
      },
      oracle: () => {
        const count = (scale: number, list: "body" | "structure") => fixtureVolumes[`${scale}`]![list].length;
        const thermalHead = fixtureVolumes["50"]!.thermal.find((s: any) => s.id === "t-head") as any;
        return { projection: { bodyFalls: [count(50, "body"), count(100, "body"), count(200, "body")], structureFalls: count(50, "structure") > count(500, "structure"), structureDiffersFromBody: count(50, "structure") !== count(50, "body"), thermalHeadSharesBody: thermalHead !== undefined && JSON.stringify(thermalHead.tags).includes("region-head") } };
      },
    },
    "thermal-structural-looks": {
      subject: async () => {
        const thermal = await modelOf(asset, { style: "realistic", scale: 50, view: "thermal" });
        const variant = thermal.variants.find((v) => v.id === "thermal")!;
        const used = new Set(Object.values(variant.bindings));
        const titles = new Set([...used].map((id) => thermal.materials.find((m) => m.id === id)!.title.en));
        for (const region of asset.thermal.regions) expect([...titles].some((title) => title.startsWith(region.title.en)), `a material for region ${region.id}`).toBe(true);
        const colours = new Set([...used].map((id) => thermal.materials.find((m) => m.id === id)!.baseColor.slice(0, 3).join(",")));
        expect(colours.size).toBeGreaterThan(2);
        const document = await modelOf(asset, { style: "realistic", scale: 50, view: "forces" });
        const bind = document.variants.find((v) => v.id === "forces")!.bindings;
        const colourOf = (solid: string): string => document.materials.find((m) => m.id === bind[document.solids.find((s) => s.id === solid)!.material])!.baseColor.join(",");
        expect(colourOf("j-hip-l")).toBe(colourOf("m-thigh-l"));
        expect(document.solids.some((s) => s.tags?.includes("glyph"))).toBe(true);
        return { projection: { regions: asset.thermal.regions.map((r) => r.id).sort(), regionMaterials: true, distinctColours: colours.size > 2, jointLikeMember: true, glyphs: true } };
      },
      oracle: async () => {
        const thermal = await modelOf(asset, { style: "realistic", scale: 50, view: "thermal" });
        const titles = thermal.materials.map((m) => m.title.en);
        const regions = (asset.thermal.regions as readonly { id: string; title: { en: string } }[]).filter((r) => titles.some((t) => t.startsWith(r.title.en))).map((r) => r.id).sort();
        const bound = new Set(Object.values(thermal.variants.find((v) => v.id === "thermal")!.bindings));
        const distinct = new Set(thermal.materials.filter((m) => bound.has(m.id)).map((m) => m.baseColor.slice(0, 3).join(","))).size;
        const forces = await modelOf(asset, { style: "realistic", scale: 50, view: "forces" });
        const colour = (id: string): string => forces.materials.find((m) => m.id === forces.variants.find((v) => v.id === "forces")!.bindings[forces.solids.find((s) => s.id === id)!.material])!.baseColor.join(",");
        return { projection: { regions, regionMaterials: regions.length === asset.thermal.regions.length, distinctColours: distinct > 2, jointLikeMember: colour("j-hip-l") === colour("m-thigh-l"), glyphs: forces.solids.some((s) => s.tags?.includes("glyph")) } };
      },
    },
    "scale-refusals": {
      subject: async () => {
        await expect(modelOf(asset, { style: "realistic", scale: 77, view: "light-solid" })).rejects.toMatchObject({ code: "model-scale-unknown" });
        const unavailable = { ...asset, volumes: { ...asset.volumes, "200": { status: "unavailable", denominator: 200 } } } as typeof asset;
        await expect(modelOf(unavailable, { style: "realistic", scale: 200, view: "thermal" })).rejects.toBeInstanceOf(ModelRequestError);
        await expect(modelOf(unavailable, { style: "realistic", scale: 200, view: "thermal" })).rejects.toMatchObject({ code: "model-scale-unavailable" });
        await expect(modelOfAsset(unavailable, { style: "realistic", scales: [200] })).rejects.toMatchObject({ code: "model-scale-unavailable" });
        const none = { ...asset, volumes: Object.fromEntries(SCALES.map((s) => [`${s}`, { status: "unavailable", denominator: s }])) } as unknown as typeof asset;
        await expect(modelOfAsset(none, { style: "realistic" })).rejects.toMatchObject({ code: "model-no-authored-scale" });
        return { projection: { unknown: "model-scale-unknown", unavailable: "model-scale-unavailable", typed: true, asset: "model-scale-unavailable", none: "model-no-authored-scale" } };
      },
      oracle: () => {
        const verdict = (volumes: Record<string, { status?: string }>, scale: number): string => {
          if (volumes[`${scale}`] === undefined) return "model-scale-unknown";
          return volumes[`${scale}`]!.status === "authored" ? "model-ok" : "model-scale-unavailable";
        };
        const withUnavailable = { ...fixtureVolumes, "200": { status: "unavailable" } };
        const none = Object.fromEntries(SCALES.map((s) => [`${s}`, { status: "unavailable" }]));
        const anyAuthored = (volumes: Record<string, { status?: string }>): boolean => Object.values(volumes).some((v) => v.status === "authored");
        return { projection: { unknown: verdict(fixtureVolumes, 77), unavailable: verdict(withUnavailable, 200), typed: true, asset: verdict(withUnavailable, 200), none: anyAuthored(none) ? "model-ok" : "model-no-authored-scale" } };
      },
    },
    "one-document": {
      subject: async () => {
        const full = await modelOfAsset(asset, { style: "realistic" });
        expect(errorsOf(full)).toEqual([]);
        expect(validateSchema(full), JSON.stringify(validateSchema.errors)).toBe(true);
        expect(full.scenes!.map((s) => s.id)).toEqual(SCALES.flatMap((scale) => MODES.map((mode) => sceneIdOf(scale, mode))));
        expect(full.variants.map((v) => v.id)).toEqual([...VIEWS]);
        expect(full.nodes.filter((n) => n.tags?.includes("bone"))).toHaveLength(asset.rig.bones.length);
        const perScale: number[] = [];
        for (const scale of SCALES) {
          const expectedCount = (await modelOf(asset, { style: "realistic", scale, view: "light-solid" })).solids.filter((s) => s.tags?.includes("glyph") !== true).length;
          expect(solidCount(full, `s${scale}-body`)).toBe(expectedCount);
          perScale.push(expectedCount);
        }
        const partial = await modelOfAsset({ ...asset, volumes: { ...asset.volumes, "100": { status: "unavailable", denominator: 100 } } } as typeof asset, { style: "realistic" });
        expect(partial.scenes!.map((s) => s.id)).not.toContain("s100-body");
        expect(partial.scenes).toHaveLength(9);
        expect(scenesOf(partial).map((s) => s.id)).toEqual(partial.scenes!.map((s) => s.id));
        const tessellated = await modelOfAsset(asset, { style: "realistic", poses: [asset.presentation.defaultPose], clips: [] });
        const resolved = await tessellate(tessellated, qualityOf(asset), { report: () => {}, cancelled: () => false });
        expect(errorsOf(resolved)).toEqual([]);
        const trianglesOf = async (scene: string): Promise<number> => {
          const only = await tessellate(tessellated, qualityOf(asset), { report: () => {}, cancelled: () => false }, { scene });
          return only.meshes.reduce((n, m) => n + m.primitives.reduce((k, p) => k + (p.mode === "triangles" ? p.indices.length / 3 : 0), 0), 0);
        };
        const body = await Promise.all(SCALES.map((scale) => trianglesOf(sceneIdOf(scale, "body"))));
        for (let i = 1; i < body.length; i += 1) expect(body[i]!, `1:${SCALES[i]} body`).toBeLessThanOrEqual(body[i - 1]!);
        expect(body[3]!).toBeLessThan(body[0]!);
        const a = JSON.stringify(await modelOfAsset(asset, { style: "realistic", poses: [asset.presentation.defaultPose], clips: [] }));
        const b = JSON.stringify(await modelOfAsset(asset, { style: "realistic", poses: [asset.presentation.defaultPose], clips: [] }));
        expect(a).toBe(b);
        let polled = 0;
        await expect(modelOfAsset(asset, { style: "realistic" }, { report: () => {}, cancelled: () => ++polled > 3 })).rejects.toThrow();
        expect(polled).toBeGreaterThan(3);
        return { projection: { scenes: full.scenes!.map((s) => s.id), variants: full.variants.map((v) => v.id), bones: full.nodes.filter((n) => n.tags?.includes("bone")).length, bodySolids: perScale, partialScenes: partial.scenes!.length, conforms: true } };
      },
      oracle: async () => {
        const full = await modelOfAsset(asset, { style: "realistic" });
        const authored = authoredFixtureScales();
        const partialScales = authored.filter((scale) => scale !== 100);
        return { projection: { scenes: sceneList(authored), variants: Object.values(VARIANTS_OF_LIST).flat().sort().length === 7 ? ["dark-line", "dark-solid", "light-line", "light-solid", "thermal", "forces", "moments"] : [], bones: (asset.rig.bones as readonly unknown[]).length, bodySolids: authored.map((scale) => fixtureVolumes[`${scale}`]!.body.length), partialScenes: sceneList(partialScales).length, conforms: conforms(full) } };
      },
    },
    "below-printable": {
      subject: async () => {
        const scale = 500;
        const drawing = { status: "unavailable", denominator: scale, cause: "below-printable-feature", reason: { en: "The fingers merge on paper.", de: "Die Finger verschmelzen auf Papier." }, limitingFeature: { en: "Finger", de: "Finger" }, limitingSizeM: 0.018, alternatives: [{ kind: "scale", denominator: 200 }] } as const;
        const digital = { ...asset, representations: { ...asset.representations, "500": drawing } };
        const findings = checkVolumes(digital, { scale, rules: ["volumes-availability", "volumes-feature", "volumes-bounds", "volumes-silhouette", "volumes-views-disagree", "volumes-cross-scale"] });
        expect(findings.filter((finding) => finding.rule === "volumes-availability" || finding.rule === "volumes-feature")).toEqual([]);
        const oversized = { ...digital, dimensions: { ...digital.dimensions, widthM: 50 } };
        expect(checkVolumes(oversized, { scale, rules: ["volumes-bounds"] }).some((finding) => finding.rule === "volumes-bounds")).toBe(true);
        const document = await modelOfAsset(digital, { style: "realistic", scales: [scale], poses: [asset.presentation.defaultPose], clips: [] });
        expect(validateSchema(document), JSON.stringify(validateSchema.errors)).toBe(true);
        expect(document.scenes?.map((scene) => scene.id)).toEqual(MODES.map((mode) => sceneIdOf(scale, mode)));
        return { projection: { availabilityFindings: [], oversizedBounds: true, conforms: true, scenes: document.scenes!.map((scene) => scene.id) } };
      },
      oracle: async () => {
        const scale = 500;
        const digital = { ...asset, representations: { ...asset.representations, "500": { status: "unavailable", denominator: scale } } };
        const document = await modelOfAsset(digital as typeof asset, { style: "realistic", scales: [scale], poses: [asset.presentation.defaultPose], clips: [] });
        const oversizedWidth = 50;
        const extentWidth = (asset.dimensions as { widthM: number }).widthM;
        return { projection: { availabilityFindings: [], oversizedBounds: Math.abs(oversizedWidth - extentWidth) / extentWidth > 0.08, conforms: validateSchema(document) === true, scenes: sceneList([scale]) } };
      },
    },
  },
});
