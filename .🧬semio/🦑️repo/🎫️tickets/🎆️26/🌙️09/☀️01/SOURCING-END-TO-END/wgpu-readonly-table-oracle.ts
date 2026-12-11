import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { tableSceneFromLanes } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📄️documents/🟦️.ts";

const input = JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📊️Table/🧪️tests/🧫️fixtures/readonly-table-accessibility.json", import.meta.url), "utf8"));
const validate = new Ajv({ allErrors: true }).compile({ type: "object", required: ["version", "columns", "rows", "selection", "visibleRowIds", "expected", "german", "retirement"], properties: { version: { const: 1 }, columns: { type: "array", minItems: 1, items: { type: "object", required: ["id", "label"], properties: { id: { type: "string" }, label: { type: "string" } } } }, rows: { type: "array", items: { type: "object", required: ["id"] } }, visibleRowIds: { type: "array", items: { type: "string" } }, expected: { type: "array" } } });
assert.ok(validate(input), JSON.stringify(validate.errors));
const columns = input.columns as Array<{ id: string; label: string }>;
const rows = input.rows as Array<Record<string, string>>;
const projected = [
  { role: "table", key: "host::readonly-table", depth: 0 },
  { role: "row", key: "host::readonly-header", depth: 1 },
  ...columns.map(column => ({ role: "columnheader", key: "host.header." + column.id, depth: 2, label: column.label })),
  ...rows.filter(row => input.visibleRowIds.includes(row.id)).flatMap(row => [
    { role: "row", key: "host.row." + row.id, depth: 1, selected: input.selection.selectedIds.includes(row.id) },
    ...columns.map(column => ({ role: "cell", key: "host.row." + row.id + ".cell." + column.id, depth: 2, label: row[column.id] })),
  ]),
];
const frameSchema = JSON.parse(readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📊️Table/🧬️schema/readonly-accessibility-frame.schema.json", import.meta.url), "utf8"));
const validateFrame = new Ajv({ allErrors: true }).compile(frameSchema);
assert.ok(validateFrame(input.expected), JSON.stringify(validateFrame.errors));
const selected = input.expected.find((node: { role: string; selected?: boolean }) => node.role === "row" && node.selected === true);
assert.ok(validateFrame([{ ...selected, target: input.expectedPick }]), JSON.stringify(validateFrame.errors));
assert.deepEqual(input.expectedPick, { rowId: "beam", domainId: input.selectionAddress.domain, granularityId: input.selectionAddress.granularity });
assert.deepEqual(projected, input.expected);
assert.deepEqual(input.german.columns.map((column: { id: string }) => input.german.rows[0][column.id]), input.german.expectedCells);
const spine = { columnsJson: "", rowsJson: "", readOnlyAccessibility: true };
const assembled = tableSceneFromLanes(spine, new Map([["framework.scene.table.columns", JSON.stringify(input.columns)], ["framework.scene.table.rows", JSON.stringify(input.rows)]]));
assert.equal(assembled.readOnlyAccessibility, true);
assert.deepEqual(JSON.parse(assembled.rowsJson), input.rows);
console.log("readonly table fixture: Ajv, independent projection and JS lanes agree");
