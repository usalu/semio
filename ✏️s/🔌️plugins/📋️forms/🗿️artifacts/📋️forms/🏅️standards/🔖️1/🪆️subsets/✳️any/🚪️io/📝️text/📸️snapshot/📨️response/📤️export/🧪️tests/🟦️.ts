import {parseFormsJsonDefinition, parseFormsJsonResponse} from "../../../🔣️json/🟦️.ts";
import assert from "node:assert/strict";
import { map } from "lodash";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import fixture from "./🧫️fixtures/🔣️.json";
import responseSchema from "../../../../../../🧬️schema/📨️response/🔣️.json";
import { exportResponses, exportResponseChunks, responseRows, safeCell } from "../🟦️.ts";

/** 📤️ Exports retain typed answer values and the labels captured at submission. */
export function testFormsResponseExport(): void {
  const validate = semioSchemaAjvV1().compile({ type: "array", items: responseSchema });
  const definition = parseFormsJsonDefinition(fixture.definition);
  for (const item of fixture.injections) assert.equal(safeCell(item.text), item.cell);
  const cases = [...fixture.cases.map(test => ({ ...test, definition: "definition" in test ? parseFormsJsonDefinition(test.definition) : definition })), { ...fixture.parts, definition: parseFormsJsonDefinition(fixture.parts.definition) }];
  for (const test of cases) {
    const { definition } = test;
    const responses = test.responses.map(parseFormsJsonResponse);
    assert.deepEqual(responseRows(definition, responses), test.rows, test.name);
    assert.equal(exportResponses(definition, responses, "csv"), test.csv, test.name);
    assert.equal([...exportResponseChunks(definition, responses, "csv")].join(""), test.csv, test.name);
    const scores = "scores" in test ? test.scores as object[] : undefined, records = scores ? test.responses.map((response, at) => ({ ...response, score: scores[at] })) : test.responses;
    assert.deepEqual(JSON.parse([...exportResponseChunks(definition, responses, "json")].join("")), records, test.name);
    const interrupted = exportResponseChunks(definition, responses, "json");
    interrupted.next();
    interrupted.return();
    assert.equal(interrupted.next().done, true, "cancelled export does not continue");
    const json = JSON.parse(exportResponses(definition, responses, "json"));
    assert.equal(validate(json.map(({ score: _, ...response }: Record<string, unknown>) => response)), true, test.name);
    assert.deepEqual(json, records, test.name);
  }
  const size = 256;
  const rows = Array.from({ length: size }, (_, index) => ({ value: `r${index}`, label: `Row ${index}` }));
  const definitionLarge = parseFormsJsonDefinition({ steps: [{ id: "s", title: "S", blocks: [{ id: "grid", label: "Grid", kind: "matrix", rows, options: [{ value: "yes", label: "Yes" }] }] }] });
  const responseLarge = parseFormsJsonResponse({ id: "r", submittedAt: 0, definitionVersion: "v", answers: [{ questionId: "grid", label: "Grid", kind: "matrix", value: Object.fromEntries(rows.map(row => [row.value, "yes"])) }] });
  type Some = (this: unknown[], predicate: (value: unknown, index: number, array: unknown[]) => unknown, receiver?: unknown) => boolean;
  const prototype = Array.prototype as unknown as { some: Some }, original = prototype.some;
  let probes = 0;
  prototype.some = function (predicate, receiver) {
    const first = this[0] as { kind?: string } | undefined;
    if (first?.kind !== "row") return original.call(this, predicate, receiver);
    return original.call(this, (value, index, array) => { probes++; return predicate.call(receiver, value, index, array); });
  };
  try {
    const actual = responseRows(definitionLarge, [responseLarge]);
    assert.deepEqual(actual[0]!.slice(2), map(rows, row => `Grid [${row.label}]`));
    assert.deepEqual(actual[1]!.slice(2), map(rows, () => "Yes"));
    assert.ok(probes <= size * 2, `matrix row lookup made ${probes} comparisons`);
  } finally { prototype.some = original; }
}
