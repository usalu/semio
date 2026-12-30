import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { parse, print } from "graphql";
import Ajv from "ajv";
import { parseChangeFootingInterface } from "../../🧬️mutations/🏛️change-footing-interface/🧬️schema/🟦️.ts";
import mutationSchema from "../../🧬️mutations/🏛️change-footing-interface/🧬️schema/🔣️.json" with { type: "json" };
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { parseEn1997SpreadFoundation } from "../../📸️snapshot/🟦️.ts";
import schema from "../../📸️snapshot/🔣️.json" with { type: "json" };
import fixture from "./foundation-admission.json" with { type: "json" };

test("the snapshot reader enforces the authored foundation friction domain", () => {
  const oracle = semioSchemaAjvV1({ strict: false });
  oracle.addSchema(schema);
  const validate = oracle.compile({ $ref: `${schema.$id}#/$defs/SpreadFoundation` });
  expect(validate(fixture.foundation)).toBe(true);
  expect(parseEn1997SpreadFoundation(fixture.foundation)).toEqual(fixture.foundation);
  for (const row of fixture.friction) {
    const value = { ...fixture.foundation, baseInterfaceFrictionDeg: row.value };
    expect(validate(value)).toBe(row.valid);
    if (row.valid) expect(parseEn1997SpreadFoundation(value)).toEqual(value);
    else expect(() => parseEn1997SpreadFoundation(value)).toThrow();
  }
});

test("the interface mutation reader enforces the same authored friction domain", () => {
  const oracle = new Ajv({ keywords: ["x-semio-ui"] }).compile(mutationSchema);
  const mutation = { mutation: "changeFootingInterface", id: fixture.foundation.id };
  expect(oracle(mutation)).toBe(true);
  expect(parseChangeFootingInterface(mutation)).toEqual(mutation);
  for (const row of fixture.friction) {
    const value = { ...mutation, frictionDeg: row.value };
    expect(oracle(value)).toBe(row.valid);
    if (row.valid) expect(parseChangeFootingInterface(value)).toEqual(value);
    else expect(() => parseChangeFootingInterface(value)).toThrow();
  }
});

test("footing interface and load-case precaution fields expose nullable scalar GraphQL types", () => {
  const doc = parse(readFileSync(new URL("../../🔺️diff/🔗️.graphql", import.meta.url), "utf8"));
  const expectations = { En1997FootingsLoadCasesPatch: fixture.precautions, En1997FootingsPatch: fixture.interfacePatch };
  for (const [name, expected] of Object.entries(expectations)) {
    const type = doc.definitions.find(def => def.kind === "ObjectTypeDefinition" && def.name.value === name);
    if (type?.kind !== "ObjectTypeDefinition") throw Error(`missing ${name} definition`);
    const fields = Object.fromEntries(type.fields?.map(field => [field.name.value, print(field.type)]) ?? []);
    for (const [field, value] of Object.entries(expected)) expect(fields[field]).toBe(value);
  }
});
