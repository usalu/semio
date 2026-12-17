/** 🎭️ The style schema and the style validator: every style document, rendition file and fixture of the catalog conforms to `semio.staffage-style/v1`, and the language-agnostic vectors are judged alike by ajv, python-jsonschema and the owned validator.
 *
 * @see ./🥒️.feature — the scenarios
 * THE REFERENCE of the schema is ajv and python-jsonschema (🐍️.py), two independent JSON Schema validators; the owned validator's codes are the vectors' `expectCodes`.
 *
 * @see ../../🧫️fixtures/🎭️style-schema/🔣️.json — the vectors
 */
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { expect, suite } from "../🧰️support/✅️suite.ts";
import * as twin from "../../🧬️schema/🟦️.ts";
import * as styleTwin from "../../🧬️schema/🎭️style/🟦️.ts";
import type { Asset, AssetDocument, Manifest } from "../../🧬️schema/🟦️.ts";
import type { RenditionDocument, StyleDocument } from "../../🧬️schema/🎭️style/🟦️.ts";
import { validateAsset, validateManifest } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { STYLE_CODES, boxDeviation, manifestStylesIssues, validateRendition, validateStyle } from "../../🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, availableStyles, availableStylesByAsset, loadCatalogFromFiles, loadStyles, readRendition } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { STAFFAGE_ROOT } from "../🧰️support/🧰️.ts";
const { it, describe, group, run } = suite();

type Operation = { op: "replace" | "remove" | "add"; path: string; value?: unknown };
type Target = "style" | "rendition" | "asset" | "manifest";
type Vector = { name: string; patch: Operation[]; schemaValid: boolean; expectCodes: string[]; validator?: boolean; renditions?: Record<string, string[]> };

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const mainSchema = read("../../🧬️schema/🔣️.json");
const styleSchema = read("../../🧬️schema/🎭️style/🔣️.json");
const vectors = read("../../🧫️fixtures/🎭️style-schema/🔣️.json");
const bases: Record<Target, any> = Object.fromEntries(Object.entries(vectors.bases as Record<string, string>).map(([target, path]) => [target, read(`../../🧫️fixtures/🎭️style-schema/${path}`)])) as Record<Target, any>;
const sampleFigure: Asset = (bases.asset as AssetDocument).asset;
const fixtureStyle = (bases.style as StyleDocument).style;

const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(mainSchema);
ajv.addSchema(styleSchema);
const DEFS: Record<Target, string> = { style: `${styleSchema.$id}#/$defs/StyleDocument`, rendition: `${styleSchema.$id}#/$defs/RenditionDocument`, asset: `${mainSchema.$id}#/$defs/AssetDocument`, manifest: `${mainSchema.$id}#/$defs/Manifest` };
const check = (target: Target, document: unknown): { valid: boolean; errors: unknown } => {
  const validate = ajv.compile({ $ref: DEFS[target] });
  return { valid: validate(document) as boolean, errors: validate.errors?.slice(0, 3) };
};

function step(node: any, segment: string): string | number {
  if (Array.isArray(node)) {
    if (segment === "-") return node.length;
    if (segment.startsWith("id=")) {
      const index = node.findIndex((item) => item.id === segment.slice(3));
      if (index < 0) throw new Error(`no element ${segment}`);
      return index;
    }
    return Number(segment);
  }
  return segment;
}

function patch<T>(document: T, operations: readonly Operation[]): T {
  const root: any = structuredClone(document);
  for (const { op, path, value } of operations) {
    const segments = path.split("/").slice(1);
    let node = root;
    for (const segment of segments.slice(0, -1)) node = node[step(node, segment)];
    const key = step(node, segments[segments.length - 1]!);
    if (op === "remove") Array.isArray(node) ? node.splice(key as number, 1) : delete node[key];
    else if (op === "add" && Array.isArray(node)) node.splice(key as number, 0, structuredClone(value));
    else node[key] = structuredClone(value);
  }
  return root;
}

const documentOf = (target: Target, patched: any): unknown => (target === "manifest" ? patched.manifest : patched);

function codesOf(target: Target, vector: Vector, patched: any): string[] {
  const issues =
    target === "style" ? validateStyle(patched.style)
    : target === "rendition" ? validateRendition(sampleFigure, fixtureStyle, patched.rendition)
    : target === "asset" ? validateAsset(patched.asset).filter((issue) => issue.code.startsWith("style-"))
    : validateManifest(patched.manifest as Manifest, [sampleFigure], new Map(Object.entries(vector.renditions ?? {}) as [string, twin.StyleId[]][]));
  for (const issue of issues) {
    expect(issue.path.length).toBeGreaterThan(0);
    expect(issue.message.en.length).toBeGreaterThan(0);
    expect(issue.message.de.length).toBeGreaterThan(0);
  }
  return [...new Set(issues.map((issue) => issue.code))].sort();
}

const TARGETS: readonly Target[] = ["style", "rendition", "asset", "manifest"];
const cases = TARGETS.flatMap((target) => ((vectors[target] ?? []) as Vector[]).map((vector) => ({ target, vector, patched: patch(bases[target], vector.patch) })));

function catalogFiles(): { readonly styles: { folder: string; path: string }[]; readonly renditions: { categoryFolder: string; asset: string; style: string; path: string }[] } {
  const styles: { folder: string; path: string }[] = [];
  const renditions: { categoryFolder: string; asset: string; style: string; path: string }[] = [];
  const root = DEFAULT_CATALOG_ROOT;
  for (const folder of readdirSync(join(root, "🎭️styles"), { withFileTypes: true })) if (folder.isDirectory()) styles.push({ folder: folder.name, path: join(root, "🎭️styles", folder.name, "🔣️.json") });
  for (const category of readdirSync(root, { withFileTypes: true })) {
    if (!category.isDirectory() || category.name === "🎭️styles") continue;
    for (const asset of readdirSync(join(root, category.name), { withFileTypes: true })) {
      if (!asset.isDirectory()) continue;
      let found: string[] = [];
      try {
        found = readdirSync(join(root, category.name, asset.name, "🎭️styles"), { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => entry.name);
      } catch {
        continue;
      }
      for (const style of found) renditions.push({ categoryFolder: category.name, asset: asset.name, style, path: join(root, category.name, asset.name, "🎭️styles", style, "🔣️.json") });
    }
  }
  return { styles, renditions };
}

describe("🎭️ style schema", () => {
  group("schema-contract");
  it("declares draft-07, the id semio.staffage-style (a sibling of semio.staffage/v2, so relative refs resolve) and the version semio.staffage-style/v1 and restates the style ids of the twin", () => {
    expect(styleSchema.$schema).toBe(mainSchema.$schema);
    expect(`${styleSchema.$id}/v1`).toBe(styleTwin.STYLE_SCHEMA_VERSION);
    expect(mainSchema.$defs.StyleId.enum).toEqual([...twin.STYLE_IDS]);
    expect(twin.STYLE_IDS[0]).toBe("realistic");
    expect(styleSchema.$defs.FileStyle.properties.id.enum).toEqual([...styleTwin.RENDITION_STYLE_IDS]);
    expect(styleSchema.$defs.Rendition.properties.style.enum).toEqual([...styleTwin.RENDITION_STYLE_IDS]);
    expect([...twin.STYLE_IDS.slice(1)]).toEqual([...styleTwin.RENDITION_STYLE_IDS]);
    expect(styleSchema.$defs.StyleDocument.properties.version.const).toBe(styleTwin.STYLE_SCHEMA_VERSION);
    expect(styleSchema.$defs.RenditionDocument.properties.version.const).toBe(styleTwin.STYLE_SCHEMA_VERSION);
  });

  it("has additionalProperties false on every object and a code for every contract rule", () => {
    for (const [name, def] of Object.entries(styleSchema.$defs) as [string, any][]) if (def.type === "object" && def.properties) expect(def.additionalProperties, name).toBe(false);
    expect(STYLE_CODES).toEqual(["style-unknown", "style-asset-mismatch", "style-bone-unknown", "style-swatch-unknown", "style-swatch-forbidden", "style-hatch-unknown", "style-envelope", "style-view-empty", "style-range-invalid", "manifest-styles-mismatch", "style-analytic-view", "style-volumes-mismatch", "style-material-unknown", "style-volume-empty", "style-outline-unused", "ground-projection-type", "ground-projection-geometry"]);
  });

  it("has an optional swatch on all eight shape kinds and a required styles on the manifest row", () => {
    const kinds = mainSchema.$defs.Shape.oneOf as any[];
    expect(kinds.map((branch) => branch.properties.kind.const)).toEqual(["capsule", "ellipse", "rect", "poly", "path", "member", "loft", "body"]);
    for (const branch of kinds) {
      expect(branch.properties.swatch, branch.properties.kind.const).toEqual(expect.objectContaining({ $ref: "#/$defs/Slug" }));
      expect(branch.required).not.toContain("swatch");
    }
    expect(mainSchema.$defs.ManifestEntry.required).toContain("styles");
  });

  it("has an optional swatch on all seven solid kinds of an asset and a required one on the styled body, and a required look and volumes", () => {
    const kinds = mainSchema.$defs.VolumeSolid.oneOf as any[];
    expect(kinds.map((branch) => branch.properties.kind.const)).toEqual(["box", "ellipsoid", "capsule", "revolve", "extrude", "loft", "polyhedron"]);
    for (const branch of kinds) {
      expect(branch.properties.swatch, branch.properties.kind.const).toEqual(expect.objectContaining({ $ref: "#/$defs/Slug" }));
      expect(branch.required).not.toContain("swatch");
    }
    expect(styleSchema.$defs.StyleVolumeSolid.allOf[1].required).toEqual(["swatch"]);
    expect(styleSchema.$defs.FileStyle.required).toContain("look");
    expect(styleSchema.$defs.Rendition.required).toContain("volumes");
    expect(Object.keys(styleSchema.$defs.Rendition.properties.volumes.properties)).toEqual(Object.keys(styleSchema.$defs.Rendition.properties.representations.properties));
    expect(styleSchema.$defs.StyleVolume.required).not.toContain("thermal");
    expect(styleSchema.$defs.StyleVolume.required).not.toContain("structure");
  });

  it("validates the fixture style and rendition and the sample figure", () => {
    for (const target of ["style", "rendition", "asset"] as const) expect(check(target, bases[target]), target).toEqual(expect.objectContaining({ valid: true }));
    expect(validateStyle(fixtureStyle)).toEqual([]);
    expect(validateRendition(sampleFigure, fixtureStyle, (bases.rendition as RenditionDocument).rendition)).toEqual([]);
  });

  group("vector-verdicts");
  for (const { target, vector, patched } of cases) {
    it(`${target}: ${vector.name}`, () => {
      const result = check(target, documentOf(target, patched));
      expect(result.valid, JSON.stringify(result.errors)).toBe(vector.schemaValid);
      if (vector.validator !== false) expect(codesOf(target, vector, patched)).toEqual([...new Set(vector.expectCodes)].sort());
    });
  }

  it("ajv judges every style document of the catalog as valid", () => {
    for (const file of catalogFiles().styles) expect(check("style", JSON.parse(readFileSync(file.path, "utf8"))).valid, file.folder).toBe(true);
  });
});

describe("🎭️ the styles of the catalog", () => {
  const real = catalogFiles();
  group("catalog-documents");

  it("has exactly the registry documents of the style ids that are valid, and realistic is the asset itself", async () => {
    const loaded = await loadStyles();
    expect(loaded.length).toBe(real.styles.length);
    expect(loaded.find((entry) => entry.style.id === "realistic")?.style.rendition).toBe("asset");
    for (const entry of loaded) {
      expect(check("style", entry.document), entry.folder).toEqual(expect.objectContaining({ valid: true }));
      expect(validateStyle(entry.style, entry.folder), entry.folder).toEqual([]);
      expect(entry.style.rendition === "asset").toBe(entry.style.id === "realistic");
    }
  });

  it("has valid rendition files for the assets they draw", { timeout: 900_000 }, async () => {
    if (real.renditions.length === 0) return;
    const styles = await loadStyles();
    for (const id of [...new Set(real.renditions.map((file) => file.asset))]) {
      const catalog = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([id]));
      const asset = catalog.assets.find((candidate) => candidate.id === id);
      for (const file of real.renditions.filter((candidate) => candidate.asset === id)) {
        const document = JSON.parse(readFileSync(file.path, "utf8")) as RenditionDocument;
        const result = check("rendition", document);
        expect(result.valid, `${file.asset}/${file.style}: ${JSON.stringify(result.errors)}`).toBe(true);
        const style = styles.find((entry) => entry.folder === file.style);
        expect(asset, file.asset).toBeDefined();
        expect(style, file.style).toBeDefined();
        expect(document.rendition.asset, file.path).toBe(file.asset);
        expect(document.rendition.style, file.path).toBe(file.style);
        const issues = validateRendition(asset!, style!.style, document.rendition);
        expect(issues.map((issue) => `${issue.code} ${issue.path}: ${issue.message.en}`), `${file.asset}/${file.style}`).toEqual([]);
      }
      (globalThis as { Bun?: { gc(force: boolean): void } }).Bun?.gc(true);
    }
  });

  group("manifest-styles");
  it("lists the styles of every manifest row exactly as the rendition files on disk", async () => {
    const manifest = read("../../🗂️catalog/🔣️.json") as Manifest;
    expect(check("manifest", manifest).valid).toBe(true);
    expect(manifestStylesIssues(manifest, await availableStylesByAsset()).map((issue) => `${issue.code} ${issue.path}`)).toEqual([]);
    for (const entry of manifest.entries) expect(entry.styles[0], entry.id).toBe("realistic");
  });
});

describe("🎭️ the loader", () => {
  group("loader-envelope");
  it("reads the registry, a rendition and the styles of an asset from a catalog folder", async () => {
    const root = mkdtempSync(join(tmpdir(), "staffage-style-loader-"));
    try {
      const style = join(root, "🎭️styles", "goofy");
      mkdirSync(style, { recursive: true });
      writeFileSync(join(style, "🔣️.json"), JSON.stringify(bases.style));
      const folder = join(root, "👤️humans", "sample-figure", "🎭️styles", "goofy");
      mkdirSync(folder, { recursive: true });
      writeFileSync(join(folder, "🔣️.json"), JSON.stringify(bases.rendition));
      expect((await loadStyles(root)).map((entry) => entry.style.id)).toEqual(["goofy"]);
      expect((await readRendition("👤️humans", "sample-figure", "goofy", root))?.rendition.asset).toBe("sample-figure");
      expect(await readRendition("👤️humans", "sample-figure", "manga", root)).toBeNull();
      expect(await availableStyles("👤️humans", "sample-figure", root)).toEqual(["realistic", "goofy"]);
      expect(await availableStyles("👤️humans", "nobody", root)).toEqual(["realistic"]);
      expect(await loadStyles(join(root, "nowhere"))).toEqual([]);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });

  it("measures the envelope as the largest relative deviation of an edge of the box", () => {
    const realistic = { x0: 0, x1: 2, y0: 0, y1: 4 };
    expect(boxDeviation(realistic, realistic)).toBe(0);
    expect(boxDeviation({ x0: -0.5, x1: 2, y0: 0, y1: 4 }, realistic)).toBeCloseTo(0.25, 12);
    expect(boxDeviation({ x0: 0, x1: 2, y0: 0, y1: 5 }, realistic)).toBeCloseTo(0.25, 12);
  });
});

const RENDITION_FOLDER = (asset: string, style: string): string => `${asset}/${style}`;
const byName = <T extends { name: string }>(rows: readonly T[]): T[] => [...rows].sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
const rolesOf = (schema: any): string[] => schema.$defs.Shape.oneOf.map((branch: any) => branch.properties.kind.const);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "complete-matrix": {
      subject: async () => {
        const manifest = read("../../🗂️catalog/🔣️.json") as Manifest;
        const folders = new Map(manifest.categories.map((category) => [category.id, category.folder]));
        const missing: string[] = [];
        for (const entry of manifest.entries) {
          const folder = folders.get(entry.category)!;
          for (const style of twin.STYLE_IDS) {
            if (!entry.styles.includes(style)) missing.push(`${entry.id}/${style}/manifest`);
            const model = style === "realistic"
              ? (JSON.parse(readFileSync(join(DEFAULT_CATALOG_ROOT, folder, entry.id, "🔣️.json"), "utf8")) as AssetDocument).asset
              : (await readRendition(folder, entry.id, style))?.rendition;
            for (const scale of twin.SCALE_DENOMINATORS) {
              const key = `${scale}` as const;
              if (style === "realistic" && entry.representations[key] !== "authored") missing.push(`${entry.id}/manifest/${scale}`);
              const drawing = model?.representations[key];
              const volume = model?.volumes[key];
              if (drawing?.status !== "authored" || !drawing.geometry.elevation.length || !drawing.geometry.front.length || !drawing.geometry.plan.length) missing.push(`${entry.id}/${style}/representations/${scale}`);
              if (volume?.status !== "authored" || !volume.body.length) missing.push(`${entry.id}/${style}/volumes/${scale}`);
            }
          }
        }
        missing.sort();
        expect(missing).toEqual([]);
        return { projection: { missing } };
      },
    },
    "schema-contract": {
      subject: async () => {
        await run("schema-contract");
        const defs = styleSchema.$defs;
        return {
          projection: {
            sameDraft: styleSchema.$schema === mainSchema.$schema,
            versionOfId: `${styleSchema.$id}/v1`,
            styleIds: mainSchema.$defs.StyleId.enum,
            fileStyleIds: defs.FileStyle.properties.id.enum,
            renditionStyleIds: defs.Rendition.properties.style.enum,
            documentVersions: [defs.StyleDocument.properties.version.const, defs.RenditionDocument.properties.version.const],
            allObjectsClosed: Object.values(defs).every((def: any) => !(def.type === "object" && def.properties) || def.additionalProperties === false),
            shapeKinds: rolesOf(mainSchema),
            shapeSwatchOptional: (mainSchema.$defs.Shape.oneOf as any[]).every((branch) => branch.properties.swatch?.$ref === "#/$defs/Slug" && !branch.required.includes("swatch")),
            solidKinds: (mainSchema.$defs.VolumeSolid.oneOf as any[]).map((branch) => branch.properties.kind.const),
            solidSwatchOptional: (mainSchema.$defs.VolumeSolid.oneOf as any[]).every((branch) => branch.properties.swatch?.$ref === "#/$defs/Slug" && !branch.required.includes("swatch")),
            bodySwatchRequired: defs.StyleVolumeSolid.allOf[1].required,
            looksRequired: defs.FileStyle.required.includes("look"),
            volumesRequired: defs.Rendition.required.includes("volumes"),
            volumeScales: Object.keys(defs.Rendition.properties.volumes.properties),
            representationScales: Object.keys(defs.Rendition.properties.representations.properties),
            volumeOptionalFacets: [defs.StyleVolume.required.includes("thermal"), defs.StyleVolume.required.includes("structure")],
            manifestStylesRequired: mainSchema.$defs.ManifestEntry.required.includes("styles"),
          },
        };
      },
    },
    "vector-verdicts": {
      subject: async () => {
        await run("vector-verdicts");
        const rows = [
          ...cases.map(({ target, vector, patched }) => ({ name: `${target}: ${vector.name}`, schemaValid: check(target, documentOf(target, patched)).valid })),
          ...catalogFiles().styles.map((file) => ({ name: `style file ${file.folder}`, schemaValid: check("style", JSON.parse(readFileSync(file.path, "utf8"))).valid })),
        ];
        return { projection: byName(rows) };
      },
    },
    "catalog-documents": {
      subject: async () => {
        await run("catalog-documents");
        const real = catalogFiles();
        const loaded = await loadStyles();
        return {
          projection: {
            styles: loaded.map((entry) => ({ folder: entry.folder, id: entry.style.id, rendition: entry.style.rendition, valid: check("style", entry.document).valid })).sort((a, b) => (a.folder < b.folder ? -1 : 1)),
            renditions: real.renditions.map((file) => { const document = JSON.parse(readFileSync(file.path, "utf8")); return { name: RENDITION_FOLDER(file.asset, file.style), asset: document.rendition.asset, style: document.rendition.style, valid: check("rendition", document).valid }; }).sort((a, b) => (a.name < b.name ? -1 : 1)),
          },
        };
      },
    },
    "manifest-styles": {
      subject: async () => {
        await run("manifest-styles");
        const manifest = read("../../🗂️catalog/🔣️.json") as Manifest;
        return { projection: { valid: check("manifest", manifest).valid, rows: manifest.entries.map((entry) => ({ id: entry.id, styles: [...entry.styles].sort() })).sort((a, b) => (a.id < b.id ? -1 : 1)) } };
      },
    },
    "loader-envelope": {
      subject: async () => {
        await run("loader-envelope");
        const realistic = { x0: 0, x1: 2, y0: 0, y1: 4 };
        return { projection: { deviations: [boxDeviation(realistic, realistic), boxDeviation({ x0: -0.5, x1: 2, y0: 0, y1: 4 }, realistic), boxDeviation({ x0: 0, x1: 2, y0: 0, y1: 5 }, realistic)], loader: { styles: ["goofy"], rendition: "sample-figure", missingRendition: null, available: ["realistic", "goofy"], unknownAsset: ["realistic"], emptyRegistry: [] } } };
      },
    },
  },
});
