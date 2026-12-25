import { describe, expect, test } from "bun:test";
import { blockListNamesStepV1, blockListStepKeyV1, blockListStepSelectedV1 } from "../../🧭️model/🟦️.ts";

const steps = [{ id: "identity", blocks: [{ id: "name" }] }, { id: "geometry", blocks: [{ id: "geometry" }] }];

describe("block list rows are addressed by kind and id", () => {
  test("a block with its page's id does not select the page", () => {
    expect(blockListStepSelectedV1(new Set(["geometry"]), "geometry", steps)).toBe(false);
    expect(blockListNamesStepV1("geometry", steps)).toBe(false);
  });
  test("a page is selected by its step key, or by its bare id where no block shares it", () => {
    expect(blockListStepSelectedV1(new Set([blockListStepKeyV1("geometry")]), "geometry", steps)).toBe(true);
    expect(blockListStepSelectedV1(new Set(["identity"]), "identity", steps)).toBe(true);
    expect(blockListNamesStepV1(blockListStepKeyV1("identity"), steps)).toBe(true);
    expect(blockListNamesStepV1("name", steps)).toBe(false);
  });
});
