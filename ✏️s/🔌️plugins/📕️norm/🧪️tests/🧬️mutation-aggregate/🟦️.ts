/** 🧺️ Every native mutation leaf remains reachable through its strict schema aggregate. */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { describe, expect, runLaws, test } from "../🧰️law-harness/🟦️.ts";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import vectors from "../🧫️fixtures/🧬️mutation-aggregate/🔣️.json" with { type: "json" };

const read = (path: string): any => JSON.parse(readFileSync(path, "utf8"));
const branchOracle = semioSchemaAjvV1({ strict: true, allErrors: true }).compile(vectors.externalBranch);
const schemaOracle = semioSchemaAjvV1({ strict: true, allErrors: true });
const listOracle = semioSchemaAjvV1({ strict: false, allErrors: true });

function requiredProperties(node: any, path: string): void {
  if (node === null || typeof node !== "object") return;
  if (node.additionalProperties === false && node.patternProperties === undefined) {
    for (const field of node.required ?? []) expect(Object.hasOwn(node.properties ?? {}, field), `${path}/required/${field}`).toBe(true);
  }
  for (const [field, value] of Object.entries(node)) if (typeof value === "object") requiredProperties(value, `${path}/${field}`);
}

const spelledList = { python: /^KINDS\s*=\s*\[(.*?)^\]/ms, rust: /^const KINDS: &\[&str\] = &\[(.*?)^\];/ms } as const;

/** 🕳️ The kinds a mutation comparison case leaves out, per feature outline that names kinds and per kind list an implementation spells out. */
export function uncompared(kinds: readonly string[], comparison: { feature: string; python?: string; rust?: string }): Record<string, string[]> {
  const outlines = comparison.feature.split(/^\s*Scenario Outline:/m).slice(1).map(block => [block.split("\n")[0]!.trim(), [...block.matchAll(/^\s*\|\s*([a-z0-9-]+)\s*\|/gm)].map(row => row[1]!)] as const);
  const named: [string, readonly string[]][] = outlines.filter(([, rows]) => rows.some(row => kinds.includes(row))).map(([title, rows]) => [title, rows]);
  if (named.length === 0) named.push(["feature", []]);
  for (const language of ["python", "rust"] as const) {
    const list = spelledList[language].exec(comparison[language] ?? "");
    if (list) named.push([language, [...list[1]!.matchAll(/"([a-z0-9-]+)"/g)].map(entry => entry[1]!)]);
  }
  return Object.fromEntries(named.map(([where, listed]) => [where, kinds.filter(kind => !listed.includes(kind))] as const).filter(([, missing]) => missing.length > 0));
}

const leafFolders = (root: string) => readdirSync(root, { withFileTypes: true }).filter(entry => entry.isDirectory() && existsSync(join(root, entry.name, "🧬️schema/🔣️.json"))).map(entry => join(root, entry.name));

describe("norm mutation aggregates", () => {
  test("comparison vectors report exactly the kinds a case leaves out", () => {
    for (const vector of vectors.comparisons) {
      const missing = uncompared(vector.kinds, vector);
      expect(missing, vector.name).toEqual(vector.missing);
      const covers = listOracle.compile({ type: "array", allOf: vector.kinds.map(kind => ({ contains: { const: kind } })) });
      expect(covers(vector.compared), `${vector.name}: ${JSON.stringify(listOracle.errors)}`).toBe(Object.keys(vector.missing).length === 0);
    }
  });
  for (const artifact of vectors.artifacts) {
    test(`${artifact} facets have satisfiable required properties`, () => {
      const root = join(import.meta.dirname, "../../🗿️artifacts", artifact, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
      for (const facet of vectors.facets) {
        const schema = read(join(root, facet));
        expect(schemaOracle.validateSchema(schema), `${artifact}/${facet}: ${JSON.stringify(schemaOracle.errors)}`).toBe(true);
        requiredProperties(schema, `${artifact}/${facet}`);
      }
    }, 120000);
    test(`${artifact} exposes every leaf exactly once`, () => {
      const root = join(import.meta.dirname, "../../🗿️artifacts", artifact, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations");
      const leaves = readdirSync(root, { withFileTypes: true }).filter(entry => entry.isDirectory()).flatMap(entry => {
        try { return [read(join(root, entry.name, "🧬️schema/🔣️.json"))]; }
        catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return []; throw error; }
      });
      const aggregate = read(join(root, "🔣️.json"));
      const refs = aggregate.oneOf.map((branch: any) => {
        if (vectors.internallyTagged.includes(artifact)) {
          expect(typeof branch.$ref).toBe("string");
          const leaf = leaves.find(leaf => leaf.$id === branch.$ref);
          expect(typeof leaf?.properties?.mutation?.const).toBe("string");
          expect(leaf?.required).toContain("mutation");
          return branch.$ref;
        }
        expect(branchOracle(branch), JSON.stringify(branchOracle.errors)).toBe(true);
        expect(branch.required).toEqual(Object.keys(branch.properties));
        const [name, payload] = Object.entries(branch.properties)[0] as [string, { $ref: string }];
        expect(leaves.find(leaf => leaf.$id === payload.$ref)?.title).toBe(name);
        return payload.$ref;
      });
      expect(refs.length).toBeGreaterThan(0);
      expect(new Set(refs).size).toBe(refs.length);
      expect([...refs].sort()).toEqual(leaves.map(leaf => leaf.$id).sort());
    }, 120000);
    test(`${artifact} compares every kind`, () => {
      const subset = join(import.meta.dirname, "../../🗿️artifacts", artifact, "🏅️standards/🔖️1/🪆️subsets/✳️any");
      const kinds = leafFolders(join(subset, "🧬️schema/🧬️mutations")).map(leaf => read(join(leaf, "🔣️.json")).semanticKind as string);
      const cases = readdirSync(join(subset, "🧪️tests")).filter(name => name.includes("mutate-"));
      expect(cases.length).toBe(1);
      const source = (file: string) => existsSync(join(subset, "🧪️tests", cases[0]!, file)) ? readFileSync(join(subset, "🧪️tests", cases[0]!, file), "utf8") : undefined;
      expect(uncompared(kinds, { feature: source("🥒️.feature")!, python: source("🐍️.py"), rust: source("🦀️.rs") })).toEqual({});
    }, 120000);
  }
});

const lawPrefix = "norm mutation aggregates";

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "validate-document-and-diff-schema-requirements": { subject: () => runLaws(vectors.artifacts.map((artifact) => `${lawPrefix} ${artifact} facets`)) },
    "compare-every-native-kind": {
      subject: (ctx) => {
        const artifact = vectors.artifacts.find((name) => name.endsWith(ctx.row()));
        if (artifact === undefined) throw new Error(`the row ${ctx.row()} names no artifact of the mutation-aggregate fixture`);
        return runLaws([`${lawPrefix} comparison vectors`, `${lawPrefix} ${artifact} compares every kind`]);
      },
    },
    "admit-every-native-leaf-exactly-once": {
      subject: (ctx) => {
        const artifact = vectors.artifacts.find((name) => name.endsWith(ctx.row()));
        if (artifact === undefined) throw new Error(`the row ${ctx.row()} names no artifact of the mutation-aggregate fixture`);
        return runLaws([`${lawPrefix} ${artifact} exposes every leaf exactly once`]);
      },
    },
  },
});
