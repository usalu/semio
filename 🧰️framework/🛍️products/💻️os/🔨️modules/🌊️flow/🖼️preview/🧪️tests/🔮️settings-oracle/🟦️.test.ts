/** 🔮️ Reference rules for the preview's mesh display and quality settings, held against the cases the Rust preview is held to. */
import { describe, expect, it } from "bun:test";
import fixture from "../../🧫️fixtures/🎚️settings/🔣️.json";

const showMode = (setting: string): string => new Map([["wireframe", "wireframe"], ["both", "shaded+edges"]]).get(setting) ?? "solid";
const detail = (setting: string, moving: boolean): "coarse" | "fine" => (setting === "coarse" || setting === "fine" ? setting : moving ? "coarse" : "fine");

describe("flow preview settings", () => {
  for (const test of fixture.displays) it(`shows ${test.setting || "the default"} as ${test.showMode}`, () => expect(showMode(test.setting)).toBe(test.showMode));
  for (const test of fixture.qualities) it(`asks ${test.detail} for ${test.setting || "the default"}${test.moving ? " while moving" : ""}`, () => expect(detail(test.setting, test.moving)).toBe(test.detail as "coarse" | "fine"));
  it("has a coarser coarse than fine tolerance", () => expect(fixture.tolerances.coarse).toBeGreaterThan(fixture.tolerances.fine));
});
