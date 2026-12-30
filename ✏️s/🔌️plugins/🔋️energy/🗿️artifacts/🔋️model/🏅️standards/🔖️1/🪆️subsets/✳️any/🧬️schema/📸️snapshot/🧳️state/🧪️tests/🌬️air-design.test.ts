/** 🧪️ Checks the central-air row fixture against its independent domain schema. */
import {expect, test} from "bun:test";
import Ajv from "ajv";
import {produce} from "immer";
import fixture from "./🌬️air-design.json";
import schema from "../../../../../../../../../../🔨️modules/⚡️simulation/⚙️engine/🔋️model/🌬️air-system-design/🧬️schema/🔣️.json";

test("air design rows retain their component and terminal shapes", () => {
  const valid = new Ajv({strict: false, strictNumbers: true}).compile(schema);
  for (const design of fixture.designs) expect(valid(design)).toBe(true);
  const invalid = produce(fixture.designs[0]!, draft => {draft.terminals[0]!.supply_flow_m3_s = 0;});
  expect(valid(invalid)).toBe(false);
  expect(fixture.designs[0]!.terminals[0]!.supply_flow_m3_s).toBe(0.2);
  expect(valid({...fixture.designs[0], unexpected: true})).toBe(false);
});
