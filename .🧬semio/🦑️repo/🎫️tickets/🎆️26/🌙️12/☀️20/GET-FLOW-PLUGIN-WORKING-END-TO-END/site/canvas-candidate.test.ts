import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./canvas-candidate.json" with { type: "json" };
import { canvasOptionsV1, canvasGpuArgsV1 } from "./canvas-candidate.ts";

test("neutral command cases agree with an independent JSON schema and the parser", () => {
  const valid = new Ajv().compile({type: "array", items: {type: "object", required: ["args", "mode", "channel"], additionalProperties: false, properties: {args: {type: "array", items: {type: "string"}}, mode: {enum: ["candidate", "origin", "self-test", "invalid"]}, channel: {type: ["string", "null"]}}}});
  expect(valid(cases)).toBe(true);
  const candidate = new Ajv().compile({type: "array", contains: {type: "string", pattern: "^--candidate=.+"}});
  const origin = new Ajv().compile({type: "array", contains: {type: "string", pattern: "^https?://"}});
  const self = new Ajv().compile({type: "array", contains: {const: "--self-test"}});
  for (const c of cases) {
    const matches = [candidate(c.args), origin(c.args), self(c.args)];
    const mode = matches.filter(Boolean).length !== 1 ? "invalid" : matches[0] ? "candidate" : matches[1] ? "origin" : "self-test";
    expect(c.mode).toBe(mode);
    if (c.mode === "invalid") expect(() => canvasOptionsV1(c.args)).toThrow();
    else { const result = canvasOptionsV1(c.args); expect(result.mode).toBe(c.mode); expect(result.channel ?? null).toBe(c.channel); }
  }
  expect(canvasGpuArgsV1("darwin")).toContain("--use-angle=metal");
  expect(canvasGpuArgsV1("linux")).not.toContain("--use-angle=metal");
  expect(canvasGpuArgsV1("win32")).not.toContain("--use-angle=metal");
});

test("candidate check binds and rechecks the official receipt", async () => {
  const source = await Bun.file(new URL("../canvas-layout-check.ts", import.meta.url)).text();
  expect(source).toContain("readSitePromotionCandidateV1(candidate, receiptSha256)");
  expect(source).toContain("serveFlowSiteV1(candidate, 0, files)");
  expect(source).toContain("await binding.receiptHash() === binding.receiptSha256");
  expect(source).toContain("mkdtemp(");
  expect(source).toContain("FRAME_BUDGET_MS * 1.2");
});
