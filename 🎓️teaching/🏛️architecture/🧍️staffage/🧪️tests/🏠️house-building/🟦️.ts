/** 🏠️ Subject of the house building block: ajv and the owned validator judge the language-agnostic vectors, and python-jsonschema (🐍️.py) is the oracle that must answer alike.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🏠️house-building/🔣️.json — the vectors
 */
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { CATEGORIES } from "../../🧬️schema/🟦️.ts";
import type { AssetDocument, Manifest } from "../../🧬️schema/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { HOUSE_CODES, roofFall } from "../../🔨️modules/🗂️catalog/🏠️house/🟦️.ts";

type Operation = { op: "replace" | "remove" | "add"; path: string; value?: unknown };
type Vector = { name: string; patch: Operation[]; schemaValid: boolean; expectCodes: string[] };

const here = (path: string): URL => new URL(path, import.meta.url);
const read = (path: string) => JSON.parse(readFileSync(here(path), "utf8"));
const schema = read("../../🧬️schema/🔣️.json");
const fixture = read("../../🧫️fixtures/🏠️house-building/🔣️.json") as { base: string; template: Operation[]; vectors: Vector[] };

function step(node: any, segment: string): string | number {
  if (!Array.isArray(node)) return segment;
  if (segment === "-") return node.length;
  if (!segment.startsWith("id=")) return Number(segment);
  const index = node.findIndex((item) => item.id === segment.slice(3));
  if (index < 0) throw new Error(`no element ${segment}`);
  return index;
}

function patch<T>(document: T, operations: readonly Operation[]): T {
  const root: any = structuredClone(document);
  for (const { op, path, value } of operations) {
    const segments = path.split("/").slice(1);
    let node = root.asset;
    for (const segment of segments.slice(0, -1)) node = node[step(node, segment)];
    const key = step(node, segments[segments.length - 1]!);
    if (op === "remove") Array.isArray(node) ? node.splice(key as number, 1) : delete node[key];
    else if (op === "add" && Array.isArray(node)) node.splice(key as number, 0, structuredClone(value));
    else node[key] = structuredClone(value);
  }
  return root;
}

function houseCodes(document: AssetDocument): string[] {
  const issues = validateAsset(document.asset).filter((issue) => (HOUSE_CODES as readonly string[]).includes(issue.code));
  for (const issue of issues) if (issue.path.length === 0 || issue.message.en.length === 0 || issue.message.de.length === 0) throw new Error(`${issue.code} lacks a path or a bilingual message`);
  return [...new Set(issues.map((issue) => issue.code))].sort();
}

const round = (value: number): number => Math.round(value * 1e9) / 1e9;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "vector-verdicts": {
      subject: () => {
        const ajv = new Ajv({ strict: true, allErrors: true });
        ajv.addSchema(schema);
        const validate = ajv.compile({ $ref: `${schema.$id}#/$defs/AssetDocument` });
        const house = patch(read(`../../🧫️fixtures/🏠️house-building/${fixture.base}`) as AssetDocument, fixture.template);
        return {
          projection: fixture.vectors.map((vector) => {
            const document = patch(house, vector.patch);
            return { name: vector.name, schemaValid: validate(document) as boolean, codes: houseCodes(document) };
          }),
        };
      },
    },
    "code-vocabulary": { subject: () => ({ projection: [...HOUSE_CODES].sort() }) },
    "schema-structure": {
      subject: () => ({
        projection: {
          closed: Object.fromEntries(["Building", "BuildingSite", "Storey", "Cantilever", "BuildingPipe", "Court", "ArchitecturalDrawing"].map((name) => [name, schema.$defs[name].additionalProperties === false])),
          buildingRequired: schema.$defs.Asset.required.includes("building"),
          drawingsRequired: schema.$defs.AuthoredRepresentation.required.includes("drawings"),
        },
      }),
    },
    "roof-fall": {
      subject: () => {
        const box = { id: "roof", kind: "box", bone: "b", material: "m", role: "body", tone: 0.5, size: [1, 1, 1] } as const;
        const angle = Math.atan(0.1);
        return { projection: { flat: round(roofFall(box)), sloped: round(roofFall({ ...box, transform: { rotation: [Math.sin(angle / 2), 0, 0, Math.cos(angle / 2)] } })) } };
      },
    },
    "category-contract": {
      subject: () => {
        const manifest = read("../../🗂️catalog/🔣️.json") as Manifest;
        const row = manifest.categories.at(-1)!;
        return {
          projection: {
            last: CATEGORIES.at(-1),
            manifestOrder: JSON.stringify(manifest.categories.map((category) => category.id)) === JSON.stringify(schema.$defs.CategoryId.enum) && JSON.stringify(schema.$defs.CategoryId.enum) === JSON.stringify([...CATEGORIES]),
            row: { id: row.id, emoji: row.emoji, folder: row.folder, title: row.title },
            folderExists: existsSync(fileURLToPath(here(`../../🗂️catalog/${row.folder}`))),
          },
        };
      },
    },
  },
});
