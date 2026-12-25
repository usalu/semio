/** 🎨️ Third-party oracle (three.js colour management) for the sRGB to linear values of the material colour fixture. */
import { expect, test } from "bun:test";
import { Color } from "three";
import fixture from "../🧫️fixtures/🎨️colors.json";

test("three decodes every picker colour to the linear values of the fixture", () => {
  for (const { shown, linear } of fixture.valid) {
    const color = new Color().setStyle(shown);
    [color.r, color.g, color.b].forEach((channel, at) => expect(channel).toBeCloseTo(linear[at]!, 6));
    expect(`#${color.getHexString()}`).toBe(shown);
  }
});
