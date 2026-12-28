/** 🔐️ The current writer catalogue does not authorize automatic whole-image retirement. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "../../../🧬️schema/🔣️.json" with { type: "json" };
import { IMAGE_SLACK_V1, collectImageSlackV1, decideImageSlackV1, describeImageSlackV1 } from "../../🟦️.ts";

test("the published default is complete and aligned with current writers", async () => {
  const shape = { type: "object", required: ["version", "minimumSlackBytes", "minimumSlackPercent", "filesystemOverheadBytes", "regrowProfiles", "servingProfiles", "reclaimProfiles", "command", "reclaimCommand"], properties: { version: { const: 1 }, minimumSlackBytes: { type: "number", minimum: 1 }, minimumSlackPercent: { type: "number", minimum: 0 }, filesystemOverheadBytes: { type: "number", minimum: 0 }, regrowProfiles: { type: "array", items: { type: "string" } }, servingProfiles: { type: "array", items: { type: "string" } }, reclaimProfiles: { type: "array", items: { type: "string" } }, command: { type: "string", minLength: 1 }, reclaimCommand: { type: "string", minLength: 1 } }, additionalProperties: false };
  expect(new Ajv({ strict: false }).compile(shape)(IMAGE_SLACK_V1)).toBe(true);
  expect(schema.definitions.Writers.const.some((row) => row.id === "image-slack")).toBe(false);
  expect(IMAGE_SLACK_V1.regrowProfiles).toEqual([]);
  expect(IMAGE_SLACK_V1.reclaimProfiles).toEqual([]);
  expect(IMAGE_SLACK_V1.servingProfiles).toEqual(fixture.expected.serving);
  const decisions = decideImageSlackV1(fixture.rows, 1);
  expect(decisions.every((row) => row.action === "skip")).toBe(true);
  expect(decisions.find((row) => row.id === "graph")?.reason).toBe("serving");
  const calls: string[] = [];
  const result = await collectImageSlackV1({ rows: fixture.rows, targetFreeBytes: 1, freeBytes: () => 0, language: "en", retire: async (id) => { calls.push(id); return { kind: "retired" }; }, reclaim: async (id) => { calls.push(id); return { kind: "reclaimed" }; } });
  expect(calls).toEqual([]);
  expect(result.retired).toEqual(fixture.expected.retired);
  expect(result.reclaimed).toEqual(fixture.expected.reclaimed);
  expect(describeImageSlackV1(fixture.rows).bytes).toBe(0);
});
