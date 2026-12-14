import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const root = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const run = `${root}/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run`;
const exec = `${root}/⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs`;
const verify = `${root}/⌨️cli/🧭️repo-cli/🧰️tools/✅️verify/🦀️.rs`;
const source = (path: string) => readFileSync(path, "utf8");

test("tool callers select bounded admission according to the neutral opt-in policy", () => {
  const cases = JSON.parse(source(`${run}/🧪️tests/bounded-wait.json`));
  const valid = new Ajv().compile({
    type: "object",
    required: ["limitMilliseconds", "optIn", "cases"],
    properties: {
      limitMilliseconds: { type: "integer", minimum: 1 },
      optIn: { type: "string" },
      cases: { type: "array", minItems: 1, items: {
        type: "object", required: ["operation", "bounded"],
        properties: { operation: { type: "string" }, bounded: { type: "boolean" } }
      } }
    }
  });
  expect(valid(cases)).toBe(true);
  expect(cases.optIn).toContain("--light");
  expect(cases.cases.find((row: { operation: string }) => row.operation === "tool-query").bounded).toBe(true);
  expect(cases.cases.find((row: { operation: string }) => row.operation === "cargo").bounded).toBe(false);
  expect(source(exec)).toContain("tool_admission(root,operation,kind,language,cargo_tail,parsed.light)");
  expect(source(verify)).toContain("tool_admission(root, operation, kind, language, None, false)");
});
