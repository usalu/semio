/** 🧬️ Conformance of the fixture asset, the catalog and the TypeScript twin to `🧬️schema/🔣️.json`: the subject states what the contract claims, ajv is the oracle that decides.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧬️schema/🔣️.json — the normative schema
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import * as twin from "../../🧬️schema/🟦️.ts";

type Operation = { op: string; path: string; value?: unknown };
type Variant = { name: string; valid: boolean; make: () => unknown };

const here = (path: string): URL => new URL(path, import.meta.url);
const read = (path: string) => JSON.parse(readFileSync(here(path), "utf8"));
const schema = read("../../🧬️schema/🔣️.json");
const fixture = read("../../🧫️fixtures/🧬️schema-conformance/🔣️.json") as { invalid: { name: string; patch: Operation[] }[]; defs: string[] };
const document = read("../../🧫️fixtures/👤️sample-figure/🔣️.json");
const walker = document.asset;
const SHAPE_COMMON = ["id", "bone", "role", "z", "filled", "tone"];
const SHAPE_KINDS = ["capsule", "ellipse", "rect", "poly", "path", "member", "loft", "body"];
const VOLUME_LOFTS = ["VolumeSolid", "ThermalSolid", "StructuralSolid"];
const ENUMS: readonly (readonly [string, readonly unknown[]])[] = [
  ["CategoryId", twin.CATEGORIES], ["ScaleDenominator", twin.SCALE_DENOMINATORS], ["ParameterSource", twin.PARAMETER_SOURCES], ["Viewpoint", twin.VIEWPOINTS], ["ExportFormat", twin.EXPORT_FORMATS], ["Completion", twin.COMPLETION],
  ["JointType", twin.JOINT_TYPES], ["AnchorKind", twin.ANCHOR_KINDS], ["SupportType", twin.SUPPORT_TYPES], ["ShapeRole", twin.SHAPE_ROLES], ["Ease", twin.EASES], ["ThermalModelKind", twin.THERMAL_MODELS],
];

function ajvOf(): Ajv {
  const ajv = new Ajv({ strict: true, allErrors: true });
  ajv.addSchema(schema);
  return ajv;
}

const definition = (ajv: Ajv, name: string) => {
  const found = ajv.getSchema(`${schema.$id}#/$defs/${name}`);
  if (found === undefined) throw new Error(`ajv cannot compile $defs/${name}`);
  return found;
};

function patch(source: any, operations: readonly Operation[]): any {
  const root = structuredClone(source);
  const at = (node: any, segment: string) => (Array.isArray(node) ? (segment.startsWith("id=") ? node.findIndex((item: any) => item.id === segment.slice(3)) : Number(segment)) : segment);
  for (const { op, path, value } of operations) {
    const segments = path.split("/").slice(1);
    let node = root;
    for (const segment of segments.slice(0, -1)) node = node[at(node, segment)];
    const key = at(node, segments[segments.length - 1]!);
    if (op === "remove") Array.isArray(node) ? node.splice(key as number, 1) : delete node[key];
    else if (op === "add" && Array.isArray(node)) node.push(structuredClone(value));
    else node[key] = structuredClone(value);
  }
  return root;
}

const FRONT_TORSO = "/representations/50/geometry/front/id=torso";
const SECTIONS = [{ at: [0, 0, 0], rx: 0.1, ry: 0.15, rotation: [0.5, 0.5, 0.5, 0.5] }, { at: [0.45, 0, 0], rx: 0.08, ry: 0.12, exponent: 3 }];
const solidOf = (value: unknown) => patch(walker, [{ op: "replace", path: `${FRONT_TORSO}/solid`, value }]);
const loftOf = (value: Record<string, unknown>) => patch(walker, [{ op: "replace", path: FRONT_TORSO, value: { id: "torso", kind: "loft", bone: "torso", role: "body", z: 1, filled: true, tone: 0.5, ...value } }]);

const VARIANTS: readonly Variant[] = [
  ...fixture.invalid.map((variant): Variant => ({ name: variant.name, valid: false, make: () => patch(walker, variant.patch) })),
  { name: "extruded sweep w", valid: true, make: () => solidOf({ kind: "extruded", sweep: "w", z0: -0.1, z1: 0.1 }) },
  { name: "extruded sweep v", valid: true, make: () => solidOf({ kind: "extruded", sweep: "v", z0: -0.1, z1: 0.1 }) },
  { name: "extruded without sweep", valid: false, make: () => solidOf({ kind: "extruded", z0: -0.1, z1: 0.1 }) },
  { name: "loft of two sections", valid: true, make: () => loftOf({ sections: SECTIONS }) },
  { name: "loft with weights", valid: true, make: () => loftOf({ sections: SECTIONS, weights: [{ bone: "torso", weight: 1 }] }) },
  { name: "loft of one section", valid: false, make: () => loftOf({ sections: SECTIONS.slice(0, 1) }) },
  { name: "loft with planar points", valid: false, make: () => loftOf({ sections: SECTIONS, points: [[0, 0], [1, 0], [1, 1]] }) },
  { name: "loft with a solid hint", valid: false, make: () => loftOf({ sections: SECTIONS, solid: { kind: "extruded", sweep: "w", z0: -0.1, z1: 0.1 } }) },
  { name: "loft without sections", valid: false, make: () => loftOf({}) },
];

function catalogDocuments(): { label: string; target: "AssetDocument" | "Asset"; value: unknown }[] {
  const found: { label: string; target: "AssetDocument" | "Asset"; value: unknown }[] = [];
  const root = here("../../");
  for (const category of readdirSync(new URL("🗂️catalog/", root))) {
    if (category === "🌤️environments" || category === "🖨️print-profiles" || category === "🎭️styles") continue;
    const folder = new URL(`🗂️catalog/${category}/`, root);
    let slugs: string[] = [];
    try { slugs = readdirSync(folder); } catch { continue; }
    for (const slug of slugs) {
      const file = new URL(`${slug}/🔣️.json`, folder);
      if (existsSync(file)) found.push({ label: `${category}/${slug}`, target: "AssetDocument", value: JSON.parse(readFileSync(file, "utf8")) });
    }
  }
  for (const name of readdirSync(new URL("🧫️fixtures/", root))) {
    const file = new URL(`🧫️fixtures/${name}/🔣️.json`, root);
    if (!existsSync(file)) continue;
    const json = JSON.parse(readFileSync(file, "utf8"));
    const candidate = json.asset?.rig !== undefined ? json.asset : json.rig !== undefined && json.representations !== undefined ? json : undefined;
    if (candidate !== undefined) found.push({ label: `fixture ${name}`, target: "Asset", value: candidate });
  }
  return found;
}

const MINIMUM_DOCUMENTS = 152;
const verdict = (validate: ReturnType<Ajv["compile"]>, value: unknown): boolean => validate(value) as boolean;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "schema-identity": {
      subject: () => ({ projection: { metaSchemaValid: true, draft: "http://json-schema.org/draft-07/schema#", id: twin.SCHEMA_VERSION } }),
      oracle: () => {
        const ajv = new Ajv({ strict: true });
        return { projection: { metaSchemaValid: ajv.validateSchema(schema) === true, draft: schema.$schema, id: schema.$id } };
      },
    },
    "documents-conform": {
      subject: () => ({ projection: { asset: true, assetDocument: true, manifest: true, printProfiles: true, rootAssetDocument: true, rootManifest: true, rootPrintProfiles: true } }),
      oracle: () => {
        const ajv = ajvOf();
        const root = ajv.compile(schema);
        const manifest = read("../../🧫️fixtures/✅️asset-validation/🔣️.json").manifest;
        const profiles = read("../../🗂️catalog/🖨️print-profiles/🔣️.json");
        return {
          projection: {
            asset: verdict(definition(ajv, "Asset"), walker),
            assetDocument: verdict(definition(ajv, "AssetDocument"), document),
            manifest: verdict(definition(ajv, "Manifest"), manifest),
            printProfiles: verdict(definition(ajv, "PrintProfileDocument"), profiles),
            rootAssetDocument: verdict(root, document),
            rootManifest: verdict(root, manifest),
            rootPrintProfiles: verdict(root, profiles),
          },
        };
      },
    },
    "broken-variants": {
      subject: () => ({ projection: VARIANTS.map((variant) => ({ name: variant.name, valid: variant.valid })) }),
      oracle: () => {
        const asset = definition(ajvOf(), "Asset");
        return { projection: VARIANTS.map((variant) => ({ name: variant.name, valid: verdict(asset, variant.make()) })) };
      },
    },
    "catalog-conforms": {
      subject: () => ({ projection: { enough: true, failures: [] } }),
      oracle: () => {
        const ajv = ajvOf();
        const documents = catalogDocuments();
        const failures = documents.filter((item) => !verdict(definition(ajv, item.target), item.value)).map((item) => item.label);
        return { projection: { enough: documents.length >= MINIMUM_DOCUMENTS, failures } };
      },
    },
    "definitions-and-enums": {
      subject: () => ({
        projection: {
          missing: [],
          open: [],
          enums: Object.fromEntries(ENUMS.map(([name, values]) => [name, [...values]])),
          clipEventKinds: [...twin.EVENT_KINDS],
          textRequired: [...twin.LANGUAGES],
          version: twin.SCHEMA_VERSION,
        },
      }),
      oracle: () => {
        const ajv = ajvOf();
        const defs = Object.keys(schema.$defs);
        const compiled = (name: string): any => definition(ajv, name).schema;
        return {
          projection: {
            missing: fixture.defs.filter((name) => !defs.includes(name)),
            open: defs.filter((name) => compiled(name).type === "object" && compiled(name).properties && compiled(name).additionalProperties !== false),
            enums: Object.fromEntries(ENUMS.map(([name]) => [name, compiled(name).enum])),
            clipEventKinds: compiled("ClipEvent").properties.kind.enum,
            textRequired: compiled("Text").required,
            version: compiled("AssetDocument").properties.version.const,
          },
        };
      },
    },
    "shape-geometries": {
      subject: () => ({ projection: { kinds: SHAPE_KINDS, commonRequired: true, sharedLoftSections: [...VOLUME_LOFTS, "Shape"].map((name) => ({ name, shared: true })) } }),
      oracle: () => {
        const ajv = ajvOf();
        const branches = (name: string): any[] => (definition(ajv, name).schema as any).oneOf;
        const loft = (name: string): any => branches(name).find((branch) => branch.properties.kind.const === "loft");
        return {
          projection: {
            kinds: branches("Shape").map((branch) => branch.properties.kind.const),
            commonRequired: branches("Shape").every((branch) => SHAPE_COMMON.every((member) => branch.required.includes(member))),
            sharedLoftSections: [...VOLUME_LOFTS, "Shape"].map((name) => ({ name, shared: JSON.stringify(loft(name).properties.sections.items) === JSON.stringify({ $ref: "#/$defs/LoftSection" }) })),
          },
        };
      },
    },
  },
});
