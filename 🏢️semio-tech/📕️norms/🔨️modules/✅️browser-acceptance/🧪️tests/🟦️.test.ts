import { expect, test } from "bun:test";
import Ajv from "ajv";
import isEqual from "lodash/isEqual.js";
import recalculation from "./🔣️recalculation.json";
import { JSDOM } from "jsdom";
import fixture from "./🔣️.json";
import cacheFixture from "./🔣️cache-reuse.json";
import schema from "../🧬️schema.json";
import { normsAuthoredResultAcceptedV1, normsExampleCommittedV1, normsAcceptanceSelectionV1, normsCheckRowsV1, normsRecalculatedV1, normsCacheReuseAcceptedV1, normsChecksRenderedV1, normsLandingAcceptedV1, normsPaneAcceptedV1 } from "../🟦️.ts";

const ajv = new Ajv();
const landing = ajv.compile({ type: "object", required: ["cards", "decoded", "wasmRequests", "errors"], properties: { cards: { const: 15 }, decoded: { const: true }, wasmRequests: { const: 0 }, errors: { type: "array", maxItems: 0 } } });
const pane = ajv.compile({ type: "object", required: ["shell", "checks", "errors"], properties: { shell: { const: true }, checks: { const: true }, errors: { type: "array", maxItems: 0 } } });
for (const { name, valid, ...value } of cacheFixture) test(`cache ${name}`, () => {
  const contract = schema.definitions.CacheReuse;
  const oracle = ajv.compile({ allOf: [contract, { type: "object", properties: { coldVersions: { type: "array", items: { const: value.release } } } }] });
  expect(oracle(value)).toBe(valid);
  expect(normsCacheReuseAcceptedV1(value)).toBe(valid);
});
for (const row of fixture.landing) test(`landing ${row.name}`, () => { expect(landing(row.value)).toBe(row.valid); expect(normsLandingAcceptedV1(row.value)).toBe(row.valid); });
for (const row of fixture.pane) test(`pane ${row.name}`, () => { expect(pane(row.value)).toBe(row.valid); expect(normsPaneAcceptedV1(row.value)).toBe(row.valid); });
for (const row of fixture.renderedChecks) test(`rendered checks ${row.name}`, () => {
  const dom = new JSDOM(row.html, { runScripts: "outside-only" });
  const scope = dom.window.document.querySelector(`[data-layered-pane="${row.variant}"][data-opened] [data-surface-window-id$="checks"]`);
  const oracle = !!scope && !scope.querySelector('[id*="norm-checks.summary.pending"]') && [...scope.querySelectorAll('[role="treeitem"][id*="norm-checks-check-"]')].some(item => !!item.textContent?.trim());
  expect(oracle).toBe(row.valid);
  expect(dom.window.eval(`(${normsChecksRenderedV1.toString()})(${JSON.stringify(row.variant)})`)).toBe(row.valid);
  dom.window.close();
});

for (const row of recalculation) test(`recalculation ${row.name}`, () => {
  const oracle = row.before.some(before => before.values.length > 0 && row.after.some(after => after.id === before.id && after.label === before.label && after.values.length > 0 && !isEqual(before.values, after.values)));
  expect(oracle).toBe(row.valid);
  expect(normsRecalculatedV1(row.before, row.after)).toBe(row.valid);
});

test("acceptance selection preserves the full gate and focuses EN 1993", () => {
  expect(normsAcceptanceSelectionV1().variants).toEqual(schema.definitions.Policy.const.variants);
  expect(normsAcceptanceSelectionV1().locales).toEqual(schema.definitions.Policy.const.locales);
  expect(normsAcceptanceSelectionV1("en1993")).toEqual({ locales: [], variants: ["en1993"] });
  expect(() => normsAcceptanceSelectionV1("unknown")).toThrow();
});

test("reads visible settled check labels without the changing utilisation bar", () => {
  const dom = new JSDOM(`<div data-layered-pane="en1993" data-opened><div data-surface-window-id="norm-checks"><div role="treeitem" id="norm-checks-check-0"><span data-slot="tree-label">✓ 25% ███┃░░ Member</span></div></div></div>`, { runScripts: "outside-only" });
  dom.window.eval(`HTMLElement.prototype.getClientRects = () => [1]`);
  const read = () => dom.window.eval(`(${normsCheckRowsV1.toString()})("en1993")`) as { id: string; label: string; values: string[] }[];
  expect(read()).toEqual([{ id: "norm-checks-check-0", label: "Member", values: ["25%"] }]);
  dom.window.document.querySelector("[data-slot=tree-label]")!.textContent = "✓ 30% ████┃░ Member";
  expect(read()).toEqual([{ id: "norm-checks-check-0", label: "Member", values: ["30%"] }]);
  dom.window.document.querySelector("[data-surface-window-id]")!.insertAdjacentHTML("beforeend", "<div id=\"norm-checks.summary.pending\"></div>");
  expect(read()).toEqual([]);
  dom.window.close();
});

test("example receipt binds the active label and input sequence", () => {
  const dom = new JSDOM(`<button id="picker" data-commit-sequence="7">HEB 240</button>`, { runScripts: "outside-only" });
  const read = (expected: string, after: number) => dom.window.eval(`(${normsExampleCommittedV1.toString()})(${JSON.stringify({ selector: "#picker", expected, after })})`);
  expect(read("HEB 240", 6)).toBe(true);
  expect(read("other", 6)).toBe(false);
  expect(read("HEB 240", 7)).toBe(false);
  dom.window.document.querySelector("#picker")!.setAttribute("data-commit-sequence", "0");
  expect(read("HEB 240", -1)).toBe(false);
  dom.window.close();
});

test("authored result requires the matching named row and rounded fixture values", () => {
  const before = [{ id: "a", label: "SLS deflection", values: ["30 %"] }], after = [{ id: "a", label: "SLS deflection", values: ["61 %"] }];
  expect(normsAuthoredResultAcceptedV1(before, after, "SLS deflection", 0.3031, 0.6062)).toBe(true);
  expect(normsAuthoredResultAcceptedV1(before, [{ ...after[0]!, id: "b" }], "SLS deflection", 0.3031, 0.6062)).toBe(false);
  expect(normsAuthoredResultAcceptedV1(before, [{ ...after[0]!, values: ["60 %"] }], "SLS deflection", 0.3031, 0.6062)).toBe(false);
});
