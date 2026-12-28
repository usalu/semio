/** ⌨️ Who keeps a key pressed in a panel: a field keeps all of them, any other element only the ones it uses, so tool keys and shortcuts reach the app. Runs on its own jsdom window. */
import { JSDOM } from "jsdom";
import { describe, expect, it } from "vitest";
import { controlOwnsKeyboardEvent, resolveToolShortcutIdV1, toolShortcutBlockedByFocus } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import panel from "../🧫️fixtures/⌨️panel-keys/🔣️.json";

const { window } = new JSDOM("<!doctype html><body></body>");
Object.assign(globalThis, { Element: window.Element, HTMLElement: window.HTMLElement });
const mount = (html: string) => { window.document.body.innerHTML = html; return (id: string) => window.document.getElementById(id)!; };

describe("keys on an element of a panel", () => {
  const stroke = (key: string, target: Element, metaKey = false) => ({ key, ctrlKey: false, metaKey, shiftKey: false, altKey: false, target });

  it("an editable field keeps all of them", () => {
    const at = mount(panel.markup);
    for (const id of panel.editable) for (const { key } of panel.shortcuts) expect([id, key, controlOwnsKeyboardEvent(stroke(key, at(id))), resolveToolShortcutIdV1(panel.tools, stroke(key, at(id)), toolShortcutBlockedByFocus(stroke(key, at(id))))]).toEqual([id, key, true, null]);
  });

  it("any other element lets tool keys and shortcuts through to the app", () => {
    const at = mount(panel.markup);
    for (const id of panel.elements) for (const { key, metaKey, tool } of panel.shortcuts) expect([id, key, controlOwnsKeyboardEvent(stroke(key, at(id), metaKey)), resolveToolShortcutIdV1(panel.tools, stroke(key, at(id), metaKey), toolShortcutBlockedByFocus(stroke(key, at(id), metaKey)))]).toEqual([id, key, false, tool ?? null]);
  });

  it("keeps the keys it uses itself", () => {
    const at = mount(panel.markup);
    for (const id of panel.elements) for (const key of panel.own) expect([id, key, controlOwnsKeyboardEvent(stroke(key, at(id)))]).toEqual([id, key, true]);
    for (const key of panel.arrows.keys) {
      for (const id of panel.arrows.used) expect([id, key, controlOwnsKeyboardEvent(stroke(key, at(id)))]).toEqual([id, key, true]);
      for (const id of panel.arrows.passed) expect([id, key, controlOwnsKeyboardEvent(stroke(key, at(id)))]).toEqual([id, key, false]);
    }
  });
});
