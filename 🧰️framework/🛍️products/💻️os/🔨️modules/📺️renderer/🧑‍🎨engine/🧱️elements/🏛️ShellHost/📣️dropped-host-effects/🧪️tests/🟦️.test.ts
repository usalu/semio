import { expect, test } from "vitest";
import { droppedPassIsPersonsV1, reportDroppedHostEffectsV1 } from "../🟦️.ts";
import cases from "./🔣️cases.json" with { type: "json" };

test("only the loss of a person's work is a message to the person", () => {
  for (const row of cases.rows) {
    const records = row.inputs.map((input) => ({ inputSeq: input.inputSeq, origin: input.origin as "user", causedBy: input.causedBy }));
    const persons = droppedPassIsPersonsV1(records, row.pass);
    expect(persons, row.name).toBe(row.notice);
    const shown: string[] = [];
    reportDroppedHostEffectsV1(["requestSync"], persons, "de", (text) => shown.push(text));
    expect(shown, `${row.name}: a sync request is nothing to lose`).toEqual([]);
    reportDroppedHostEffectsV1(["requestSync", { setActiveUtility: {} }], persons, "de", (text) => shown.push(text));
    expect(shown.length, row.name).toBe(row.notice ? 1 : 0);
  }
});
