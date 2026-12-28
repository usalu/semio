/** 🔬️ The shared new-drawing cases; Ajv independently holds each published request against the host's own request schema. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import access from "../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗿️artifact-access/🧬️schema/🔣️.json" with { type: "json" };
import { newDrawingCreated, newDrawingRequest } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

const ajv = new Ajv({ strict: false });
const args = ajv.compile(schema);
const published = ajv.compile({ $ref: "#/$defs/request", $defs: access.$defs });

for (const row of fixture.requests) test(row.name, () => {
  if (row.name !== "an unknown preset") expect(args(row.args)).toBe(true);
  const outcome = newDrawingRequest(row.args, fixture.mutationId), expected = row.outcome as Record<string, unknown>;
  if (!("request" in outcome)) return expect(outcome as unknown).toEqual(expected);
  expect(published(outcome.request)).toBe(true);
  const write = (outcome.request.writes as { name: string; inputs: { artboard: { width: number; height: number } } }[])[0]!;
  expect({ name: write.name, ...write.inputs.artboard }).toEqual(expected as never);
});

for (const row of fixture.answers) test(row.name, () => expect(newDrawingCreated(row.ok, row.value, row.code) as unknown).toEqual(row.outcome));
