import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./schema.json";
import fixtures from "./fixtures.json";

const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const of = (definition: string) => ajv.getSchema(`${schema.$id}#/definitions/${definition}`)!;

test("the fixtures satisfy the schema", () => {
  const whole = ajv.getSchema(schema.$id)!;
  expect(whole(fixtures) ? [] : whole.errors).toEqual([]);
});

test.each(fixtures.refused)("a reference is refused: $name", ({ reference }) => {
  expect(of("reference")(reference)).toBe(false);
});

test("an edit of one image stays far below the envelope bound", () => {
  for (const image of fixtures.images) expect(Buffer.byteLength(JSON.stringify(image))).toBeLessThan(1024);
});
