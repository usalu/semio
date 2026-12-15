import { test, expect } from "bun:test";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/precautions.json";
import eventSchema from "../../🧬️mutations/🏛️change-load-case-precautions/🧬️schema/🔣️.json";
import { parseChangeLoadCasePrecautions } from "../../🧬️mutations/🏛️change-load-case-precautions/🧬️schema/🟦️.ts";
import { parseEn1997FootingsLoadCasesPatch } from "../🟦️.ts";
test("precaution evidence event and clear patch satisfy independent contracts",()=>{
  expect(new Ajv().validate(eventSchema,fixture.event)).toBe(true);
  expect(parseChangeLoadCasePrecautions(fixture.event) as unknown).toEqual(fixture.event);
  expect(parseEn1997FootingsLoadCasesPatch(fixture.patch)).toEqual(fixture.patch);
  expect(()=>parseEn1997FootingsLoadCasesPatch({...fixture.patch,clearPrecautionReference:"true"})).toThrow();
});
