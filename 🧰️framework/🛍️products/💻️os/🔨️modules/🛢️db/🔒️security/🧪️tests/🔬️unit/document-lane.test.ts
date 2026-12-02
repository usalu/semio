import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/document-lane.json";
import fixture from "../🧫️fixtures/document-lane.json";

test("document lane fixture agrees with the JSON Schema oracle and UTF-8 bounds", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const { id, lane, document, valid, memberArtifact } of fixture.cases) {
    const shape = validate(lane);
    const bytes = lane.kind === "root" || Object.values(lane).every((value) => Buffer.byteLength(value, "utf8") <= 256);
    const expectedDocument = lane.kind === "root" ? lane.parent : memberArtifact;
    expect(Boolean(shape) && bytes && expectedDocument === document, id).toBe(valid);
  }
});
