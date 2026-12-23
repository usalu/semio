/** 🧪️ The preset fixture through the TypeScript twin. */
import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";
import { allBrushPresets, automaticPresetName, deleteBrushPreset, parseBrushPresets, saveBrushPreset, steppedBrushPreset } from "../🟦️.ts";

test("saving and deleting give the fixture's texts, and the text before each step is its undo", () => {
  let text = "";
  for (const step of fixture.steps) {
    const before = text, next = step.do === "save" ? saveBrushPreset(text, step.brush!) : deleteBrushPreset(text, step.name!);
    expect(next).toBe(step.text);
    text = next ?? text;
    expect(parseBrushPresets(before)).not.toBeNull();
    expect(parseBrushPresets(text)).not.toBeNull();
  }
});

test("stepping, refusal and automatic names follow the fixture", () => {
  for (const row of fixture.stepping) expect(steppedBrushPreset(allBrushPresets(row.text), row.current, row.forward)!.name).toBe(row.expect);
  for (const text of fixture.refused) expect(parseBrushPresets(text)).toBeNull();
  expect(automaticPresetName(fixture.automaticName.brush)).toBe(fixture.automaticName.expect);
});
