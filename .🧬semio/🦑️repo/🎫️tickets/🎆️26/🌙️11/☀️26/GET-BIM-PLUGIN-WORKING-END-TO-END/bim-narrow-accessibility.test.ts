import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import vectors from "./bim-narrow-accessibility.vectors.json" with { type: "json" };
import schema from "./bim-narrow-accessibility.schema.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { auditFocus, namedRole, tabUntil } from "./bim-narrow-accessibility.ts";

test("neutral vectors are closed and the real source fixture matches its pin", () => {
  expect(validateJsonSchemaSubset(schema as never, vectors, schema as never)).toEqual([]);
  expect(createHash("sha256").update(readFileSync(vectors.fixture.path)).digest("hex")).toBe(vectors.fixture.sha256);
  for (const row of vectors.audit) expect(auditFocus(row)).toBe(row.expected);
  const snapshot = JSON.parse(readFileSync("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/🧗️wall-depth/🏠️attic/📸️snapshot/🔣️.json", "utf8"));
  expect(Object.keys(snapshot.walls)).toHaveLength(vectors.fixture.expectedWalls);
});

test("an accessible role must have a nonblank name", () => {
  expect(namedRole("- button \"Inspect\"", "button")).toBe(true);
  expect(namedRole("- button", "button")).toBe(false);
  expect(namedRole("- radio \"  \"", "radio")).toBe(false);
});


test("tab traversal is bounded and rejects escaping the dialog", async () => {
  let presses = 0;
  const page = {keyboard: {press: async () => { presses++; }}, evaluate: async () => ({scrollWidth: 390, clientWidth: 390, focused: true, visible: true, unobscured: true})};
  const target = {evaluate: async () => presses === 3};
  const dialog = {locator: () => ({count: async () => 1})};
  await tabUntil(page, target, dialog);
  expect(presses).toBe(3);
  presses = 0;
  await expect(tabUntil(page, target, {locator: () => ({count: async () => 0})})).rejects.toThrow("escaped");
  expect(presses).toBe(1);
  presses = 0;
  await expect(tabUntil(page, {evaluate: async () => false})).rejects.toThrow("tab limit");
  expect(presses).toBe(vectors.maxTabs);
});
