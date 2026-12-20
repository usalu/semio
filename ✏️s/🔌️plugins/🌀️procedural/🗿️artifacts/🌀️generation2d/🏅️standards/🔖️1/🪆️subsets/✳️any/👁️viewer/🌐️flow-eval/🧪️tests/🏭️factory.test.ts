import { expect, test } from "bun:test";
import Ajv from "ajv";
import routes from "./🧫️factory.json";
import faultReplies from "./🧫️fault-replies.json";

test("viewer retained factory covers every independently declared route", async () => {
  const valid = new Ajv().compile({ type: "object", required: ["control", "contributions"], properties: { control: { type: "array", uniqueItems: true, minItems: 2, items: { type: "string" } }, contributions: { type: "array", uniqueItems: true, minItems: 1, items: { type: "string" } } } });
  expect(valid(routes)).toBe(true);
  const source = await Bun.file(new URL("../🏭️factory.rs", import.meta.url)).text();
  for (const id of [...routes.control, ...routes.contributions]) expect(source).toContain(`"${id}"`);
  expect(source).toContain("admit_retained_tool_producer");
  expect(source).toContain("ViewerFlowWork");
});

test("a failed host reply ends only its own outstanding preview invocation", async () => {
  const valid = new Ajv().compile({
    type: "array", minItems: 2,
    items: { type: "object", required: ["inFlight", "remaining", "owesTick"], additionalProperties: false,
      properties: { inFlight: { type: "integer", minimum: 1 }, remaining: { type: "integer", minimum: 0 }, owesTick: { const: false } } },
  });
  expect(valid(faultReplies)).toBe(true);
  for (const { inFlight, remaining } of faultReplies) expect(inFlight - remaining).toBe(1);
  const source = await Bun.file(new URL("../👷️work.rs", import.meta.url)).text();
  const settle = source.indexOf("settle_window_reply_key_original(key, true, grant)");
  expect(settle).toBeGreaterThan(-1);
  expect(source.indexOf("generation2d-viewer.extension-evaluation-failed", settle)).toBeGreaterThan(settle);
});

test("busy instance ownership is retryable on every retained preview route", async () => {
  const source = await Bun.file(new URL("../👷️work.rs", import.meta.url)).text();
  expect(source).not.toContain(".with_mut::<preview::PreviewEvalInstanceOwner");
  for (const stage of ["evaluationSettleFault", "evaluationReceive", "flowEvalEffect", "contributionsInvalidation"]) {
    expect(source).toContain(`ArtifactCommandWorkStep::Pending { stage: "${stage}"`);
  }
  expect(source.match(/\.with_original_mut::<preview::PreviewEvalInstanceOwner/g)).toHaveLength(4);
});
