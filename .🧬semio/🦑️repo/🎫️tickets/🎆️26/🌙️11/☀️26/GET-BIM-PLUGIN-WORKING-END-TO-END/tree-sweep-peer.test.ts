import { expect, test } from "bun:test";
import Ajv from "ajv";
import { sweptRangeV1, treeRowActionSweepAttributesV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧹️sweep/🟦️.ts";

const rows = [{start:"a", end:"c", expected:["a","b","c"]},{start:"c", end:"a", expected:["c","b","a"]},{start:"b", end:"b", expected:["b"]},{start:"b", end:"missing", expected:["b"]}];
for (const row of rows) test(JSON.stringify(row), () => {
 const result = sweptRangeV1(["a","b","c"], row.start, row.end);
 expect(new Ajv().validate({const:row.expected}, result)).toBe(true);
});
test("row attributes preserve the supplied group and member", () => {
 expect(treeRowActionSweepAttributesV1({key:"visibility",member:"one",commit:()=>{}})).toEqual({"data-row-action-sweep":"visibility","data-row-action-member":"one"});
 expect(treeRowActionSweepAttributesV1(undefined)).toEqual({});
});
