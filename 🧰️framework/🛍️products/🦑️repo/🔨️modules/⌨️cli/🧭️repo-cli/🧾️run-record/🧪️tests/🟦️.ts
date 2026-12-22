import { expect, test } from "bun:test";
import { projectRunOutcomeV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️";
import schema from "../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

test("run ids match the declared pattern", () => {
  const pattern = new RegExp(schema.definitions.Policy.const.idPattern);
  for (const row of fixture.ids) expect(pattern.test(row.id), row.id).toBe(row.valid);
});

test("receipt verdicts match the TypeScript projection", () => {
  for (const row of fixture.records) {
    const verdict = projectRunOutcomeV1(row.record as Parameters<typeof projectRunOutcomeV1>[0], () => (row.owner === "gone" ? "gone" : "unknown") as never, 0);
    expect(verdict, row.name).toBe(row.receipt.verdict as typeof verdict);
  }
});
