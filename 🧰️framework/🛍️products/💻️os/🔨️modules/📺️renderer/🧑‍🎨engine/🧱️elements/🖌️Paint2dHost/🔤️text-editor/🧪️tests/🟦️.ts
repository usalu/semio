/** 🧪️ The text field box against the shared cases, with `string-width` of Bun as the third-party witness of the line width. */
import { expect, test } from "bun:test";
import { textEditorBox } from "../📐️box/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

test.each(fixture.boxes)("box of $value aligned $align", ({ value, align, width, expected }) => {
  const box = textEditorBox(value, align as "start" | "center" | "end", width);
  expect(box).toEqual(expected);
  expect(box.rows).toBe(value.split("\n").length);
  for (const line of value.split("\n")) if (!/\p{Extended_Pictographic}/u.test(line)) expect(box.columns).toBeGreaterThan(Bun.stringWidth(line));
});
