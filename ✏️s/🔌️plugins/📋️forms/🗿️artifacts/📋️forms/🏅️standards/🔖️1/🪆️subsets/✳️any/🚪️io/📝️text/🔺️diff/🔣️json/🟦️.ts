import { parseFormsDiff, type FormsDiff } from "../../../../🧬️schema/🔺️diff/🟦️.ts";
import { parseSchemaRecord } from "@semio-tech/framework/schema/record";
import { parseFormsJsonValue, parseFormsJsonCondition, parseFormsJsonResponse, parseFormsJsonQuestion, parseFormsJsonScore } from "../../📸️snapshot/🔣️json/🟦️.ts";

type Row = Record<string, unknown>;
const map = (list: unknown, row: (item: Row) => Row): unknown => Array.isArray(list) ? list.map(item => row(item as Row)) : list;
const change = (item: Row): Row => item.value === null ? item : item.field === "default" || item.field === "params" ? { ...item, value: parseFormsJsonValue(item.value) } : item.field === "condition" || item.field === "expression" ? { ...item, value: parseFormsJsonCondition(item.value) } : item.field === "score" ? { ...item, value: parseFormsJsonScore(item.value) } : item;
const questions = (delta: Row): Row => ({ ...delta, inserted: map(delta.inserted, item => ({ ...item, row: parseFormsJsonQuestion(item.row) })), modified: map(delta.modified, item => ({ ...item, patch: { ...(item.patch as Row), changes: map((item.patch as Row).changes, change) } })) });
const step = (value: unknown): Row => {
  const row = value as Row;
  return { ...row, ...(row.condition === undefined ? {} : { condition: parseFormsJsonCondition(row.condition) }), blocks: Array.isArray(row.blocks) ? row.blocks.map(parseFormsJsonQuestion) : row.blocks };
};
const patch = (value: Row): Row => {
  const condition = value.condition as Row | null | undefined, blocks = value.blocks as Row | null | undefined;
  return { ...value, ...(condition && condition.value !== null ? { condition: { ...condition, value: parseFormsJsonCondition(condition.value) } } : {}), ...(blocks ? { blocks: questions(blocks) } : {}) };
};

/** 🔺️ Decode a sparse Forms JSON transport delta: the literal payloads of its rows become intrinsic values. */
export function parseFormsJsonDiff(value: unknown): FormsDiff {
  const row: Row = { ...parseSchemaRecord(value, ["schema", "id", "version", "title", "steps", "responses", "description", "welcome", "thanks", "settings", "results", "theme"]) };
  if (row.steps !== undefined) { const delta = row.steps as Row; row.steps = { ...delta, inserted: map(delta.inserted, item => ({ ...item, row: step(item.row) })), modified: map(delta.modified, item => ({ ...item, patch: patch(item.patch as Row) })) }; }
  if (row.responses !== undefined) { const delta = row.responses as Row; row.responses = { ...delta, inserted: map(delta.inserted, item => ({ ...item, row: parseFormsJsonResponse(item.row) })) }; }
  return parseFormsDiff(row);
}
