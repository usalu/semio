import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const root = "🧰️framework/🔨️modules/🖱️ui/";
const source = readFileSync(`${root}🎯️targets/🧊️wgpu/🎟️prepared/🔧️render-job-state-and-close/🦀️.rs`, "utf8");
const callers = ["🧪️tests/♻️physical-job-close/🎟️prepared/🦀️.rs", "🧪️tests/🔬️targets-wgpu-prepared-unit/🦀️.rs"];

test("admitted input has read-only external access", () => {
  const owner = source.split("pub struct PreparedRenderJob {")[1].split("\n}")[0];
  expect(owner).toContain("pub(super) input: Option<PreparedRenderInput>");
  expect(owner).not.toContain("pub input: Option<PreparedRenderInput>");
  expect(source).toContain("pub fn input(&self) -> Option<&PreparedRenderInput>");
  for (const caller of callers) {
    const text = readFileSync(root + caller, "utf8");
    expect(text).toContain("job.input()");
    expect(text).not.toMatch(/job\.input\s*\./);
  }
});
