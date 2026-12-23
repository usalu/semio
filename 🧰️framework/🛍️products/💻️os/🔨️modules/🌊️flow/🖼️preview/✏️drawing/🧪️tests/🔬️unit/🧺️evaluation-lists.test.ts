/** 🧺️ Lists of drawings and node faults of one evaluation, walked by the third-party library lodash. */
import { expect, test } from "bun:test";
import cloneDeepWith from "lodash/cloneDeepWith";
import pickBy from "lodash/pickBy";
import fixture from "../🧫️fixtures/🧺️evaluation-lists/🔣️.json" with { type: "json" };

type Row = Record<string, unknown>;

for (const row of fixture.cases) test(row.name, () => {
  const drawings: unknown[] = [];
  cloneDeepWith(row.evaluation, (value: Row | undefined) => {
    if (value?.["$schema"] === "draw.drawing") drawings.push(value["handle"]);
    return undefined;
  });
  expect(drawings).toEqual(row.drawings);
  const evaluation = row.evaluation as Row;
  const faults = typeof evaluation["error"] === "string"
    ? [{ node: "", message: evaluation["error"] }]
    : Object.entries(pickBy(evaluation as Record<string, { error?: string; out: Row }>, (entry) => typeof entry.error === "string" && entry.out["errorSource"] === undefined)).map(([node, entry]) => ({ node, message: entry.error }));
  expect(faults).toEqual(row.faults);
});
