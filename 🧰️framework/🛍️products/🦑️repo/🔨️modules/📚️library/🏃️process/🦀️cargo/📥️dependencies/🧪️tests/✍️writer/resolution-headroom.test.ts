import {expect, test} from "bun:test";
import Ajv from "ajv";
import cases from "./resolution-headroom.json" with {type:"json"};
import {offlineWorkspaceLockWriteV1} from "../../🟦️.ts";

test("only an offline workspace update with one manifest uses metadata headroom", () => {
 const validate = new Ajv().compile({
  type:"array", minItems:5, maxItems:5,
  items:[{const:"update"},{const:"--workspace"},{const:"--offline"},{const:"--manifest-path"},{type:"string",pattern:"^[^-].*"}]
 });
 for(const row of cases){
  expect(validate(row.args)).toBe(row.metadata);
  expect(offlineWorkspaceLockWriteV1(row.args)).toBe(row.metadata);
 }
});
