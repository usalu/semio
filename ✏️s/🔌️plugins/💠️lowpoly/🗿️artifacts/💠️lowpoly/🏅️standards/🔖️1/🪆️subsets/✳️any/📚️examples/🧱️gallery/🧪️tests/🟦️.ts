import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "../../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";
import * as car from "../../🚗️car/🟦️.ts";
import * as character from "../../🤖️character/🟦️.ts";
import * as crate from "../../📦️crate/🟦️.ts";
import * as house from "../../🏠️house/🟦️.ts";
import * as tree from "../../🌳️tree/🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const folders = [["🌳️tree", tree], ["🏠️house", house], ["🚗️car", car], ["🤖️character", character], ["📦️crate", crate]] as const;

describe("lowpoly example gallery", () => {
  it("lists every Rust example with the same id and labels, each with a readable scene", () => {
    const rust = readFileSync(join(here, "../🦀️.rs"), "utf8");
    for (const [folder, example] of folders) {
      expect(rust.includes(`("${example.id}", "${example.label.en}", "${example.label.de}", "${example.icon}"`)).toBe(true);
      const scene = JSON.parse(readFileSync(join(here, "../..", folder, "🖼️assets/🎬️scene.json"), "utf8"));
      expect(scene.objects.length).toBeGreaterThan(0);
    }
  });
});
