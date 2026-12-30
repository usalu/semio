/** 📥️ Native insert bindings agree with the closed language-neutral corpus and strict schema key oracle. */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { expect, runLaws, test } from "../🧰️law-harness/🟦️.ts";
import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import fixture from "../🧫️fixtures/📥️insert-bindings/🧫️cases/🔣️.json" with { type: "json" };
import schema from "../🧫️fixtures/📥️insert-bindings/🧬️schema/🔣️.json" with { type: "json" };

const root = join(import.meta.dirname, "../..");
const declaration = /InsertItemRule\s*\{\s*path:\s*"([^"]+)",\s*kind:\s*"([^"]+)",\s*selectors:\s*&\[([^\]]*)\],\s*index:\s*"([^"]+)",\s*item:\s*"([^"]+)"/g;
function ruleSources(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    const path = join(directory, entry.name);
    return entry.isDirectory() ? ruleSources(path) : entry.name.endsWith(".rs") && path.includes("🧭️edit-rules") ? [path] : [];
  });
}
const sources = new Map(ruleSources(join(root, "🗿️artifacts")).map(path => [relative(root, path).replaceAll("\\", "/"), readFileSync(path, "utf8")]));
const actual = [...sources].flatMap(([source, text]) => [...text.matchAll(declaration)].map(match => ({
  source, path: match[1], kind: match[2],
  selectors: [...match[3].matchAll(/SelectorKey::(?:Id|Index)\("([^"]+)"\)/g)].map(item => item[1]),
  index: match[4], item: match[5],
})));

test("the closed insert corpus covers all fifteen cohorts and every declared binding", () => {
  const validate = semioSchemaAjvV1({ strict: true, allErrors: true }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  expect(validate({ ...fixture, extra: true })).toBe(false);
  expect(actual.length).toBe(fixture.rules.length);
  expect(new Set(fixture.rules.map(row => row.family)).size).toBe(15);
  expect(fixture.families).toBe(15);
  expect(new Set(fixture.rules.map(row => row.source + ":" + row.path)).size).toBe(fixture.rules.length);
});

const payloads = new Map<string, any>();
const payloadOf = (path: string) => payloads.get(path) ?? (payloads.set(path, JSON.parse(readFileSync(join(root, path), "utf8"))), payloads.get(path));
const ajv = semioSchemaAjvV1({ strict: true, allErrors: true });
const validators = new Map<string, ReturnType<typeof ajv.compile>>();
const membership = (properties: string[], required: string[]) => {
  const key = JSON.stringify([properties, required]);
  if (!validators.has(key)) validators.set(key, ajv.compile({ type: "object", additionalProperties: false, properties: Object.fromEntries(properties.map(name => [name, true])), required }));
  return validators.get(key)!;
};
const bindings = new Map(actual.map(candidate => [candidate.source + "\0" + candidate.path, candidate]));

test("every native insert key matches its payload schema and independent strict Ajv membership oracle", () => {
  const failures: string[] = [];
  for (const row of fixture.rules) {
    const binding = bindings.get(row.source + "\0" + row.path);
    expect(binding, row.family + ":" + row.path).toBeDefined();
    if (!binding) continue;
    const payload = payloadOf(row.schema);
    const properties = payload.properties as Record<string, { const?: unknown; enum?: unknown[] }>;
    const required = (payload.required as string[]).filter(key => properties[key].const === undefined && properties[key].enum?.length !== 1);
    const keys = [...binding.selectors, binding.index, binding.item];
    const own = keys.every(key => Object.hasOwn(properties, key)) && required.every(key => keys.includes(key)) && new Set(keys).size === keys.length;
    const validate = membership(Object.keys(properties), required);
    const oracle = validate(Object.fromEntries(keys.map(key => [key, null])));
    const errors = JSON.stringify(validate.errors);
    expect(own, row.family + ":" + row.path + " oracle disagreement").toBe(oracle);
    expect(validate({ ...Object.fromEntries(required.map(key => [key, null])), unknownInsertBinding: null })).toBe(false);
    if (!own || binding.item !== row.item || binding.index !== row.index || JSON.stringify(binding.selectors) !== JSON.stringify(row.selectors)) {
      failures.push(row.family + ":" + row.path + " emits " + keys.join(",") + "; expected item " + row.item + "; " + errors);
    }
  }
  expect(failures).toEqual([]);
});


const schemaFiles = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
  const path = join(directory, entry.name);
  return entry.isDirectory() ? (entry.name === "node_modules" ? [] : schemaFiles(path)) : entry.name.endsWith(".json") && path.includes("🧬️schema") ? [path] : [];
});
const documents = new Map<string, any>();
for (const path of schemaFiles(join(root, "🗿️artifacts"))) {
  let document: any;
  try { document = JSON.parse(readFileSync(path, "utf8")); } catch { continue; }
  if (typeof document?.$id === "string" && !documents.has(document.$id)) documents.set(document.$id, document);
}

/** 🌱️ Resolves a `$ref` of an item schema against the committed schema documents. */
function resolve(schema: any, base: any): [any, any] {
  if (typeof schema?.$ref !== "string") return [schema, base];
  const [url, pointer = ""] = schema.$ref.split("#");
  const document = url === "" ? base : documents.get(url);
  expect(document, "unresolved reference " + schema.$ref).toBeDefined();
  let target: any = document;
  for (const key of pointer.split("/").filter(Boolean)) target = target?.[key];
  expect(target, "unresolved pointer " + schema.$ref).toBeDefined();
  return resolve(target, document);
}

/** 🔤️ The first alternative of a closed `^(?:a|b)$` choice pattern, or undefined for any other pattern. */
function closedChoice(pattern: unknown): string | undefined {
  const match = typeof pattern === "string" ? /^\^\(\?:([\w-]+(?:\|[\w-]+)*)\)\$$/.exec(pattern) : null;
  return match?.[1].split("|")[0];
}

function seed(raw: any, base: any, depth = 0): unknown {
  expect(depth, "schema recursion").toBeLessThan(40);
  const [schema, home] = resolve(raw, base);
  if (schema.default !== undefined) return schema.default;
  if (schema.const !== undefined) return schema.const;
  if (schema.enum) return schema.enum[0];
  if (schema.allOf) return Object.assign({}, ...schema.allOf.map((part: any) => seed(part, home, depth + 1)), schema.properties || schema.required ? seed({ ...schema, allOf: undefined }, home, depth + 1) : {});
  const branches = schema.oneOf ?? schema.anyOf;
  if (branches) return seed(branches[0], home, depth + 1);
  const type = Array.isArray(schema.type) ? schema.type.find((name: string) => name !== "null") ?? "null" : schema.type;
  if (type === "object" || schema.properties) {
    const row: Record<string, unknown> = {};
    for (const key of schema.required ?? []) row[key] = seed(schema.properties?.[key] ?? {}, home, depth + 1);
    return row;
  }
  if (type === "array") return Array.from({ length: schema.minItems ?? 0 }, () => seed(schema.items ?? {}, home, depth + 1));
  if (type === "string") return closedChoice(schema.pattern) ?? "x".repeat(schema.minLength ?? 0);
  if (type === "boolean") return false;
  if (type === "integer" || type === "number") {
    const low = schema.minimum !== undefined ? schema.minimum : schema.exclusiveMinimum !== undefined ? schema.exclusiveMinimum + 1 : Math.min(schema.maximum ?? 0, 0);
    return type === "integer" ? Math.ceil(low) : low;
  }
  return null;
}

const defaultAjv = semioSchemaAjvV1({ strict: false, allErrors: true });
for (const document of documents.values()) { try { defaultAjv.addSchema(document); } catch { } }

test("every insert mutation of every norm cohort yields a default row the strict item schema accepts", () => {
  const failures: string[] = [];
  for (const rule of fixture.rules) {
    const payload = JSON.parse(readFileSync(join(root, rule.schema), "utf8"));
    const item = payload.properties[rule.item];
    const row = seed(item, payload);
    const validate = defaultAjv.compile(item);
    if (!validate(row)) failures.push(rule.family + ":" + rule.path + " " + JSON.stringify(row).slice(0, 120) + " " + JSON.stringify(validate.errors?.slice(0, 2)));
  }
  expect(failures).toEqual([]);
});

test("a row without required members is refused by the same schemas", () => {
  const rule = fixture.rules[0];
  const payload = JSON.parse(readFileSync(join(root, rule.schema), "utf8"));
  const item = payload.properties[rule.item];
  if (resolve(item, payload)[0].required?.length) expect(defaultAjv.compile(item)({})).toBe(false);
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "every-cohort-binds-schema-declared-payload-members": { subject: () => runLaws(["the closed insert corpus", "every native insert key"]) },
    "rust-field-names-do-not-substitute-camel-case-wire-names": { subject: () => runLaws(["every native insert key"]) },
    "empty-collection-starts-from-the-schema-derived-default-row": { subject: () => runLaws(["every insert mutation", "a row without"]) },
  },
});
