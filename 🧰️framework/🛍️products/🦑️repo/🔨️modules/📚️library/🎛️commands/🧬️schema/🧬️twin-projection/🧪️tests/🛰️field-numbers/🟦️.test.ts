import { expect, test } from "bun:test";
import { parse } from "protobufjs";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { renderProtobuf } from "../../🛰️protobuf/🟦️.ts";
import type { Node, SchemaModule } from "../../🧩️model/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const render = (schema: Node) => {
  const module: SchemaModule = {
    dir: "/fixture", jsonPath: "/fixture/🔣️.json", id: fixture.schema.$id, schema,
    twins: ["protobuf"], definitions: new Map(),
  };
  return renderProtobuf(module, new Map([[module.id, module]]));
};

test("message tags remain schema-owned when declaration order changes", () => {
  for (const properties of [fixture.schema.properties, Object.fromEntries(Object.entries(fixture.schema.properties).reverse())]) {
    const { root } = parse(render({ ...fixture.schema, properties }));
    const message = root.lookupType("semio.fixture.Patch");
    expect(Object.fromEntries(message.fieldsArray.map(field => [field.name, field.id]))).toEqual(fixture.fields);
    expect(message.decode(Buffer.from(fixture.encoded, "hex")).toJSON()).toEqual({ legacyValue: 7, evidenceOnly: true });
  }
});
for (const numbers of fixture.invalid) test(`rejects invalid tag map ${JSON.stringify(numbers)}`, () => {
  expect(() => render({ ...fixture.schema, "x-semio-protobuf-field-numbers": numbers })).toThrow("protobuf field numbers");
});


test("the strict schema oracle recognizes both protobuf number maps", () => {
  const oracle = semioSchemaAjvV1();
  expect(() => oracle.compile(fixture.schema)).not.toThrow();
  expect(() => oracle.compile({ type: "string", enum: ["zero", "one"], "x-semio-protobuf-enum-numbers": { zero: 0, one: 3 } })).not.toThrow();
  expect(() => oracle.compile({ type: "object", "x-semio-protobuf-field-numbers": { forbidden: 19000 } })).toThrow();
  expect(() => oracle.compile({ type: "string", "x-semio-protobuf-enum-numbers": { unknown: 1.5 } })).toThrow();
});
