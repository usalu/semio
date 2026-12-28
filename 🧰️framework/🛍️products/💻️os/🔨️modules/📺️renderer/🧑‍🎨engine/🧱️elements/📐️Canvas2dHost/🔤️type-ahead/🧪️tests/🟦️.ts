/** ⌨️ Law: what a person types for a text stays with the text, and no shortcut is taken from them. */
import { expect, test } from "bun:test";
import { typedForTextV1 } from "../🧫️keys/🟦️.ts";

const press = (key: string, held: Partial<{ ctrlKey: boolean; metaKey: boolean; altKey: boolean }> = {}) => typedForTextV1({ key, ctrlKey: false, metaKey: false, altKey: false, ...held });

test("characters, erasing, composition and paste belong to the coming text", () => {
  expect(["Z", "z", " ", "7", "ß", "Enter", "Backspace", "Delete", "Process", "Dead"].map((key) => press(key))).toEqual(Array(10).fill(true));
  expect([press("v", { metaKey: true }), press("v", { ctrlKey: true }), press("€", { altKey: true })]).toEqual([true, true, true]);
});

test("shortcuts and keys that only move or modify do not", () => {
  expect([press("z", { metaKey: true }), press("a", { ctrlKey: true }), press("Escape"), press("Shift"), press("Tab"), press("ArrowLeft"), press("F1")]).toEqual(Array(7).fill(false));
});
