/** 🗺️ Subject of the house layout rules: ajv and the owned rules judge the language-agnostic vectors and the owned geometry measures them; shapely (🐍️.py) is the oracle that must answer alike.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🏠️house-layout/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { LAYOUT_CODES, layoutIssues, layoutMeasures } from "../../🔨️modules/🗂️catalog/🏠️house/🗺️layout/🟦️.ts";

type Operation = { op: "replace" | "remove" | "add"; path: string; value?: unknown };
type Vector = { name: string; patch: Operation[]; schemaValid: boolean; expectCodes: string[] };

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const schema = read("../../🧬️schema/🔣️.json");
const fixture = read("../../🧫️fixtures/🏠️house-layout/🔣️.json") as { house: Asset; vectors: Vector[] };

function step(node: any, segment: string): string | number {
  if (!Array.isArray(node)) return segment;
  if (segment === "-") return node.length;
  if (!segment.startsWith("id=")) return Number(segment);
  const index = node.findIndex((item) => item.id === segment.slice(3));
  if (index < 0) throw new Error(`no element ${segment}`);
  return index;
}

function patch(document: Asset, operations: readonly Operation[]): Asset {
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

function codes(asset: Asset): string[] {
  const issues = layoutIssues(asset, true);
  for (const issue of issues) if (issue.path.length === 0 || issue.message.en.length === 0 || issue.message.de.length === 0) throw new Error(`${issue.code} lacks a path or a bilingual message`);
  return [...new Set(issues.map((issue) => issue.code))].sort();
}

function validator(): (building: unknown) => boolean {
  const ajv = new Ajv({ strict: true, allErrors: true });
  ajv.addSchema(schema);
  return ajv.compile({ $ref: `${schema.$id}#/$defs/Building` }) as (building: unknown) => boolean;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "vector-verdicts": {
      subject: () => {
        const validate = validator();
        return {
          projection: fixture.vectors.map((vector) => {
            const asset = patch(fixture.house, vector.patch);
            const schemaValid = validate(asset.building);
            return { name: vector.name, schemaValid, codes: schemaValid ? codes(asset) : [] };
          }),
        };
      },
    },
    "code-vocabulary": { subject: () => ({ projection: [...LAYOUT_CODES].sort() }) },
    measures: {
      subject: () => ({ projection: fixture.vectors.filter((vector) => vector.schemaValid).map((vector) => ({ name: vector.name, ...layoutMeasures(patch(fixture.house, vector.patch)) })) }),
    },
  },
});
