import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
import { id, label } from "../../../🖼️emblem-study/🟦️.ts";
const here = dirname(fileURLToPath(import.meta.url));
describe("demo", () => {
  it("ships primary asset", () => {
    expect(readFileSync(join(here, "../../../../🖼️assets/🎬️demo/🗣️.dsl.semio"), "utf8").length).toBeGreaterThan(8);
  });
});

describe("emblem study", () => {
  it("references the shipped emblem at its actual dimensions", () => {
    const text = readFileSync(join(here, "../../../../🖼️assets/🖼️emblem-study/🗣️.dsl.semio"), "utf8");
    const image = readFileSync(join(here, "../../../../🖼️assets/🎬️demo/🖼️semio-emblem.png"));
    expect(text.startsWith("semio raster.raster.dsl v1\n")).toBe(true);
    expect(text).toContain(`id=${id}`);
    expect(label).toEqual({ en: "Emblem Study", de: "Emblemstudie" });
    expect(text).toContain("image=semio-emblem");
    expect(text).toContain(`width=${image.readUInt32BE(16)} height=${image.readUInt32BE(20)}`);
    expect((text.match(/kind=pixel/g) ?? [])).toHaveLength(1);
  });
});
