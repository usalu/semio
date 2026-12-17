/** 🔗️ GraphQL projection preserves nullable external scalar references and selected external records. */
import { expect, test } from "bun:test";
import { parse, print } from "graphql";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { renderGraphqlTwin } from "../../🔗️graphql/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const reference = (pointer: string) => `${fixture.externalId}#/$defs/${pointer}`;
const moduleOf = (schema: any): any => ({ dir: "/fixture", jsonPath: "/fixture/🔣️.json", id: schema.$id, schema, twins: ["graphql"], definitions: new Map(Object.entries(schema.$defs ?? {})) });
const nullable = (pointer: string) => ({ anyOf: [{ $ref: reference(pointer) }, { type: "null" }] });

test("explicit external records and nullable property references retain their GraphQL types", () => {
  const external = moduleOf({ $id: fixture.externalId, $defs: fixture.definitions });
  const owner = moduleOf({ $id: "https://example.test/patch.json", title: "Patch", type: "object", properties: { value: nullable("CaseNumber/properties/value"), label: nullable("CaseRow/properties/label") }, "x-semio-graphql-include": [reference("CaseNumber"), reference("CaseRow")], "x-semio-graphql-scalar-refs": [reference("CaseNumber/properties/value"), reference("CaseRow/properties/label")] });
  const document = parse(renderGraphqlTwin(owner, new Map([[external.id, external], [owner.id, owner]])));
  const fields: Record<string, string> = {};
  for (const definition of document.definitions) if (definition.kind === "ObjectTypeDefinition") for (const field of definition.fields ?? []) fields[`${definition.name.value}.${field.name.value}`] = print(field.type);
  expect(fields).toEqual(fixture.expected);
});


test("unselected references retain their previous projection", () => {
  const external = moduleOf({ $id: fixture.externalId, $defs: fixture.definitions });
  const owner = moduleOf({ $id: "https://example.test/patch.json", title: "Patch", type: "object", properties: { value: nullable("CaseNumber/properties/value") } });
  const document = parse(renderGraphqlTwin(owner, new Map([[external.id, external], [owner.id, owner]])));
  const patch = document.definitions.find((definition) => definition.kind === "ObjectTypeDefinition" && definition.name.value === "Patch");
  expect(patch?.kind === "ObjectTypeDefinition" && print(patch.fields![0]!.type)).toBe("JSON");
});

test("selected records and scalar references must resolve", () => {
  const owner = moduleOf({ $id: "https://example.test/patch.json", title: "Patch", type: "object", properties: {}, "x-semio-graphql-include": [reference("Missing")] });
  expect(() => renderGraphqlTwin(owner, new Map([[owner.id, owner]]))).toThrow("invalid GraphQL record");
  const bad = moduleOf({ $id: "https://example.test/patch.json", title: "Patch", type: "object", properties: { value: nullable("Missing/properties/value") }, "x-semio-graphql-scalar-refs": [reference("Missing/properties/value")] });
  expect(() => renderGraphqlTwin(bad, new Map([[bad.id, bad]]))).toThrow("invalid GraphQL scalar reference");
});


test("strict schema validation accepts only string reference annotations", () => {
  const ajv = semioSchemaAjvV1();
  expect(() => ajv.compile({ type: "object", "x-semio-graphql-include": [reference("CaseRow")], "x-semio-graphql-scalar-refs": [reference("CaseRow/properties/label")] })).not.toThrow();
  expect(() => ajv.compile({ type: "object", "x-semio-graphql-include": [42] })).toThrow();
});
