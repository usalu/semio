import { expect, test } from "bun:test";
import Ajv from "ajv";
import { parse as parseProtobuf } from "protobufjs";
import { parse as parseGraphql } from "graphql";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const base = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot");
const schema = JSON.parse(await readFile(resolve(base, "🔣️.json"), "utf8"));
const { parseDin16798VentilationInspectionEvidence } = await import(resolve(base, "🟦️.ts"));

test("inspection schema and typed twins own the same 117 fields", async () => {
  const shape = schema.$defs.VentilationInspectionEvidence;
  const protoText = await readFile(resolve(base, "🛰️.proto"), "utf8");
  const proto = parseProtobuf(protoText).root.lookupType("Din16798VentilationInspectionEvidence");
  const gql = parseGraphql(await readFile(resolve(base, "🔗️.graphql"), "utf8"));
  const object = gql.definitions.find((d: any) => d.kind === "ObjectTypeDefinition" && d.name.value === "Din16798VentilationInspectionEvidence") as any;
  const names = Object.keys(shape.properties).sort();
  expect(names).toHaveLength(117);
  expect(proto.fieldsArray.map(field => field.options?.json_name ?? field.name).sort()).toEqual(names);
  expect(proto.fields.coolingSpecificLoadWM2.id).toBe(96);
  expect(proto.fields.coolingSpecificCapacityWM2.id).toBe(97);
  const prior = parseProtobuf(protoText.replace(/ \[json_name = "coolingSpecific(?:Load|Capacity)Wm2"\]/g, "")).root.lookupType("Din16798VentilationInspectionEvidence");
  const values = { coolingSpecificLoadWM2: 3.5, coolingSpecificCapacityWM2: 4.5 };
  expect([...proto.encode(proto.fromObject(values)).finish()]).toEqual([...prior.encode(prior.fromObject(values)).finish()]);
  expect(object.fields.map((field: any) => field.name.value).sort()).toEqual(names);
  const source = Object.fromEntries(shape.required.map((name: string) => [name, name === "originalDocuments" || name === "subsequentAlterations" ? "unknown" : ""]));
  const validate = new Ajv({ strict: false }).compile(shape);
  expect(validate(source)).toBe(true);
  const sample = { ...source, inspectionMethod: "method2", onSiteMeasurementCount: 2, method2Level1Agreement: "agreed" };
  expect(validate(sample)).toBe(true);
  expect(parseDin16798VentilationInspectionEvidence(sample)).toMatchObject(sample);
  expect(validate({ ...sample, unknown: true })).toBe(false);
  expect(validate({ ...sample, onSiteMeasurementCount: -1 })).toBe(false);
});
