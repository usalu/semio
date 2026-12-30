import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {expect, test} from "bun:test";
import Ajv from "ajv";
import {ANY} from "./acceptance/model.ts";
import law from "./central-air-interchange.json";

test("the EnergyPlus subset refuses the fixture whose controls require central air", () => {
  const canExport = new Ajv().compile(law.energyplusCoverage);
  for (const {fixture, energyplus} of law.cases) {
    const input = JSON.parse(readFileSync(resolve(ANY, "🧪️tests/🧫️fixtures", fixture), "utf8"));
    expect(canExport(input.model ?? input)).toBe(energyplus);
  }
});
