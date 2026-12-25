import { describe, expect, test } from "bun:test";
import { examplesForLanguageV1 } from "../../🟦️.ts";

const ids = (list: readonly { id: string }[]) => list.map(example => example.id);
const examples = ["demo", "demo@de", "column"].map(id => ({ id }));

describe("examples by interface language", () => {
  test("a counterpart takes its example's place in its language only", () => {
    expect(ids(examplesForLanguageV1(examples, "de"))).toEqual(["demo@de", "column"]);
    expect(ids(examplesForLanguageV1(examples, "de-CH"))).toEqual(["demo@de", "column"]);
    expect(ids(examplesForLanguageV1(examples, "en"))).toEqual(["demo", "column"]);
    expect(ids(examplesForLanguageV1(examples, "fr"))).toEqual(["demo", "column"]);
  });
});
