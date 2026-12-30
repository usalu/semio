// @vitest-environment jsdom
import { expect, test } from "vitest";
import fixture from "../../../🧪️tests/🆚️diff-view-produced-surface/review.json" with { type: "json" };
import { editorMenuAnchor, editorMenuKey } from "../menu.ts";
for (const { opens, ...init } of fixture.shortcuts) test(`menu key ${JSON.stringify(init)}`, () => {
  expect(editorMenuKey(new KeyboardEvent("keydown", init))).toBe(opens);
});
test("a previously handled or extra-modified menu key remains with its owner", () => {
  const prevented = new KeyboardEvent("keydown", { key: "ContextMenu", cancelable: true }); prevented.preventDefault();
  expect(editorMenuKey(prevented)).toBe(false);
  expect(editorMenuKey({ key: "ContextMenu", shiftKey: true })).toBe(false);
  expect(editorMenuKey({ key: "ContextMenu", nativeEvent: { isComposing: true } })).toBe(false);
  expect(editorMenuKey({ key: "F10", shiftKey: true, altKey: true })).toBe(false);
});
test("the native DOM rectangle supplies the center of the focused target", () => {
  const { x, y, width, height } = fixture.target;
  const target = document.createElement("button"); target.getBoundingClientRect = () => new DOMRect(x, y, width, height);
  expect(editorMenuAnchor(target)).toEqual(fixture.anchor);
});
