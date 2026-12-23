/** 🧪️ The TypeScript registry and question tables follow the same fixtures as Rust, with d3-dsv and Ajv as oracles. */
import assert from "node:assert/strict";
import { csvParseRows } from "d3-dsv";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import registry from "./🧫️fixtures/🔣️registry.json";
import questions from "./🧫️fixtures/🔣️questions.json";
import { ioEntries } from "../🟦️.ts";
import { parseCsvRecords, questionsFromCsv, CsvQuestionError } from "../📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🟦️.ts";
import { questionGrid } from "../📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🟦️.ts";
import { parseFormsJsonDefinition } from "../📝️text/📸️snapshot/🔣️json/🟦️.ts";

/** 🛤️ The registry names exactly the hops Rust registers. */
export function testFormsIoRegistry(): void {
  const key = (entry: { from: string; into: string }) => `${entry.from}>${entry.into}`;
  const sorted = <T extends { from: string; into: string }>(entries: T[]) => [...entries].sort((left, right) => key(left).localeCompare(key(right)));
  assert.deepEqual(sorted(ioEntries), sorted(registry.entries as typeof ioEntries));
}

/** 📋️ A question table round-trips and every refusal names its place. */
export function testFormsQuestionCsv(): void {
  const validate = semioSchemaAjvV1().compile({ type: "array", minItems: 1, items: { type: "object", required: ["stepId", "question"], properties: { stepId: { type: "string" }, question: { type: "object", required: ["id", "label", "kind"], properties: { id: { type: "string" }, label: { type: "string" }, kind: { type: "string" } } } } } });
  assert.deepEqual(questionGrid(parseFormsJsonDefinition(questions.definition)), questions.grid);
  for (const table of questions.tables) {
    const body = table.csv.replace(/^\uFEFF/u, "");
    const oracle = csvParseRows(body);
    assert.deepEqual(parseCsvRecords(body).filter(record => record.length > 1 || record[0]), oracle.filter(record => record.length > 1 || record[0]), table.name);
    const parsed = questionsFromCsv(table.csv);
    assert.equal(validate(parsed), true, table.name);
    assert.deepEqual(parsed, table.questions, table.name);
  }
  for (const refusal of questions.refusals) {
    assert.throws(() => questionsFromCsv(refusal.csv), (error: unknown) => error instanceof CsvQuestionError && error.code === refusal.code && error.line === refusal.line && error.column === refusal.column, refusal.csv);
  }
}
