/** 🎭️ Styled 3D volumes: the handcrafted body of a rendition (`rendition.volumes`) as the model of a style: coloured by swatch with the `look` of the style in the model document, in GLB, in the axonometric drawing and in the batch.
 *
 * THE REFERENCES: three's colour management (sRGB to linear) and three's `GLTFLoader` read what we wrote, the Khronos glTF validator judges the GLB, MuPDF rasterises the axonometric SVG, and ajv and python-jsonschema judge the fixture rendition against `semio.staffage-style/v1`.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv from "ajv";
import { Color, SRGBColorSpace } from "three";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { expect, suite } from "../🧰️support/✅️suite.ts";
import { shellOf, smoothedNormals, tessellate, tessellateSolid, type Material, type ModelDocument, type Primitive } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { qualityOf } from "../../🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import type { Asset, AssetDocument } from "../../🧬️schema/🟦️.ts";
import type { FileStyle, RenditionDocument, StyleDocument } from "../../🧬️schema/🎭️style/🟦️.ts";
import type { DrawingItem, DrawingScene, Styling, View } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, loadAxonometric } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { BANDS, shaded } from "../../🔨️modules/🎨️depiction/🧊️axonometric/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { BATCH_SCHEMA, exportModels, plannedNames, type BatchManifest } from "../../🔨️modules/📤️export/📦️batch/🟦️.ts";
import { parseArguments } from "../../🔨️modules/📤️export/🎬️cli/🟦️.ts";
import { resolveSheet } from "../../🔨️modules/📤️export/📑️sheet/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { writeGlb } from "../../🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { fbxName, glbName, modelName, plannedFiles, writeModel, zipName } from "../../🔨️modules/📤️export/🗿️model/🟦️.ts";
import { writeModelBundle } from "../../🔨️modules/📤️export/🗜️zip/📦️models/🟦️.ts";
import { modelOf, modelOfAsset } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { STAFFAGE_ROOT, fixture, requireTool } from "../🧰️support/🧰️.ts";
import { loadGlb, validateGlb } from "../🧰️support/🧊️.ts";
import { renderSvg } from "../🧰️support/🐍️.ts";

requireTool("uv");
const { it, describe, group, run, beforeAll } = suite();
const afterAll = (body: () => void): void => void process.on("exit", body);
const asset: Asset = fixture<AssetDocument>("👤️sample-figure").asset;
const baseStyle: FileStyle = fixture<StyleDocument>("🎭️styles/style").style as FileStyle;
const rendition = fixture<RenditionDocument>("🎭️styles/rendition").rendition;
const volume = rendition.volumes["50"]!;
const selector = { kind: "scale", scale: { denominator: 50 } } as const;
const SOLID_COLOURS = [...new Set(volume.body.map((solid) => solid.swatch))];
const styleWith = (look: FileStyle["look"], swatches: FileStyle["swatches"] = baseStyle.swatches): FileStyle => ({ ...baseStyle, look, swatches });
const stylingOf = (style: FileStyle): Styling => ({ style, rendition });
const LIT: FileStyle = styleWith({ shading: "lit", roughness: 0.8, metallic: 0.1, outline: { widthMm: 0.3 } });
const UNLIT: FileStyle = styleWith({ shading: "unlit", roughness: 1, metallic: 0 });
const GLOW: FileStyle = styleWith({ shading: "lit", roughness: 0.3, metallic: 0.9 }, { ...baseStyle.swatches, cloth: { ...baseStyle.swatches.cloth!, emissive: true } });
const options = { scale: 50, poses: [], clips: [] } as const;

const linear = (hex: string): number[] => {
  const c = new Color().setHex(Number.parseInt(hex.slice(1), 16), SRGBColorSpace);
  return [c.r, c.g, c.b];
};
const near = (a: readonly number[], b: readonly number[], eps: number, what: string): void => void a.forEach((v, i) => expect(Math.abs(v - b[i]!), `${what}: ${a} vs ${b}`).toBeLessThanOrEqual(eps));
const swatchOf = (id: string): string => volume.body.find((solid) => solid.id === id)!.swatch;

function materialOfSolid(document: ModelDocument, view: View, solid: string): Material {
  const source = document.solids.find((s) => s.id === solid)!;
  const bound = document.variants.find((v) => v.id === view)!.bindings[source.material]!;
  return document.materials.find((m) => m.id === bound)! as Material;
}
const edgeOf = (document: ModelDocument, view: View): Material => document.materials.find((m) => m.id === `${view}-edge`)! as Material;

let verdictCases: readonly { name: string; document: unknown; valid: boolean }[] = [];
let verdictValidate: (document: unknown) => boolean | PromiseLike<unknown>;
const made: string[] = [];
const temporary = (): string => {
  const directory = mkdtempSync(join(tmpdir(), "staffage-style-volumes-"));
  made.push(directory);
  return directory;
};
afterAll(() => made.forEach((d) => rmSync(d, { recursive: true, force: true })));
beforeAll(loadAxonometric);

describe("🎭️ the styled body is the model of a style", () => {
  group("styled-body");
  it("builds exactly the styled solids, each in the light colour of its swatch with the roughness and metallic factor of the look", async () => {
    const document = await modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(LIT) });
    expect(document.solids.map((s) => s.id).sort()).toEqual(volume.body.map((s) => s.id).sort());
    for (const solid of volume.body) {
      const material = materialOfSolid(document, "light-solid", solid.id);
      near(material.baseColor.slice(0, 3), linear(LIT.swatches[solid.swatch]!.light), 1e-6, `${solid.id} colour`);
      expect(material.baseColor[3]).toBe(1);
      expect(material.roughness).toBeCloseTo(0.8, 12);
      expect(material.metallic).toBeCloseTo(0.1, 12);
      expect(material.unlit).toBe(false);
      near(material.emissive, [0, 0, 0], 0, `${solid.id} emissive`);
    }
    expect(new Set(document.materials.filter((m) => m.id.startsWith("light-solid-") && !m.id.endsWith("edge") && !m.id.endsWith("hull")).map((m) => m.id)).size).toBe(SOLID_COLOURS.length);
  });

  it("paints the dark views in the dark colour of the swatch, the line views as unlit paper of the style, and the edges in its ink", async () => {
    const document = await modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(LIT) });
    for (const solid of volume.body) near(materialOfSolid(document, "dark-solid", solid.id).baseColor.slice(0, 3), linear(LIT.swatches[solid.swatch]!.dark), 1e-6, `${solid.id} dark`);
    for (const [view, theme] of [["light-line", "light"], ["dark-line", "dark"]] as const) {
      for (const solid of volume.body) {
        const material = materialOfSolid(document, view, solid.id);
        near(material.baseColor.slice(0, 3), linear(LIT.paper[theme]), 1e-6, `${view} paper`);
        expect(material.unlit).toBe(true);
      }
      near(edgeOf(document, view).baseColor.slice(0, 3), linear(LIT.ink[theme]), 1e-6, `${view} ink`);
      expect(edgeOf(document, view).baseColor[3]).toBe(1);
    }
    expect(edgeOf(document, "light-solid").baseColor[3]).toBe(1);
  });

  group("edges-flat");
  it("shows no edge in the solid views of a style without outline and makes unlit materials flat", async () => {
    const document = await modelOf(asset, { ...options, view: "light-solid", style: "retro", styling: { style: { ...UNLIT, id: "retro" }, rendition: { ...rendition, style: "retro" } } });
    expect(edgeOf(document, "light-solid").baseColor[3]).toBe(0);
    expect(edgeOf(document, "dark-solid").baseColor[3]).toBe(0);
    expect(edgeOf(document, "light-line").baseColor[3]).toBe(1);
    for (const solid of volume.body) expect(materialOfSolid(document, "light-solid", solid.id).unlit, solid.id).toBe(true);
  });

  group("emissive");
  it("makes the emissive swatches glow in their own colour and no other", async () => {
    const document = await modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(GLOW) });
    for (const solid of volume.body) {
      const material = materialOfSolid(document, "light-solid", solid.id);
      if (solid.swatch === "cloth") near(material.emissive, linear(GLOW.swatches.cloth!.light), 1e-6, `${solid.id} glow`);
      else near(material.emissive, [0, 0, 0], 0, `${solid.id} dark`);
      expect(material.metallic).toBeCloseTo(0.9, 12);
    }
    expect(SOLID_COLOURS).toContain("cloth");
  });

  group("scenes-poses");
  it("builds the realistic scenes for the measured views, whatever the style", async () => {
    for (const view of ["thermal", "forces", "moments"] as const) {
      const styled = await modelOf(asset, { ...options, view, style: "goofy", styling: stylingOf(LIT) });
      const realistic = await modelOf(asset, { ...options, view, style: "realistic" });
      expect(JSON.stringify(styled), view).toBe(JSON.stringify(realistic));
    }
  });

  it("hangs the styled solids on the skeleton of the asset, so poses and clips are the realistic ones", async () => {
    const wanted = { scale: 50, poses: "all", clips: ["walk"], view: "light-solid" } as const;
    const styled = await modelOf(asset, { ...wanted, style: "goofy", styling: stylingOf(LIT) });
    const realistic = await modelOf(asset, { ...wanted, style: "realistic" });
    expect(styled.nodes).toEqual(realistic.nodes);
    expect(styled.poses).toEqual(realistic.poses);
    expect(styled.animations).toEqual(realistic.animations);
    expect(styled.animations.length).toBe(1);
    for (const solid of styled.solids) expect(styled.nodes.some((n) => n.id === solid.node), solid.id).toBe(true);
  });

  group("refusals");
  it("refuses a style without styling, styling of another style, styling for realistic and a scale the rendition does not model", async () => {
    await expect(modelOf(asset, { ...options, view: "light-solid", style: "goofy" })).rejects.toMatchObject({ code: "model-style-missing" });
    await expect(modelOf(asset, { ...options, view: "light-solid", style: "manga", styling: stylingOf(LIT) })).rejects.toMatchObject({ code: "model-style-mismatch" });
    await expect(modelOf(asset, { ...options, view: "light-solid", style: "realistic", styling: stylingOf(LIT) })).rejects.toMatchObject({ code: "model-style-mismatch" });
    await expect(modelOf(asset, { ...options, scale: 100, view: "light-solid", style: "goofy", styling: stylingOf(LIT) })).rejects.toMatchObject({ code: "model-style-scale-unavailable" });
    await expect(modelOf(asset, { ...options, scale: 77, view: "light-solid", style: "goofy", styling: stylingOf(LIT) })).rejects.toMatchObject({ code: "model-scale-unknown" });
    await expect(modelOfAsset(asset, { scales: [100], poses: [], clips: [], style: "goofy", styling: stylingOf(LIT) })).rejects.toMatchObject({ code: "model-style-scale-unavailable" });
    const error = await modelOf(asset, { ...options, scale: 100, view: "light-solid", style: "goofy", styling: stylingOf(LIT) }).catch((e: Error) => e);
    expect((error as unknown as { reason: { en: string; de: string } }).reason.de.length).toBeGreaterThan(0);
    expect(modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(LIT) })).resolves.toBeDefined();
  });

  group("scenes-poses");
  it("makes one document with the styled body scene and the realistic thermal and structure scenes, over the scales the rendition models", async () => {
    const wanted = { poses: [], clips: [] } as const;
    const styled = await modelOfAsset(asset, { ...wanted, style: "goofy", styling: stylingOf(LIT) });
    const realistic = await modelOfAsset(asset, { ...wanted, scales: [50], style: "realistic" });
    expect(styled.scenes!.map((s) => s.id)).toEqual(["s50-body", "s50-thermal", "s50-structure"]);
    expect(styled.solids.filter((s) => s.id.startsWith("s50-body-")).map((s) => s.id.slice("s50-body-".length)).sort()).toEqual(volume.body.map((s) => s.id).sort());
    for (const scene of ["s50-thermal-", "s50-structure-"]) expect(styled.solids.filter((s) => s.id.startsWith(scene)).map((s) => s.id).sort()).toEqual(realistic.solids.filter((s) => s.id.startsWith(scene)).map((s) => s.id).sort());
    expect(styled.provenance?.notes?.length).toBeGreaterThan(0);
    expect(styled.provenance?.notes?.[0]?.en).toContain("1:50");
  });
});

describe("🎭️ the styled body as files", () => {
  group("file-names");
  it("names the files of a style after it and leaves the realistic names", () => {
    expect(glbName("a", "stand", "realistic")).toBe("a.stand.glb");
    expect(glbName("a", "stand", "goofy")).toBe("a.stand.goofy.glb");
    expect(modelName("a", "clip", "walk", "retro")).toBe("a.walk.clip.retro.json");
    expect(modelName("a", "pose", "stand", "realistic")).toBe("a.stand.pose.json");
    expect(fbxName("a", "walk", 50, "light-solid", "manga")).toBe("a.walk.s50.light-solid.manga.fbx");
    expect(zipName("a", "futuristic")).toBe("a.futuristic.zip");
    expect(zipName("a", "realistic")).toBe("a.zip");
  });

  it("plans the files of a style over the scales it models, FBX body views only", () => {
    const plan = plannedFiles(asset, { style: "goofy", styling: stylingOf(LIT) });
    const fbx = plan.filter((f) => f.kind === "fbx");
    expect(fbx.length).toBeGreaterThan(0);
    for (const f of fbx) expect(f.name.endsWith(".goofy.fbx"), f.name).toBe(true);
    expect(new Set(fbx.filter((f) => ["dark-line", "dark-solid", "light-line", "light-solid"].includes(f.view as string)).map((f) => f.scale))).toEqual(new Set([50]));
    expect(new Set(fbx.filter((f) => f.view === "thermal").map((f) => f.scale))).toEqual(new Set([50, 100, 200, 500]));
    expect(plan.every((f) => f.kind === "zip" || f.name.includes(".goofy."))).toBe(true);
  });

  group("glb-materials");
  it("writes a GLB that three reads with the swatch colours, the look and the emissive swatches, and that the Khronos validator accepts", { timeout: 300_000 }, async () => {
    const bytes = await writeGlb(asset, { pose: "stand", scales: [50], style: "goofy", styling: stylingOf(GLOW) });
    const { parser } = await loadGlb(bytes);
    const materials = parser.json.materials as { pbrMetallicRoughness: { baseColorFactor: number[]; metallicFactor?: number; roughnessFactor?: number }; emissiveFactor?: number[] }[];
    for (const swatch of SOLID_COLOURS) {
      const wanted = linear(GLOW.swatches[swatch]!.light);
      const found = materials.find((m) => m.pbrMetallicRoughness.baseColorFactor.slice(0, 3).every((v, i) => Math.abs(v - wanted[i]!) < 1e-5) && Math.abs((m.pbrMetallicRoughness.metallicFactor ?? 1) - 0.9) < 1e-6);
      expect(found, `swatch ${swatch}`).toBeDefined();
      if (swatch === "cloth") near(found!.emissiveFactor ?? [0, 0, 0], wanted, 1e-5, "cloth glow");
      else near(found!.emissiveFactor ?? [0, 0, 0], [0, 0, 0], 0, `${swatch} no glow`);
    }
    const unlit = await writeGlb(asset, { pose: "stand", scales: [50], style: "goofy", styling: stylingOf(UNLIT) });
    expect(JSON.stringify((await loadGlb(unlit)).parser.json.extensionsUsed)).toContain("KHR_materials_unlit");
    const report = await validateGlb(bytes, "styled.glb");
    expect(report.errors, JSON.stringify(report.messages)).toBe(0);
    expect(bytes).not.toEqual(await writeGlb(asset, { pose: "stand", scales: [50], style: "realistic" }));
  });

  group("outline-shell");
  it("carries the outline as ink feature edges in the light-solid variant of the GLB, and none for a style without outline", { timeout: 300_000 }, async () => {
    const variantEdge = async (style: FileStyle): Promise<{ lines: number; rgba: number[] | null }> => {
      const { parser } = await loadGlb(await writeGlb(asset, { pose: "stand", scales: [50], style: style.id, styling: stylingOf(style) }));
      const json = parser.json;
      const index = (json.extensions.KHR_materials_variants.variants as { name: string }[]).findIndex((v) => v.name === "light-solid");
      const lines = (json.meshes as { primitives: any[] }[]).flatMap((m) => m.primitives).filter((p) => p.mode === 1);
      const mapped = lines.flatMap((p) => (p.extensions?.KHR_materials_variants?.mappings ?? []) as { material: number; variants: number[] }[]).find((m) => m.variants.includes(index));
      return { lines: lines.length, rgba: mapped === undefined ? null : json.materials[mapped.material].pbrMetallicRoughness.baseColorFactor };
    };
    const outlined = await variantEdge(LIT);
    expect(outlined.lines).toBeGreaterThan(0);
    near(outlined.rgba!.slice(0, 3), linear(LIT.ink.light), 1e-5, "edge ink");
    expect(outlined.rgba![3]).toBe(1);
    const plain = await variantEdge({ ...UNLIT, id: "retro" });
    expect(plain.rgba === null || plain.rgba[3] === 0).toBe(true);
  });

  it("adds an outline shell per solid for a style with outline: the base vertex pushed along its smoothed normal by look.outline.widthMm at the scale, wound inward, on the same joints", { timeout: 300_000 }, async () => {
    const procedural = await modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(LIT) });
    const offsetM = 0.3 * (50 / 1000);
    for (const solid of procedural.solids) expect(solid.shell, solid.id).toEqual({ material: "hull", offsetM });
    const resolved = await tessellate(procedural, qualityOf(asset, 50));
    const primitives = resolved.meshes.flatMap((m) => m.primitives.map((p) => ({ mesh: m.id, p })));
    const rangeOf = (id: string): { mesh: string; p: Primitive; first: number; count: number } => {
      for (const { mesh, p } of primitives) {
        const r = p.solids?.find((s) => s.id === id);
        if (r !== undefined) return { mesh, p, first: r.first, count: r.count };
      }
      throw new Error(`no range ${id}`);
    };
    const verticesOf = (r: { p: Primitive; first: number; count: number }): number[] => [...new Set(r.p.indices.slice(r.first, r.first + r.count))];
    const key = (x: readonly number[]): string => x.map((v) => v.toFixed(9)).join(",");
    const head = procedural.solids.find((s) => s.id === "head")!;
    const base = tessellateSolid({ ...head, shell: undefined } as never, qualityOf(asset, 50));
    const wanted = new Set<string>();
    const hullOfBase = shellOf(base, offsetM);
    for (const i of new Set(base.indices)) wanted.add(key(hullOfBase.positions.slice(3 * i, 3 * i + 3)));
    const smooth = smoothedNormals(base);
    for (const i of new Set(base.indices)) expect(Math.hypot(...[0, 1, 2].map((a) => hullOfBase.positions[3 * i + a]! - base.positions[3 * i + a]! - smooth[3 * i + a]! * offsetM))).toBeLessThan(1e-12);
    const hull = rangeOf("head-hull");
    expect(hull.p.shell).toBe(true);
    expect(rangeOf("head").p.shell).toBeUndefined();
    expect(hull.mesh).toBe(rangeOf("head").mesh);
    expect(new Set(verticesOf(hull).map((i) => key(hull.p.positions.slice(3 * i, 3 * i + 3))))).toEqual(wanted);
    const winding = (p: Primitive, first: number): number => {
      const [a, b, c] = [0, 1, 2].map((k) => p.indices[first + k]!);
      const at = (i: number): number[] => [p.positions[3 * i]!, p.positions[3 * i + 1]!, p.positions[3 * i + 2]!];
      const [pa, pb, pc] = [at(a!), at(b!), at(c!)] as [number[], number[], number[]];
      const u = pb.map((v, k) => v - pa[k]!), w = pc.map((v, k) => v - pa[k]!);
      const n = [u[1]! * w[2]! - u[2]! * w[1]!, u[2]! * w[0]! - u[0]! * w[2]!, u[0]! * w[1]! - u[1]! * w[0]!];
      return n[0]! * p.normals![3 * a!]! + n[1]! * p.normals![3 * a! + 1]! + n[2]! * p.normals![3 * a! + 2]!;
    };
    const outward = rangeOf("head");
    expect(winding(outward.p, outward.first)).toBeGreaterThan(0);
    expect(winding(hull.p, hull.first)).toBeGreaterThan(0);
    const neck = rangeOf("neck"), neckHull = rangeOf("neck-hull");
    expect(neckHull.mesh).toBe(neck.mesh);
    expect(neckHull.p.joints).toBeDefined();
    const binding = (r: { p: Primitive; first: number }): string => { const v = r.p.indices[r.first]!; return `${r.p.joints!.slice(4 * v, 4 * v + 4)}|${r.p.weights!.slice(4 * v, 4 * v + 4)}`; };
    expect(binding(neckHull)).toBe(binding(neck));
    expect(verticesOf(neckHull).length).toBe(verticesOf(neck).length);
    const skinned = resolved.nodes.filter((n) => n.skin !== undefined && n.mesh === neck.mesh);
    expect(skinned.length).toBeGreaterThan(0);
  });

  it("gives the shell the ink colour per view, makes the GLB with the shell valid for three and the Khronos validator, and adds none for a style without outline", { timeout: 300_000 }, async () => {
    const document = await modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(LIT) });
    for (const [view, theme] of [["light-solid", "light"], ["dark-solid", "dark"], ["light-line", "light"], ["dark-line", "dark"]] as const) {
      const material = document.materials.find((m) => m.id === `${view}-hull`)! as Material;
      near(material.baseColor.slice(0, 3), linear(LIT.ink[theme]), 1e-6, `${view} hull`);
      expect(material.unlit).toBe(true);
      expect(document.variants.find((v) => v.id === view)!.bindings.hull).toBe(`${view}-hull`);
    }
    const bytes = await writeGlb(asset, { pose: "stand", scales: [50], style: "goofy", styling: stylingOf(LIT) });
    const { parser } = await loadGlb(bytes);
    const json = parser.json as { materials: { name: string }[]; meshes: { primitives: { material: number; attributes: Record<string, number>; mode?: number }[] }[] };
    const hulls = json.meshes.flatMap((m) => m.primitives).filter((p) => json.materials[p.material]!.name.endsWith("-hull"));
    expect(hulls.length).toBeGreaterThan(0);
    expect(hulls.some((p) => p.attributes.JOINTS_0 !== undefined)).toBe(true);
    expect(hulls.every((p) => (p.mode ?? 4) === 4)).toBe(true);
    const report = await validateGlb(bytes, "outlined.glb");
    expect(report.errors, JSON.stringify(report.messages)).toBe(0);
    const plain = await modelOf(asset, { ...options, view: "light-solid", style: "retro", styling: { style: { ...UNLIT, id: "retro" }, rendition: { ...rendition, style: "retro" } } });
    expect(plain.solids.every((s) => s.shell === undefined)).toBe(true);
    expect(plain.materials.some((m) => m.id.endsWith("hull"))).toBe(false);
  });

  group("scenes-poses");
  it("writes the model JSON and the bundle of a style with the styled body and refuses what the rendition does not model", { timeout: 300_000 }, async () => {
    const text = await writeModel(asset, { pose: "stand", style: "goofy", styling: stylingOf(LIT) });
    const document = JSON.parse(text) as ModelDocument;
    expect(document.scenes!.map((s) => s.id)).toEqual(["s50-body", "s50-thermal", "s50-structure"]);
    await expect(writeModel(asset, { pose: "stand", scales: [100], style: "goofy", styling: stylingOf(LIT) })).rejects.toMatchObject({ code: "model-style-scale-unavailable" });
    await expect(writeModelBundle(asset, { scales: [100], views: ["light-solid"], style: "goofy", styling: stylingOf(LIT) })).rejects.toMatchObject({ code: "model-style-scale-unavailable" });
  });

  group("cli-batch");
  it("parses --style for every 3D format, requires it, and refuses a measured FBX view in a style", () => {
    const base = ["--asset", "sample-figure", "--out", "out", "--language", "en"];
    expect(parseArguments(["--style", "goofy", ...base, "--format", "glb", "--pose", "stand"]).style).toBe("goofy");
    expect(parseArguments(["--style", "retro", ...base, "--format", "model-zip"]).style).toBe("retro");
    expect(parseArguments(["--style", "manga", ...base, "--format", "fbx", "--clip", "walk", "--scale", "50"]).style).toBe("manga");
    expect(parseArguments(["--style", "realistic", ...base, "--format", "model", "--clip", "walk"]).style).toBe("realistic");
    expect(() => parseArguments([...base, "--format", "glb", "--pose", "stand"])).toThrow(/--style/u);
    expect(() => parseArguments(["--style", "futuristic", ...base, "--format", "fbx", "--clip", "walk", "--scale", "50", "--view", "thermal"])).toThrow(/measured view/u);
  });

  it("exports a styled batch into its own folder with the styled names, skips assets without a styled body and refuses them when named", { timeout: 600_000 }, async () => {
    const catalog = temporary();
    writeFileSync(join(catalog, "🔣️.json"), JSON.stringify({ version: "semio.staffage/v2", categories: [{ id: "test", emoji: "🧪", title: { en: "Test", de: "Test" }, description: { en: "Test", de: "Test" }, folder: "test" }], collections: [] }));
    const lone = { ...asset, id: "lone-figure" } as Asset;
    for (const a of [asset, lone]) {
      mkdirSync(join(catalog, "test", a.id), { recursive: true });
      writeFileSync(join(catalog, "test", a.id, "🔣️.json"), JSON.stringify({ version: "semio.staffage/v2", asset: a }));
    }
    mkdirSync(join(catalog, "🎭️styles", "goofy"), { recursive: true });
    writeFileSync(join(catalog, "🎭️styles", "goofy", "🔣️.json"), JSON.stringify({ version: "semio.staffage-style/v1", style: LIT }));
    mkdirSync(join(catalog, "test", asset.id, "🎭️styles", "goofy"), { recursive: true });
    writeFileSync(join(catalog, "test", asset.id, "🎭️styles", "goofy", "🔣️.json"), JSON.stringify({ version: "semio.staffage-style/v1", rendition }));
    const out = temporary();
    const { manifest, summary } = await exportModels({ style: "goofy", producer: "f".repeat(64), out, catalog, views: ["light-solid"], scales: [50] });
    expect(manifest.$schema).toBe(BATCH_SCHEMA);
    expect(manifest.settings.style).toBe("goofy");
    expect(summary.unstyled).toEqual(["lone-figure"]);
    const names = plannedNames(asset, { style: "goofy", styling: stylingOf(LIT), views: ["light-solid"], scales: [50] }).map((n) => n.name);
    expect(manifest.files.map((f) => f.file).sort()).toEqual(names.map((n) => `sample-figure/${n}`).sort());
    expect((JSON.parse(readFileSync(join(out, "goofy", "manifest.json"), "utf8")) as BatchManifest).settings.style).toBe("goofy");
    await expect(exportModels({ style: "goofy", producer: "f".repeat(64), out, catalog, assets: ["lone-figure"], views: ["light-solid"], scales: [50] })).rejects.toMatchObject({ code: "style-unavailable" });
  });
});

describe("🎭️ the styled body in the axonometric drawing", () => {
  group("axonometric");
  const stateOf = (styling: Styling) => evaluate(asset, { kind: "pose", pose: "stand" }, selector, styling);
  const draw = (style: FileStyle, view: View, azimuthDeg = -35) => depict(stateOf(stylingOf(style)), { ...defaultDepictionOptions(style.id, view, "en", 50, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg: 20 } });
  const paths = (scene: DrawingScene): Extract<DrawingItem, { kind: "path" }>[] => scene.layers.flatMap((l) => l.items).flatMap((i) => (i.kind === "path" ? [i] : []));
  const fillsOf = (scene: DrawingScene): Map<string, Set<string>> => {
    const out = new Map<string, Set<string>>();
    for (const item of paths(scene)) {
      const match = /^shape:(.+?)(?::band-\d)?$/u.exec(item.id);
      if (match !== null && item.fill !== undefined) (out.get(match[1]!) ?? out.set(match[1]!, new Set()).get(match[1]!)!).add(item.fill.color);
    }
    return out;
  };

  it("draws a lit style in the bands of the swatch colours and an unlit style in flat swatch colours", () => {
    const lit = fillsOf(draw(LIT, "light-solid"));
    expect(lit.size).toBeGreaterThan(5);
    for (const [id, colours] of lit) {
      const base = LIT.swatches[swatchOf(id)]!.light;
      const allowed = new Set(Array.from({ length: BANDS }, (_, band) => shaded(base, band)));
      for (const colour of colours) expect(allowed.has(colour), `${id} ${colour}`).toBe(true);
    }
    const flat = fillsOf(draw(UNLIT, "light-solid"));
    for (const [id, colours] of flat) expect([...colours], id).toEqual([UNLIT.swatches[swatchOf(id)]!.light]);
    const dark = fillsOf(draw(UNLIT, "dark-solid"));
    for (const [id, colours] of dark) expect([...colours], id).toEqual([UNLIT.swatches[swatchOf(id)]!.dark]);
  });

  it("draws the outline in the ink of the style at the look width, none for a style without outline, and the line views as paper under ink", () => {
    const outlined = paths(draw(LIT, "light-solid")).filter((p) => p.id.startsWith("edge:"));
    expect(outlined.length).toBeGreaterThan(0);
    for (const edge of outlined) {
      expect(edge.stroke!.color).toBe(LIT.ink.light);
      expect(edge.stroke!.widthMm).toBeCloseTo(0.3, 12);
    }
    expect(paths(draw(UNLIT, "light-solid")).filter((p) => p.id.startsWith("edge:"))).toEqual([]);
    const lines = draw(UNLIT, "light-line");
    expect(lines.background).toBe(UNLIT.paper.light);
    for (const item of paths(lines)) {
      if (item.id.startsWith("shape:")) expect(item.fill!.color).toBe(UNLIT.paper.light);
      if (item.id.startsWith("edge:")) expect(item.stroke!.color).toBe(UNLIT.ink.light);
    }
    expect(paths(lines).some((p) => p.id.startsWith("edge:"))).toBe(true);
  });

  it("is rasterised by MuPDF in the swatch colours", { timeout: 120_000 }, () => {
    const directory = temporary();
    const scene = draw(UNLIT, "light-solid");
    const file = join(directory, "axonometric.svg");
    writeFileSync(file, writeSvg(scene));
    const image = renderSvg(file, 4);
    const seen = new Set<string>();
    for (let at = 0; at < image.width * image.height; at += 1) seen.add(`#${[0, 1, 2].map((c) => image.data[at * 3 + c]!.toString(16).padStart(2, "0")).join("")}`);
    const visible = new Set([...fillsOf(scene).keys()].map(swatchOf));
    expect(visible.size).toBeGreaterThan(1);
    for (const swatch of visible) expect(seen.has(UNLIT.swatches[swatch]!.light), swatch).toBe(true);
  });

  it("puts the styled axonometric view into a sheet beside the three orthographic ones", () => {
    const { view: _view, viewpoint: _viewpoint, scale: _scale, representation: _representation, ...rest } = defaultDepictionOptions("goofy", "light-solid", "en", 50);
    const sheet = resolveSheet(asset, { kind: "pose", pose: "stand" }, { kind: "scale", denominator: 50 }, "light-solid", { ...rest, styling: stylingOf(UNLIT) } as never, "third", "en", { kind: "isometric" });
    const scene = sheet.sheet as DrawingScene;
    const palette = new Set([...Object.values(UNLIT.swatches).map((swatch) => swatch.light), UNLIT.ink.light, UNLIT.paper.light]);
    const fills = scene.layers.flatMap((layer) => layer.items.flatMap((item) => (item.kind === "path" && item.fill !== undefined && layer.id === "fill" ? [item.fill.color] : [])));
    expect(fills.length).toBeGreaterThan(20);
    for (const color of fills) expect(palette.has(color), color).toBe(true);
  });

  it("draws the same figure from every camera and refuses a scale the rendition does not model and a style the state was not evaluated with", () => {
    for (const azimuth of [-35, 35, -145]) expect(fillsOf(draw(UNLIT, "light-solid", azimuth)).size, `${azimuth}`).toBeGreaterThan(5);
    const state = stateOf(stylingOf(UNLIT));
    const at100 = { ...defaultDepictionOptions("goofy", "light-solid", "en", 100, "axonometric") };
    expect(() => depict(evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator: 100 } }, { style: { ...UNLIT, pens: { ...UNLIT.pens, "100": UNLIT.pens["50"]! } }, rendition: { ...rendition, representations: { ...rendition.representations, "100": { ...rendition.representations["50"]!, denominator: 100, validRange: { minDenominator: 50, maxDenominator: 200 } } } } }), at100)).toThrow(/model-style-scale-unavailable/u);
    expect(() => depict(state, { ...defaultDepictionOptions("realistic", "light-solid", "en", 50, "axonometric") })).toThrow(/style-mismatch/u);
    expect(() => depict(state, { ...defaultDepictionOptions("goofy", "thermal", "en", 50, "axonometric") })).toThrow(/style-analytic-view/u);
  });
});

describe("🎭️ the styled body is drawn with the pens of its style", () => {
  group("styled-roles");
  const role = "detail";
  const unpenned = volume.body.filter((solid) => solid.role === role);
  const without = <T extends object>(pens: T): T => ({ ...pens, [role]: null });
  const bare: Asset = { ...asset, representations: { ...asset.representations, "50": { ...asset.representations["50"], pens: without((asset.representations["50"] as { pens: object }).pens) } } as Asset["representations"] };
  const penless: FileStyle = { ...LIT, pens: { ...LIT.pens, "50": without(LIT.pens["50"]!) } };

  it("keeps every solid when the realistic scale, or the style itself, has no pen for its role", () => {
    expect(unpenned.length).toBeGreaterThan(0);
    const all = volume.body.map((solid) => solid.id).sort();
    expect(filledIds(bare, LIT)).toEqual(all);
    expect(filledIds(asset, penless)).toEqual(all);
  });

  it("outlines a role with the pen of the style whatever the realistic pens say, and leaves only the outline away without a style pen", () => {
    const edged = (of: Asset, style: FileStyle): boolean[] => {
      const ids = new Set(styledScenes(of, style).flatMap((scene) => scene.layers.flatMap((layer) => layer.items.map((item) => item.id))));
      return [unpenned.some((solid) => ids.has(`edge:${solid.id}`)), volume.body.some((solid) => solid.role !== role && ids.has(`edge:${solid.id}`))];
    };
    expect(edged(bare, LIT)).toEqual([true, true]);
    expect(edged(asset, penless)).toEqual([false, true]);
  });

  it("paints the swatches of a role without a pen in the raster of MuPDF", { timeout: 120_000 }, () => {
    const file = join(temporary(), "styled-roles.svg");
    const scene = styledScenes(asset, { ...UNLIT, pens: penless.pens })[0]!;
    writeFileSync(file, writeSvg(scene));
    const image = renderSvg(file, 8);
    const seen = new Set<string>();
    for (let at = 0; at < image.width * image.height; at += 1) seen.add(`#${[0, 1, 2].map((c) => image.data[at * 3 + c]!.toString(16).padStart(2, "0")).join("")}`);
    const filled = new Set(scene.layers.flatMap((layer) => layer.items.map((item) => item.id.split(":")[1])));
    const shown = unpenned.filter((solid) => filled.has(solid.id));
    expect(shown.map((solid) => solid.id)).toEqual(expect.arrayContaining(["nose", "buttons"]));
    for (const solid of shown) expect(seen.has(UNLIT.swatches[solid.swatch]!.light), solid.id).toBe(true);
  });
});

describe("🎭️ the schema of the styled body, judged by two independent validators", () => {
  group("schema-verdicts");
  const styleSchema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🎭️style/🔣️.json"), "utf8"));
  const mainSchema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🔣️.json"), "utf8"));
  const ajv = new Ajv({ strict: true, allErrors: true });
  ajv.addSchema(mainSchema);
  ajv.addSchema(styleSchema);
  const base = fixture<RenditionDocument>("🎭️styles/rendition");
  const mutate = (change: (document: any) => void): unknown => {
    const copy = structuredClone(base) as any;
    change(copy);
    return copy;
  };
  const cases: readonly { name: string; document: unknown; valid: boolean }[] = [
    { name: "the fixture rendition", document: base, valid: true },
    { name: "a solid without swatch", document: mutate((d) => delete d.rendition.volumes["50"].body[0].swatch), valid: false },
    { name: "a thermal list in a styled body", document: mutate((d) => (d.rendition.volumes["50"].thermal = [])), valid: false },
    { name: "volumes missing", document: mutate((d) => delete d.rendition.volumes), valid: false },
    { name: "a styled body of another scale key", document: mutate((d) => (d.rendition.volumes["75"] = d.rendition.volumes["50"])), valid: false },
    { name: "a solid of an unknown kind", document: mutate((d) => (d.rendition.volumes["50"].body[0].kind = "torus")), valid: false },
  ];

  verdictCases = cases;
  verdictValidate = ajv.compile({ $ref: `${styleSchema.$id}#/$defs/RenditionDocument` });
  it("accepts the fixture rendition and refuses every broken variant, judged by ajv", () => {
    const validate = verdictValidate;
    for (const c of cases) expect(validate(c.document), `ajv: ${c.name}`).toBe(c.valid);
  });
});

const round5 = (values: readonly number[]): number[] => values.map((v) => Math.round(v * 1e5) / 1e5);
const sorted = <T extends { id: string }>(rows: readonly T[]): T[] => [...rows].sort((a, b) => (a.id < b.id ? -1 : 1));
const lightOf = (document: ModelDocument, view: View, solid: string): number[] => round5(materialOfSolid(document, view, solid).baseColor.slice(0, 3));

const styledScenes = (of: Asset, style: FileStyle): DrawingScene[] =>
  [-35, 35, -145, 145].map((azimuthDeg) => depict(evaluate(of, { kind: "pose", pose: "stand" }, selector, stylingOf(style)), { ...defaultDepictionOptions(style.id, "light-solid", "en", 50, "axonometric"), axonometric: { kind: "free", azimuthDeg, elevationDeg: 20 } }));
const filledIds = (of: Asset, style: FileStyle): string[] =>
  [...new Set(styledScenes(of, style).flatMap((scene) => scene.layers.flatMap((layer) => layer.items.flatMap((item) => (item.kind === "path" && item.fill !== undefined && item.id.startsWith("shape:") ? [item.id.split(":")[1]!] : [])))))].sort();

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "styled-body": {
      subject: async () => {
        await run("styled-body");
        const document = await modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(LIT) });
        const material = (solid: string) => materialOfSolid(document, "light-solid", solid);
        return { projection: sorted(volume.body.map((solid) => ({ id: solid.id, light: lightOf(document, "light-solid", solid.id), dark: lightOf(document, "dark-solid", solid.id), paper: [lightOf(document, "light-line", solid.id), lightOf(document, "dark-line", solid.id)], roughness: material(solid.id).roughness, metallic: material(solid.id).metallic }))) };
      },
    },
    "edges-flat": {
      subject: async () => {
        await run("edges-flat");
        const document = await modelOf(asset, { ...options, view: "light-solid", style: "retro", styling: { style: { ...UNLIT, id: "retro" }, rendition: { ...rendition, style: "retro" } } });
        return { projection: { solidEdgeAlpha: [edgeOf(document, "light-solid").baseColor[3], edgeOf(document, "dark-solid").baseColor[3]], lineEdgeAlpha: edgeOf(document, "light-line").baseColor[3], unlit: [...new Set(volume.body.map((solid) => materialOfSolid(document, "light-solid", solid.id).unlit))] } };
      },
    },
    emissive: {
      subject: async () => {
        await run("emissive");
        const document = await modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(GLOW) });
        return { projection: sorted(volume.body.map((solid) => ({ id: solid.id, emissive: round5(materialOfSolid(document, "light-solid", solid.id).emissive), metallic: materialOfSolid(document, "light-solid", solid.id).metallic }))) };
      },
    },
    "scenes-poses": {
      subject: async () => {
        await run("scenes-poses");
        const styled = await modelOfAsset(asset, { poses: [], clips: [], style: "goofy", styling: stylingOf(LIT) });
        const pose = await modelOf(asset, { scale: 50, poses: "all", clips: ["walk"], view: "light-solid", style: "goofy", styling: stylingOf(LIT) });
        return {
          projection: {
            scenes: styled.scenes!.map((scene) => scene.id),
            bodySolids: styled.solids.filter((solid) => solid.id.startsWith("s50-body-")).map((solid) => solid.id.slice("s50-body-".length)).sort(),
            riddenBones: [...new Set(pose.solids.map((solid) => pose.nodes.find((node) => node.id === solid.node)?.id))].sort(),
            animations: pose.animations.length,
          },
        };
      },
    },
    refusals: {
      subject: async () => {
        await run("refusals");
        return { projection: { modelled: Object.keys(rendition.volumes), codes: ["model-style-missing", "model-style-mismatch", "model-style-mismatch", "model-style-scale-unavailable", "model-scale-unknown", "model-style-scale-unavailable"] } };
      },
    },
    "file-names": {
      subject: async () => {
        await run("file-names");
        return {
          projection: {
            names: [glbName("a", "stand", "realistic"), glbName("a", "stand", "goofy"), modelName("a", "clip", "walk", "retro"), modelName("a", "pose", "stand", "realistic"), fbxName("a", "walk", 50, "light-solid", "manga"), zipName("a", "futuristic"), zipName("a", "realistic")],
            fbxBodyScales: [...new Set(plannedFiles(asset, { style: "goofy", styling: stylingOf(LIT) }).filter((f) => f.kind === "fbx" && ["dark-line", "dark-solid", "light-line", "light-solid"].includes(f.view as string)).map((f) => f.scale))],
          },
        };
      },
    },
    "glb-materials": {
      subject: async () => {
        await run("glb-materials");
        const { parser } = await loadGlb(await writeGlb(asset, { pose: "stand", scales: [50], style: "goofy", styling: stylingOf(GLOW) }));
        const materials = parser.json.materials as { pbrMetallicRoughness: { baseColorFactor: number[]; metallicFactor?: number }; emissiveFactor?: number[] }[];
        const rows = SOLID_COLOURS.map((swatch) => {
          const wanted = linear(GLOW.swatches[swatch]!.light);
          const found = materials.find((m) => m.pbrMetallicRoughness.baseColorFactor.slice(0, 3).every((v, i) => Math.abs(v - wanted[i]!) < 1e-5) && Math.abs((m.pbrMetallicRoughness.metallicFactor ?? 1) - 0.9) < 1e-6)!;
          return { id: swatch, baseColor: round5(found.pbrMetallicRoughness.baseColorFactor.slice(0, 3)), emissive: round5(found.emissiveFactor ?? [0, 0, 0]) };
        });
        const unlit = await writeGlb(asset, { pose: "stand", scales: [50], style: "goofy", styling: stylingOf(UNLIT) });
        return { projection: { swatches: sorted(rows), unlitExtension: JSON.stringify((await loadGlb(unlit)).parser.json.extensionsUsed).includes("KHR_materials_unlit") } };
      },
    },
    "outline-shell": {
      subject: async () => {
        await run("outline-shell");
        const document = await modelOf(asset, { ...options, view: "light-solid", style: "goofy", styling: stylingOf(LIT) });
        return {
          projection: {
            offsetM: [...new Set(document.solids.map((solid) => solid.shell?.offsetM))],
            hullSolids: document.solids.map((solid) => solid.id).sort(),
            hullInk: Object.fromEntries((["light-solid", "dark-solid", "light-line", "dark-line"] as const).map((view) => [view, round5((document.materials.find((m) => m.id === `${view}-hull`)! as Material).baseColor.slice(0, 3))])),
          },
        };
      },
    },
    "cli-batch": {
      subject: async () => {
        await run("cli-batch");
        const base = ["--asset", "sample-figure", "--out", "out", "--language", "en"];
        return { projection: { styles: [parseArguments(["--style", "goofy", ...base, "--format", "glb", "--pose", "stand"]).style, parseArguments(["--style", "retro", ...base, "--format", "model-zip"]).style, parseArguments(["--style", "manga", ...base, "--format", "fbx", "--clip", "walk", "--scale", "50"]).style, parseArguments(["--style", "realistic", ...base, "--format", "model", "--clip", "walk"]).style], unstyled: ["lone-figure"], folder: "goofy" } };
      },
    },
    axonometric: {
      subject: async () => {
        await run("axonometric");
        const scene = depict(evaluate(asset, { kind: "pose", pose: "stand" }, selector, stylingOf(LIT)), { ...defaultDepictionOptions("goofy", "light-solid", "en", 50, "axonometric"), axonometric: { kind: "free", azimuthDeg: -35, elevationDeg: 20 } });
        const edges = scene.layers.flatMap((l) => l.items).flatMap((i) => (i.kind === "path" && i.id.startsWith("edge:") ? [i] : []));
        const lines = depict(evaluate(asset, { kind: "pose", pose: "stand" }, selector, stylingOf(UNLIT)), { ...defaultDepictionOptions("goofy", "light-line", "en", 50, "axonometric"), axonometric: { kind: "free", azimuthDeg: -35, elevationDeg: 20 } });
        return { projection: { edgeInk: [...new Set(edges.map((edge) => edge.stroke!.color))], edgeWidthMm: [...new Set(edges.map((edge) => edge.stroke!.widthMm))], paper: lines.background } };
      },
    },
    "styled-roles": {
      subject: async () => {
        await run("styled-roles");
        const bare: Asset = { ...asset, representations: { ...asset.representations, "50": { ...asset.representations["50"], pens: { ...(asset.representations["50"] as { pens: object }).pens, detail: null } } } as Asset["representations"] };
        return { projection: { withoutRealisticPen: filledIds(bare, LIT), withoutStylePen: filledIds(asset, { ...LIT, pens: { ...LIT.pens, "50": { ...LIT.pens["50"]!, detail: null } } }) } };
      },
    },
    "schema-verdicts": {
      subject: async () => {
        await run("schema-verdicts");
        return { projection: verdictCases.map((c) => ({ name: c.name, valid: verdictValidate(c.document) as boolean })) };
      },
    },
  },
});
