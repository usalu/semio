/** 🔬️ Validates the shared sweep cases and checks list union with Lodash. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import concat from "lodash/concat";
import isEqual from "lodash/isEqual";
import uniqWith from "lodash/uniqWith";
import type { UiValue } from "@semio-tech/framework-manifest/ui-contract-and-canvas-types";
import { mergeSweptArgs } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

const ajv = new Ajv({ strict: false });
type Row = Record<string, UiValue>;
const validateCase = ajv.compile<{ name: string; rows: Row[]; merged: Row | null }>(schema);

test.each(fixture.cases)("$name", (example: unknown) => {
  if (!validateCase(example)) throw new Error(ajv.errorsText(validateCase.errors));
  const { rows } = example;
  expect(mergeSweptArgs(rows)).toEqual(example.merged);

  if (example.merged === null) return;
  for (const [field, value] of Object.entries(example.merged)) {
    if (!Array.isArray(value)) continue;
    const items = concat<unknown>([], ...rows.map((row) => row[field]));
    expect(uniqWith(items, isEqual)).toEqual(value);
  }
});
