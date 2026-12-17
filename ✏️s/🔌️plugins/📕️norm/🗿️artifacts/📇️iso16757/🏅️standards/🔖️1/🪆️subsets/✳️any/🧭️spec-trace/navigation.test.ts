import { expect, test } from "bun:test";
import Ajv from "ajv";
import trace from "./🔣️.json";
import expected from "./navigation.json";
import traceSchema from "../../../../../../../⚖️compliance/🧭️spec-trace/🧬️schema/🔣️.json";

test("ISO overview assigns each traced item to its intended section", () => {
  const valid = new Ajv().compile({ type: "array", items: { type: "object", required: ["id", "title", "specIds"], properties: { id: { type: "string", minLength: 1 }, title: { type: "object", required: ["en", "de"], properties: { en: { type: "string", minLength: 1 }, de: { type: "string", minLength: 1 } } }, specIds: { type: "array", uniqueItems: true, items: { type: "string" } } } } });
  expect(valid(trace.sections)).toBe(true);
  expect(new Ajv({ strict: false }).validate(traceSchema, trace)).toBe(true);
  expect(Object.fromEntries(trace.sections.map(section => [section.id, section.specIds]))).toEqual(expected);
  const ids = trace.sections.flatMap(section => section.specIds);
  expect(ids.length).toBe(25);
  expect(new Set(ids).size).toBe(25);
  expect([...ids].sort()).toEqual([...trace.specIds].sort());
  for (const section of trace.sections) expect(section.title.en).not.toBe(section.title.de);
  expect(trace.sections.find(section => section.id === "geometry")?.title).toEqual({ en: "Part 2: Geometry and clearance", de: "Teil 2: Geometrie und Freiraum" });
  expect(trace.sections.find(section => section.id === "exchange-geometry")?.title).toEqual({ en: "Part 5: Geometry for exchange", de: "Teil 5: Geometrie für den Austausch" });
});
