import{parseChangeBlockField,type ChangeBlockField,type BlockField}from"../../../../../🧬️schema/🧬️mutations/🎛️change-block-field/🦠️mutation/🟦️.ts";
import{parseSchemaRecord}from"@semio-tech/framework/schema/record";
import {parseFormsJsonValue,formsValueJsonProjection,parseFormsJsonCondition,formsConditionJson,parseFormsJsonScore,formsScoreJson} from "../../../📸️snapshot/🔣️json/🟦️.ts";

const literal = (field: unknown, value: unknown): unknown => value === null || value === undefined ? value : field === "default" || field === "params" ? parseFormsJsonValue(value) : field === "condition" || field === "expression" ? parseFormsJsonCondition(value) : field === "score" ? parseFormsJsonScore(value) : value;
const projected = (change: BlockField): unknown => change.value === null ? null : change.field === "default" || change.field === "params" ? formsValueJsonProjection(change.value) : change.field === "condition" || change.field === "expression" ? formsConditionJson(change.value) : change.field === "score" ? formsScoreJson(change.value) : change.value;

/** 🎛️ Decode only the literal payload fields of the JSON mutation transport, the written value and the replaced one. */
export function parseFormsJsonChangeBlockField(input: unknown): ChangeBlockField {
  const row = { ...parseSchemaRecord(input, ["mutation", "blockId", "field", "value", "expected"]) };
  row.value = literal(row.field, row.value);
  if (row.expected !== undefined && row.expected !== null) {
    const expected = parseSchemaRecord(row.expected, ["field", "value"]);
    row.expected = { field: expected.field, value: literal(expected.field, expected.value) };
  }
  return parseChangeBlockField(row);
}

/** 🎛️ Project the authored mutation value into JSON without changing metadata fields. */
export function formsBlockFieldJson(change: BlockField | ChangeBlockField): unknown {
  const expected = (change as ChangeBlockField).expected;
  return { ...change, value: projected(change), ...(expected ? { expected: { field: expected.field, value: projected(expected) } } : {}) };
}
