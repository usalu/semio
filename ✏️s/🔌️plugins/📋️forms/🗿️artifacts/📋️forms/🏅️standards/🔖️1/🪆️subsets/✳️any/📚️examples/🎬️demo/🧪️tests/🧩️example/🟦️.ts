import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "../../../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";
import workshop from "../../../../🖼️assets/🧩️templates/🎓️workshop/🔣️.json";
const here = dirname(fileURLToPath(import.meta.url));
describe("demo", () => {
  it("ships primary asset", () => {
    expect(readFileSync(join(here, "../../../../🖼️assets/🎬️demo/🗣️.dsl.semio"), "utf8").length).toBeGreaterThan(8);
  });
  it("is the workshop registration with its example responses and no extension or repository picture", () => {
    const text = readFileSync(join(here, "../../../../🖼️assets/🎬️demo/🗣️.dsl.semio"), "utf8");
    expect(text).toContain("id=workshop ");
    expect(text).toContain("made-up examples");
    expect(new Set(text.match(/\bexample-\d+\b/g)).size).toBe(10);
    for (const step of workshop.definition.steps) for (const question of step.blocks) expect(text).toContain(`{ id=${question.id} `);
    expect(/buildingComponent|kind=image|kind=file/.test(text)).toBe(false);
  });
});
