import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import fixture from "./👁️show-modes.json";

const root = new URL("../../../../../../", import.meta.url);
const manifest = readFileSync(new URL("🦀️.rs", root), "utf8");
const config = readFileSync(new URL("🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🦀️.rs", root), "utf8");

test("both show-mode descriptions name exactly the modes of the ladder", () => {
  const ladder = JSON.parse(/GENERATION_3D_SHOW_MODES: \[&str; 4\] = (\[[^\]]*\]);/.exec(config)![1]);
  expect(new Ajv().validate({ const: ladder }, fixture.modes.map((mode) => mode.id))).toBe(true);
  for (const action of fixture.actions) {
    const [, en, de] = new RegExp(`action_describe\\("${action}", LocalizedLabel::native\\("([^"]*)", "([^"]*)"\\)`).exec(manifest)!;
    for (const mode of fixture.modes) {
      expect(en.toLowerCase()).toContain(mode.en);
      expect(de.toLowerCase()).toContain(mode.de);
    }
    expect(en.toLowerCase()).not.toContain("graph");
    expect(de.toLowerCase()).not.toContain("graph");
  }
});
