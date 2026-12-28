import { expect, test } from "vitest";
import Ajv from "ajv";
import fixture from "./🧫️.json";
import { stepMapDraft, type MapDraft, type MapDraftAction, type MapPathTool } from "../🟦️.ts";

test("draft actions match language-neutral vectors", () => {
  const validate = new Ajv().compile({ type: "object", required: ["cases"], properties: { cases: { type: "array", minItems: 5, items: { type: "object", required: ["tool", "draft", "action", "expected"] } } } });
  expect(validate(fixture)).toBe(true);
  for (const row of fixture.cases) {
    const result = stepMapDraft(row.tool as MapPathTool, row.draft as unknown as MapDraft, row.action as unknown as MapDraftAction, ([x, y]) => ({ x, y }));
    expect(JSON.parse(JSON.stringify(result))).toEqual(row.expected);
  }
});
