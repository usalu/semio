import { test, expect } from "bun:test";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/precautions.json";
import snapshotSchema from "../../📸️snapshot/🔣️.json";
import eventSchema from "../../🧬️mutations/🏛️change-load-case-precautions/🧬️schema/🔣️.json";
import { parseChangeLoadCasePrecautions } from "../../🧬️mutations/🏛️change-load-case-precautions/🧬️schema/🟦️.ts";
import { parseEn1997FootingsLoadCasesPatch } from "../🟦️.ts";
test("precaution evidence event and clear patch satisfy independent contracts",()=>{
  const ajv = new Ajv({ keywords: ["x-semio-ui"] }).addSchema({ $id: snapshotSchema.$id, $defs: { PrecautionConclusion: snapshotSchema.$defs.PrecautionConclusion } });
  expect(ajv.validate(eventSchema,fixture.event)).toBe(true);
  for (const conclusion of ["yes", "notAssessed", ""]) {
    expect(ajv.validate(eventSchema,{...fixture.event,conclusion})).toBe(false);
    expect(()=>parseChangeLoadCasePrecautions({...fixture.event,conclusion})).toThrow();
    expect(()=>parseEn1997FootingsLoadCasesPatch({...fixture.patch,precautionConclusion:conclusion})).toThrow();
  }
  expect(parseChangeLoadCasePrecautions(fixture.event) as unknown).toEqual(fixture.event);
  expect(parseEn1997FootingsLoadCasesPatch(fixture.patch)).toEqual(fixture.patch);
  expect(()=>parseEn1997FootingsLoadCasesPatch({...fixture.patch,clearPrecautionReference:"true"})).toThrow();
});
