/** ⎋️ Escape from a focused plain control reaches the app's Escape ladder (end the armed utility, then clear the selection); the widgets that close themselves keep it. Runs on its own jsdom window, so it needs no DOM runner. */
import { JSDOM } from "jsdom";
import { describe, expect, it } from "vitest";
import { controlOwnsKeyboardEvent } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";

const { window } = new JSDOM("<!doctype html><body></body>");
Object.assign(globalThis, { Element: window.Element, HTMLElement: window.HTMLElement });
const mount = (html: string) => { window.document.body.innerHTML = html; return (id: string) => window.document.getElementById(id)!; };
const press = (name: string, target: Element) => controlOwnsKeyboardEvent({ key: name, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, target });

describe("Escape reaches the app from a focused plain control", () => {
  it("a toggle, button, radio, checkbox and tab leave Escape to the app", () => {
    const at = mount('<button id="toggle" type="button" aria-pressed="true" data-slot="toggle-group-item">Lasso Select</button><button id="plain" type="button">Go</button><div id="radio" role="radio" aria-checked="true" tabindex="0"></div><div id="box" role="checkbox" aria-checked="false" tabindex="0"></div><div id="tab" role="tab" tabindex="0"></div>');
    for (const id of ["toggle", "plain", "radio", "box", "tab"]) expect(press("Escape", at(id))).toBe(false);
  });

  it("the same controls still own every other ordinary key", () => {
    const at = mount('<button id="toggle" type="button" aria-pressed="true">Lasso Select</button>');
    for (const name of ["Enter", " ", "ArrowLeft", "a"]) expect(press(name, at("toggle"))).toBe(true);
  });

  it("editors, popups and expanded triggers keep Escape for closing themselves", () => {
    const at = mount('<input id="field"><div role="combobox" id="combo" tabindex="0"></div><div role="menu"><button id="item" role="menuitem" type="button">x</button></div><div role="dialog"><button id="inside" type="button">ok</button></div><button id="open" type="button" aria-expanded="true">menu</button>');
    for (const id of ["field", "combo", "item", "inside", "open"]) expect(press("Escape", at(id))).toBe(true);
  });
});
