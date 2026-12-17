/** 🛢️ Checks root shell evidence against the canonical schema and GraphQL contract. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { buildSchema, graphqlSync, parse, print } from "graphql";
import protobuf from "protobufjs";
import { planTwins } from "../🟦️.ts";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";

const base = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schema = `${base}/🧬️schema`;
const fixtures = `${base}/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures`;
const json = (path: string) => JSON.parse(readFileSync(path, "utf8"));

test("root and snapshot readers retain documented shell evidence", async () => {
  const roster = json(`${fixtures}/tank-shell.json`);
  const value = { ...json(`${fixtures}/🔣️.json`), tankShellAssessments: roster };
  const root = await import(resolve(`${schema}/🟦️.ts`));
  const snapshot = await import(resolve(`${schema}/📸️snapshot/🟦️.ts`));
  for (const [dir, read] of [[schema, root.parseEn1998Artifact], [`${schema}/📸️snapshot`, snapshot.parseEn1998Snapshot]] as const) {
    const validate = semioSchemaAjvV1({ strict: true }).compile(json(`${dir}/🔣️.json`));
    expect(validate(value), JSON.stringify(validate.errors)).toBe(true);
    expect(read(value)).toEqual(value);
    for (const change of [
      (invalid: any) => { invalid.tankShellAssessments[0].sections[0].quality = "unknown"; },
      (invalid: any) => { invalid.tankShellAssessments[0].scope = "unknown"; },
      (invalid: any) => { delete invalid.tankShellAssessments[0].sections; },
    ]) {
      const invalid = structuredClone(value); change(invalid);
      expect(validate(invalid)).toBe(false);
      expect(() => read(invalid)).toThrow();
    }
  }
});

test("root GraphQL exposes the typed shell records in schema order", () => {
  const doc = parse(readFileSync(`${schema}/🔗️.graphql`, "utf8"));
  const fields: Record<string, string> = {};
  for (const def of doc.definitions) if (def.kind === "ObjectTypeDefinition") for (const field of def.fields ?? []) fields[`${def.name.value}.${field.name.value}`] = print(field.type);
  expect(fields["En1998Artifact.tankShellAssessments"]).toBe("[En1998TankShellAssessment!]!");
  expect(fields["En1998TankShellAssessment.sections"]).toBe("[En1998TankShellSection!]!");
  expect(fields["En1998TankShellAssessment.scope"]).toBe("String!");
  expect(fields["En1998TankShellSection.quality"]).toBe("String!");
});


test("snapshot GraphQL preserves canonical document field order", () => {
  const schemaJson = json(`${schema}/📸️snapshot/🔣️.json`);
  const doc = parse(readFileSync(`${schema}/📸️snapshot/🔗️.graphql`, "utf8"));
  const snapshot = doc.definitions.find(def => def.kind === "ObjectTypeDefinition" && def.name.value === "En1998Snapshot");
  expect(snapshot?.kind === "ObjectTypeDefinition" && snapshot.fields?.map(field => field.name.value)).toEqual(Object.keys(schemaJson.properties));
});


test("diff schema, reader and GraphQL retain the established protobuf field order", async () => {
  const dir = `${schema}/🔺️diff`;
  const definition = json(`${dir}/🔣️.json`);
  const proto = protobuf.parse(readFileSync(`${dir}/🛰️.proto`, "utf8")).root.lookupType("semio.s.norm_eurocode.en1998.En1998Diff");
  const fields = proto.fieldsArray.sort((a, b) => a.id - b.id).map(field => field.name);
  const established = ["annex", "site", "buildings", "bridges", "assessments", "silos", "tanks", "foundations", "retainingWalls", "towers", "soilLayers", "diaphragms", "accelerograms", "piers", "bearings", "joints", "tieBeams", "slopes", "placements", "isolationSystems", "pierBases", "criticalRegions", "cases", "tankShellAssessments"];
  for (const [index, name] of established.entries()) expect(proto.fields[name]?.id).toBe(index + 1);
  expect(Object.keys(definition.properties)).toEqual(fields);
  const doc = parse(readFileSync(`${dir}/🔗️.graphql`, "utf8"));
  const diff = doc.definitions.find(def => def.kind === "ObjectTypeDefinition" && def.name.value === "En1998Diff");
  expect(diff?.kind === "ObjectTypeDefinition" && diff.fields?.map(field => field.name.value)).toEqual(fields);
  const value = Object.fromEntries(definition.required.map((key: string) => [key, { removed: [], inserted: [], moved: [], modified: [] }]));
  value.tankShellAssessments.modified = [{ id: "shell-1", patch: { scope: "cylindrical-steel", sections: json(`${fixtures}/tank-shell.json`)[0].sections } }];
  const ajv = semioSchemaAjvV1({ strict: true });
  ajv.addSchema(json(`${schema}/📸️snapshot/🔣️.json`));
  const validate = ajv.compile(definition);
  expect(validate(value), JSON.stringify(validate.errors)).toBe(true);
  const read = (await import(resolve(`${dir}/🟦️.ts`))).parseEn1998Diff;
  expect(read(value)).toEqual(value);
  expect(Object.keys(read(value))).toEqual(fields.filter(name => definition.required.includes(name)));
});


test("selected shell declarations follow their schema projection", () => {
  const selected = new Set([`${schema}/📸️snapshot/🔗️.graphql`, `${schema}/🔺️diff/🟦️.ts`, `${schema}/🔺️diff/🛰️.proto`, `${schema}/🔺️diff/🔗️.graphql`]);
  const plans = planTwins(schema, ["typescript", "protobuf", "graphql"]).filter(plan => selected.has(plan.path));
  expect(plans).toHaveLength(4);
  for (const plan of plans) {
    const normalize = (text: string) => text.replace(/type En1998TankShellAssessmentPatch \{[^}]+\}/u, "type En1998TankShellAssessmentPatch {}");
    expect(normalize(readFileSync(plan.path, "utf8"))).toBe(normalize(plan.text));
  }
});


test("shell patch preserves omitted, null, empty and replacement sections", async () => {
  const dir = `${schema}/🔺️diff`;
  const definition = json(`${dir}/🔣️.json`);
  const ajv = semioSchemaAjvV1({ strict: true });
  ajv.addSchema(json(`${schema}/📸️snapshot/🔣️.json`));
  const validate = ajv.compile({ ...definition.$defs.En1998TankShellAssessmentPatch, $defs: definition.$defs });
  const read = (await import(resolve(`${dir}/🟦️.ts`))).parseEn1998TankShellAssessmentPatch;
  const sections = json(`${fixtures}/tank-shell.json`)[0].sections;
  for (const patch of [{}, { sections: null }, { sections: [] }, { sections }]) {
    expect(validate(patch), JSON.stringify(validate.errors)).toBe(true);
    expect(read(patch)).toEqual(patch);
  }
  expect(validate({ sections: [null] })).toBe(false);
  expect(() => read({ sections: [null] })).toThrow();
});

test("GraphQL JSON scalar and typed list have different query contracts", () => {
  const current = buildSchema("scalar JSON type Query { sections: JSON }");
  const typed = buildSchema("type Section { id: String! } type Query { sections: [Section!] }");
  const source = "{ sections }";
  expect(graphqlSync({ schema: current, source, rootValue: {} }).data?.sections).toBeNull();
  for (const sections of [null, [], [{ id: "base" }]]) {
    const result = graphqlSync({ schema: current, source, rootValue: { sections } });
    expect(result.errors).toBeUndefined();
    expect(result.data?.sections).toEqual(sections);
  }
  expect(graphqlSync({ schema: typed, source, rootValue: { sections: [] } }).errors).toBeDefined();
});
