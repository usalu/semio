import {test, expect} from "bun:test";
import Ajv from "ajv";
import cases from "./time-travel-birth-fixture.json" with {type:"json"};
import {rootDevTimeTravelFreshCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts";

test("time travel birth admits its original route and mode", async () => {
  const valid = new Ajv().compile({type:"array",items:{type:"object",required:["argv","mode"],properties:{argv:{type:"array",items:{type:"string"}},mode:{type:["string","null"]},input:{type:"string"}},additionalProperties:false}});
  expect(valid(cases)).toBe(true);
  for (const row of cases) {
    const result = await rootDevTimeTravelFreshCapabilitiesV1(process.cwd(), row.argv, "input" in row ? {SEMIO_BUILD_MODE:row.input} : {});
    expect(result?.buildMode ?? null).toBe(row.mode);
  }
});
