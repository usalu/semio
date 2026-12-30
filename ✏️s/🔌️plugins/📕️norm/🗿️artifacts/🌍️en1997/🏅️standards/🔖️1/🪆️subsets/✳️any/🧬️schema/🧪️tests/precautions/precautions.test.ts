/** 🧪️ Checks EN 1997 load-case evidence against the root schema with Ajv. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "../../🔣️.json" with { type: "json" };
import { parseFoundationLoadCase } from "../../🟦️.ts";
import { parseEn1997FoundationLoadCase } from "../../📸️snapshot/🟦️.ts";
import cases from "./cases.json" with { type: "json" };

test("root load-case precaution evidence retains optional strings and rejects unknown fields", () => {
  const ajv = new Ajv2020({ strict: false, formats: { double: true } });
  const validate = ajv.compile({ $defs: schema.$defs, $ref: "#/$defs/FoundationLoadCase" });
  const base = { id: "load", designSituation: "persistent", verticalPermanent: 1, horizontalPermanent: 3, momentPermanent: 5, variableActions: [{ id: "live-load", category: "office", vertical: 2, horizontal: 4, moment: 6 }] };
  for (const entry of cases) expect([entry.name, validate({ ...base, ...entry.extra })]).toEqual([entry.name, entry.valid]);
});

test("root and snapshot wire readers retain the same independent evidence cases", () => {
  const base = { id: "load", designSituation: "persistent", verticalPermanent: 1, horizontalPermanent: 3, momentPermanent: 5, variableActions: [{ id: "live-load", category: "office", vertical: 2, horizontal: 4, moment: 6 }] };
  for (const entry of cases) {
    const value = { ...base, ...entry.extra };
    if (entry.valid) {
      expect(parseFoundationLoadCase(value)).toEqual(value);
      expect(parseEn1997FoundationLoadCase(value)).toEqual(value);
    } else {
      expect(() => parseFoundationLoadCase(value)).toThrow();
      expect(() => parseEn1997FoundationLoadCase(value)).toThrow();
    }
  }
});
