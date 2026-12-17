/** 🕰️ A published document load and its cancellation retain their exact operation owner. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createOperationDocumentLoadsV1 } from "../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const validate = new Ajv().compile({ type: "object", properties: { id: { type: "string" }, published: { type: "boolean" }, current: { type: "boolean" }, expect: { enum: ["committed", "cancelled", null] } }, required: ["id", "published", "current", "expect"], additionalProperties: false });

for (const row of fixture.lateCancel) test(`document-load cancellation ${row.id}`, async () => {
  expect(validate(row)).toBe(true);
  const loads = createOperationDocumentLoadsV1();
  const operation = { instanceId: 7, operation: 42n, generation: 3n };
  let current = true;
  const load = loads.begin("raster", operation, () => current)!;
  if (row.published) load.finish(true);
  current = row.current;
  const result = loads.cancel("raster", operation, () => current);
  if (!row.published) { expect(load.signal.aborted).toBe(true); load.finish(false); }
  expect(await result).toBe(row.expect ?? undefined);
  expect(await loads.cancel("other", operation)).toBeUndefined();
  expect(await loads.cancel("raster", { ...operation, generation: 4n })).toBeUndefined();
});
