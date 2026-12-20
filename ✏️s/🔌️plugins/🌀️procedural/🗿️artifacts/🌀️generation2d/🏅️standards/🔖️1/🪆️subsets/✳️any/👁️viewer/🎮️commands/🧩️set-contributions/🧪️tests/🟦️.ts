import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./🧫️fixtures/🔣️.json";

test("viewer contribution page contract and retry ownership", async () => {
  const validate = new Ajv().compile({ type: "object", required: ["json", "page", "pageCount"], additionalProperties: false, properties: { json: { type: "string" }, page: { type: "integer", minimum: 0, maximum: 4294967295 }, pageCount: { type: "integer", minimum: 0, maximum: 4294967295 } } });
  for (const value of cases.valid) expect(validate(value)).toBe(true);
  for (const value of cases.invalid) expect(validate(value)).toBe(false);
  const source = await Bun.file(new URL("../🦀️.rs", import.meta.url)).text();
  expect(source).toContain("sync_host_flow_extension_contributions_page");
  expect(source).toContain("invalidate_for_flow_extension_registry");
  expect(source).toContain("if !*registered");
});

test("viewer contribution invalidation settles its original work and retention before rearming", async () => {
  const source = await Bun.file(new URL("../../../🌐️flow-eval/👷️work.rs", import.meta.url)).text();
  const invalidation = source.indexOf("contribution_impl::invalidate(sessions.document, effect)");
  const work = source.indexOf("cx.consume_work(performed)", invalidation);
  const retention = source.indexOf("cx.consume_retained(progress)?", invalidation);
  const rearm = source.indexOf("preview::owe_attached_previews_carrying", invalidation);
  expect(invalidation).toBeGreaterThan(-1);
  expect(work).toBeGreaterThan(invalidation);
  expect(retention).toBeGreaterThan(work);
  expect(rearm).toBeGreaterThan(retention);
});
