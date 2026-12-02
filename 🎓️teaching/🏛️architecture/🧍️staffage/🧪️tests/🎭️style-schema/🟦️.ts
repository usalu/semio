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
import { describe, expect, it } from "vitest";
import * as twin from "../../🧬️schema/🟦️.ts";
import * as styleTwin from "../../🧬️schema/🎭️style/🟦️.ts";
import type { Asset, AssetDocument, Manifest } from "../../🧬️schema/🟦️.ts";
import type { RenditionDocument, StyleDocument } from "../../🧬️schema/🎭️style/🟦️.ts";
import { validateAsset, validateManifest } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { STYLE_CODES, boxDeviation, manifestStylesIssues, validateRendition, validateStyle } from "../../🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, availableStyles, availableStylesByAsset, loadCatalogFromFiles, loadStyles, readRendition } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { STAFFAGE_ROOT, requireTool } from "../🧰️support/🧰️.ts";
import { python } from "../🧰️support/🐍️.ts";
requireTool("uv");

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
const PYTHON_TARGET: Record<Target, string> = { style: "StyleDocument", rendition: "RenditionDocument", asset: "main:AssetDocument", manifest: "main:Manifest" };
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

  for (const { target, vector, patched } of cases) {
    it(`${target}: ${vector.name}`, () => {
      const result = check(target, documentOf(target, patched));
      expect(result.valid, JSON.stringify(result.errors)).toBe(vector.schemaValid);
      if (vector.validator !== false) expect(codesOf(target, vector, patched)).toEqual([...new Set(vector.expectCodes)].sort());
    });
  }

  it("python-jsonschema agrees with ajv and with every vector", { timeout: 300_000 }, () => {
    const directory = mkdtempSync(join(tmpdir(), "staffage-style-schema-"));
    try {
      const input = join(directory, "cases.json");
      const real = catalogFiles();
      const files = [
        ...real.styles.map((file) => ({ name: `style file ${file.folder}`, target: "style" as Target, document: JSON.parse(readFileSync(file.path, "utf8")) })),
        ...real.renditions.map((file) => ({ name: `rendition file ${file.asset}/${file.style}`, target: "rendition" as Target, document: JSON.parse(readFileSync(file.path, "utf8")) })),
      ];
      const listed = [...cases.map(({ target, vector, patched }) => ({ name: `${target}: ${vector.name}`, target, document: documentOf(target, patched), expected: vector.schemaValid })), ...files.map((file) => ({ ...file, expected: true }))];
      writeFileSync(input, JSON.stringify({ schemas: { main: join(STAFFAGE_ROOT, "🧬️schema/🔣️.json"), style: join(STAFFAGE_ROOT, "🧬️schema/🎭️style/🔣️.json") }, cases: listed.map(({ name, target, document }) => ({ name, target: PYTHON_TARGET[target], document })) }));
      const reference = JSON.parse(python(join(STAFFAGE_ROOT, "🧪️tests/🎭️style-schema/🐍️.py"), "schema", [input])) as Record<string, { valid: boolean; errors: string[] }>;
      for (const entry of listed) {
        expect(reference[entry.name]!.valid, `${entry.name}: ${JSON.stringify(reference[entry.name]!.errors)}`).toBe(entry.expected);
        expect(check(entry.target, entry.document).valid, entry.name).toBe(entry.expected);
      }
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  });
});

describe("🎭️ the styles of the catalog", () => {
  const real = catalogFiles();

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
    const catalog = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(real.renditions.map((file) => file.asset)));
    for (const file of real.renditions) {
      const document = JSON.parse(readFileSync(file.path, "utf8")) as RenditionDocument;
      const result = check("rendition", document);
      expect(result.valid, `${file.asset}/${file.style}: ${JSON.stringify(result.errors)}`).toBe(true);
      const asset = catalog.assets.find((candidate) => candidate.id === file.asset);
      const style = styles.find((entry) => entry.folder === file.style);
      expect(asset, file.asset).toBeDefined();
      expect(style, file.style).toBeDefined();
      expect(document.rendition.asset, file.path).toBe(file.asset);
      expect(document.rendition.style, file.path).toBe(file.style);
      const issues = validateRendition(asset!, style!.style, document.rendition);
      expect(issues.map((issue) => `${issue.code} ${issue.path}: ${issue.message.en}`), `${file.asset}/${file.style}`).toEqual([]);
    }
  });

  it("lists the styles of every manifest row exactly as the rendition files on disk", async () => {
    const manifest = read("../../🗂️catalog/🔣️.json") as Manifest;
    expect(check("manifest", manifest).valid).toBe(true);
    expect(manifestStylesIssues(manifest, await availableStylesByAsset()).map((issue) => `${issue.code} ${issue.path}`)).toEqual([]);
    for (const entry of manifest.entries) expect(entry.styles[0], entry.id).toBe("realistic");
  });
});

describe("🎭️ the loader", () => {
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
