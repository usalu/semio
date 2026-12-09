import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
const here = dirname(fileURLToPath(import.meta.url));
describe("demo-session", () => {
  it("ships a command session with real steps", () => {
    const text = readFileSync(join(here, "../../🖼️assets/🎮️.cmd.semio"), "utf8");
    expect(text.length).toBeGreaterThan(64);
    expect(text.startsWith("semio norm.en1990.cmd v1\n")).toBe(true);
    expect(text).toContain("\nsteps=[\n");
    expect(text).toContain("\nexampleId=high-consequence-office\n");
    const lines = text.split("\n");
    const steps = lines.slice(lines.indexOf("steps=[") + 1, lines.indexOf("]")).map((line) => line.trim());
    expect(steps[0]).toBe("setActiveExample exampleId=high-consequence-office");
    expect(steps[1].split(" ")[0]).toBe("evaluateUnits");
  });
});
