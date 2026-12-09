import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "../../../../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";
const here = dirname(fileURLToPath(import.meta.url));
describe("demo-session", () => {
  it("ships primary asset", () => {
    const text = readFileSync(join(here, "../../🖼️assets/🎮️.cmd.semio"), "utf8");
    expect(text.length).toBeGreaterThan(64);
    expect(text.startsWith("semio animate.presentation.cmd v1\n")).toBe(true);
    expect(text).toContain("setActiveExample");
  });
});
