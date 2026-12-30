import { test, expect } from "bun:test";
import { csvParseRows } from "d3-dsv";
import Ajv from "ajv";
import law from "./🧪️.json";
import schema from "./🔣️.json";
test("portable weather preserves lexical UTF-8 and requires an exact EPW pin", () => {
  const restored = JSON.parse(JSON.stringify({ link: law.link, source: law.source }));
  expect(restored.link).toEqual(law.link);
  expect(csvParseRows(restored.source)[0]).toEqual(law.station);
  expect(new TextEncoder().encode(restored.source).length).toBe(law.utf8Bytes);
  const validate = new Ajv().compile(schema.properties.link.allOf[1]);
  for (const example of law.cases) expect(validate({ ...law.link, pin: example.pin })).toBe(example.eligible);
  expect(validate({ ...law.link, target: { ...law.link.target, dialect: { ...law.link.target.dialect, standard: "v1" } } })).toBe(false);
  expect(validate({ ...law.link, role: "model" })).toBe(false);
  expect(validate({ ...law.link, target: { ...law.link.target, artifactId: "" } })).toBe(false);
});
