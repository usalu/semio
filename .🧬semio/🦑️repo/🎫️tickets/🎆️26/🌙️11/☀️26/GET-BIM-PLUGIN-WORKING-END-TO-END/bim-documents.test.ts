import { expect, test } from "bun:test";
import { documentSteps, FIRST, SECOND } from "./bim-documents.ts";
import { createDriver } from "./bim-editor-driver.ts";
import { fakePage } from "./bim-fake-page.ts";
import { runSteps } from "./bim-steps.ts";

const run = async (rows: Record<string, number>, steps: readonly string[]) => {
  const { page, inputs } = fakePage({ rows });
  const driver = createDriver(page, "http://127.0.0.1:1", "/nowhere");
  const kept: string[] = [];
  const { results } = await runSteps(driver, () => documentSteps(driver), {}, { steps }, [], async (step) => { kept.push(step); }, () => undefined);
  return { results, inputs, kept };
};

test("a document that opens with walls is no new one, and the next step still runs", async () => {
  const { results, inputs, kept } = await run({ wall: 1 }, ["new", "rename"]);
  expect(results.map((row) => [row.step, row.passed])).toEqual([["new", false], ["rename", true]]);
  expect(results[0]!.findings).toEqual(["a new document: 1 walls, expected 0"]);
  expect(kept).toEqual(["01-new"]);
  expect(inputs).toContain("key Shift+F2");
  expect(inputs).toContain(`type ${FIRST}`);
});

test("switching opens the list by its shortcut and draws just before the other document opens", async () => {
  const { inputs } = await run({ wall: 1 }, ["switch"]);
  const keys = inputs.filter((input) => input === "key ControlOrMeta+o" || /^type 3</u.test(input));
  expect(keys).toEqual(["key ControlOrMeta+o", "type 3<90", "key ControlOrMeta+o", "key ControlOrMeta+o", "type 3<45", "key ControlOrMeta+o", "key ControlOrMeta+o"]);
  expect(FIRST).not.toBe(SECOND);
});
