import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { ownsEditorKeyTarget, searchSuggestionKey } from "@semio-tech/ui-react";
import vectors from "./window-search-keys.json" with { type: "json" };

test("only the original active editor claims a shared document key", () => {
  const { window } = new JSDOM('<div id="a" data-editor-key-owner="active"><input id="a-input"><div data-editor-key-owner="disabled"><input id="nested-input"></div><div role="menu"><button id="menu-input"></button></div></div><div id="b" data-editor-key-owner="disabled"><input id="b-input"></div><input id="outside-input">');
  try {
    const { document } = window;
    for (const [ownerId, targetId, secondActive, expected] of vectors.owners as [string, string, boolean, boolean][]) {
      document.getElementById("b")!.setAttribute("data-editor-key-owner", secondActive ? "active" : "disabled");
      const target = targetId === "body" ? document.body : document.getElementById(targetId);
      expect(ownsEditorKeyTarget(document.getElementById(ownerId), target), targetId).toBe(expected);
    }
  } finally { window.close(); }
});

test("suggestions leave browser focus and IME handling intact", () => {
  const { window } = new JSDOM();
  try {
    for (const [key, available, expanded, suffix, values, expected] of vectors.suggestions as [string, boolean, boolean, string, KeyboardEventInit, string][]) {
      const event = new window.KeyboardEvent("keydown", { key, cancelable: true, ...values });
      expect(searchSuggestionKey(event, available, expanded, suffix), key).toBe(expected);
    }
  } finally { window.close(); }
});
