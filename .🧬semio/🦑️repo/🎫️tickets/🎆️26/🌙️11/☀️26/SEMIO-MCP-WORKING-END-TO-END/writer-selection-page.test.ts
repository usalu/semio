import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/📃️text-selection/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import fixture from "./writer-selection-page-fixture.json" with { type: "json" };
import { parseWindowSelectionReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/📃️text-selection/🟦️.ts";

const ajv = new Ajv().compile(schema);
function check(value: unknown, accepted: boolean) {
  expect(ajv(value)).toBe(accepted);
  expect(validateJsonSchemaSubset(schema, value).length === 0).toBe(accepted);
  if (accepted) expect(parseWindowSelectionReceiptV1(value)).toEqual(value);
  else expect(() => parseWindowSelectionReceiptV1(value)).toThrow();
}

test("actual Writer selection receipt accepts a range or a cleared selection", () => {
  for (const page of [fixture.selected, fixture.cleared]) {
    check(page, true);
    expect(BigInt(page.generationAfter)).toBe(BigInt(page.generationBefore) + 1n);
  }
  expect(fixture.selected.selection).not.toBeNull();
  expect(fixture.cleared.selection).toBeNull();
});

test("receipt fields are required and closed around the exact operation", () => {
  for (const field of schema.required) {
    const page: Record<string, unknown> = { ...fixture.selected };
    delete page[field];
    check(page, false);
  }
  check({ ...fixture.selected, legacyHandle: "someone-else" }, false);
  check({ ...fixture.selected, instanceId: 0 }, true);
  check({ ...fixture.selected, instanceId: -1 }, false);
  check({ ...fixture.selected, instanceId: 4294967296 }, false);
  check({ ...fixture.selected, selection: { ...fixture.selected.selection, extra: 1 } }, false);
});

test("U64 receipt fields preserve exact decimal boundaries", () => {
  const page = fixture.selected;
  for (const [value, accepted] of [
    ["0", true], ["01", false], ["-1", false], [1, false],
    ["9007199254740993", true], ["18446744073709551614", true],
    ["18446744073709551615", true], ["18446744073709551616", false],
    ["184467440737095516150", false], ["18446744073709551602", true],
  ] as const) {
    check({ ...page, actionSequence: value }, accepted && value !== "0");
    check({ ...page, selection: { ...page.selection, end: value } }, accepted);
  }
});

test("the parser requires a single committed generation and a bounded UTF-8 address", () => {
  const page = fixture.selected;
  for (const generationAfter of [page.generationBefore, "18", "21"]) {
    const changed = { ...page, generationAfter };
    expect(ajv(changed)).toBe(true);
    expect(() => parseWindowSelectionReceiptV1(changed)).toThrow("invalid-transition");
  }
  expect(parseWindowSelectionReceiptV1({ ...page, windowId: "窗".repeat(341) }).windowId.length).toBe(341);
  const oversized = { ...page, windowId: "窗".repeat(342) };
  expect(ajv(oversized)).toBe(true);
  expect(() => parseWindowSelectionReceiptV1(oversized)).toThrow("invalid-address");
});
