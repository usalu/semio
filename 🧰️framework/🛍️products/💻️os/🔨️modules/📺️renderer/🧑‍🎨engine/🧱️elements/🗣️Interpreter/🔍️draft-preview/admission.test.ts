import { expect, test } from "bun:test";
import cases from "./admission.json";
import { admitsDraftResponse, queryDocumentDraft } from "./contract";

test("owner, window, revision and sequence all guard a response", () => {
  for (const row of cases) expect(admitsDraftResponse(row.expected, row.actual, row.active)).toBe(row.accepted);
});

test("retiring or replacing the actor while it answers drops the result", async () => {
  const identity = { owner: "a", window: "w", revision: "1", sequence: 2 };
  const request = { ...identity, sheet: "Sheet1", row: 1, column: 0, formula: "=1" };
  let active = true;
  let finish!: (value: typeof identity & { status: "value"; value: string }) => void;
  const answer = queryDocumentDraft(request, new AbortController().signal, () => ({ identity, active }), () => new Promise(resolve => { finish = resolve; }));
  active = false;
  finish({ ...identity, status: "value", value: "1" });
  expect(await answer).toBeUndefined();
});
