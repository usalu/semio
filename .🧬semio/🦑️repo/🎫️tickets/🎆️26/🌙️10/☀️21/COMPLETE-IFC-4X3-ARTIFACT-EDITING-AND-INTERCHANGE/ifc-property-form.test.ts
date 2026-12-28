import { expect, test } from "bun:test";
import { authoredPropertyValue } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/properties.ts";
import vector from "./ifc-property-browser-values.json";

test("the property authoring controls retain selected types and German decimal notation", () => {
  const [count, tolerance, checked] = vector.properties;
  expect(authoredPropertyValue(count!.type, count!.input, "de")).toEqual({ type: count!.type, value: BigInt(count!.value) });
  expect(authoredPropertyValue(tolerance!.type, tolerance!.input, "de")).toEqual({ type: tolerance!.type, value: tolerance!.value });
  expect(authoredPropertyValue(checked!.type, checked!.input, "de")).toEqual({ type: checked!.type, value: checked!.value });
  expect(authoredPropertyValue("IFCLABEL", "Prüfung", "de")).toEqual({ type: "IFCLABEL", value: "Prüfung" });
  expect(() => authoredPropertyValue("IFCREAL", "1,25", "en")).toThrow("property.real");
  expect(() => authoredPropertyValue("IFCBOOLEAN", "unknown", "en")).toThrow("property.boolean");
  expect(() => authoredPropertyValue("IFCARBITRARY", "!", "en")).toThrow("property.type");
});
