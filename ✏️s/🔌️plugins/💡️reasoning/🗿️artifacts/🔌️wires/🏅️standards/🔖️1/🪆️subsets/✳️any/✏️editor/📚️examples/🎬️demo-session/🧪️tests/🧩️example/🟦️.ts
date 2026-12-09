import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
const here = dirname(fileURLToPath(import.meta.url));
describe("demo-session", () => {
  it("ships a wires document with its identity nodes", () => {
    const text = readFileSync(join(here, "../../🖼️assets/🗣️.dsl.semio"), "utf8");
    expect(text.length).toBeGreaterThan(64);
    expect(text.startsWith("semio reasoning.wires.dsl v1\n")).toBe(true);
    expect(text).toContain("\nfixture-root=0 meta-root=1 content=child_id=");
  });
});
