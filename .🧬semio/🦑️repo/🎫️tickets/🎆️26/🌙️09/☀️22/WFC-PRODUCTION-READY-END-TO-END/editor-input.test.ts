import { expect, test } from "vitest";
import { editorCanvasOwnsKey, editorInputOwner, editorOwnsEscape, editorWindowOwnsEvent, isEditableEventTarget, isEditorControlTarget } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts";
import { captureEditorInputOwner } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🎯️owner/🟦️.ts";

test("escape stays with the active editor and yields to controls", () => {
  document.body.innerHTML = `<section data-slot="window" data-active="true"><div id="host" tabindex="0"><input id="field"><button id="menu" role="combobox"></button></div></section><section data-slot="window"><div id="other"></div></section>`;
  const host = document.getElementById("host")!;
  const owned = (target: Element, options: KeyboardEventInit = {}) => {
    const event = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true, ...options });
    let answer = false;
    target.addEventListener("keydown", () => { answer = editorOwnsEscape(host, event); }, { once: true });
    target.dispatchEvent(event);
    return answer;
  };
  expect(owned(host)).toBe(true);
  for (const modifier of ["altKey", "ctrlKey", "metaKey", "shiftKey"] as const) {
    expect(owned(host, { [modifier]: true })).toBe(false);
  }
  expect(owned(document.getElementById("field")!)).toBe(false);
  expect(owned(document.getElementById("menu")!)).toBe(false);
  expect(owned(document.getElementById("other")!)).toBe(false);
  expect(isEditableEventTarget(document.getElementById("field"))).toBe(true);
  expect(editorWindowOwnsEvent(host, new Event("pointerdown"))).toBe(true);
});

test("canvas keys yield to focused controls, other windows, composition and consumed events", () => {
  document.body.innerHTML = `<section data-slot="window" data-active="true"><div id="host" tabindex="0"><input id="field"><button id="button"><span id="child"></span></button></div></section><section data-slot="window"><div id="other"></div></section>`;
  const host = document.getElementById("host")!;
  const owns = (target: Element, options: KeyboardEventInit = {}, prevent = false) => {
    const event = new KeyboardEvent("keydown", { key: " ", bubbles: true, cancelable: true, ...options });
    let answer = false;
    target.addEventListener("keydown", () => { if (prevent) event.preventDefault(); answer = editorCanvasOwnsKey(host, event); }, { once: true });
    target.dispatchEvent(event);
    return answer;
  };
  expect(owns(host)).toBe(true);
  expect(owns(document.getElementById("field")!)).toBe(false);
  expect(owns(document.getElementById("child")!)).toBe(false);
  expect(owns(document.getElementById("other")!)).toBe(false);
  expect(owns(host, { isComposing: true })).toBe(false);
  expect(owns(host, {}, true)).toBe(false);
});

test("a held control keeps its window and ARIA controls own activation keys", () => {
  document.body.innerHTML = `<section id="first" data-slot="window"><div role="treeitem" id="control"><span id="nested"></span></div><div id="canvas"></div></section><section id="second" data-slot="window"></section>`;
  const nested = document.getElementById("nested")!;
  expect(editorInputOwner(nested)).toBe(document.getElementById("first"));
  expect(isEditorControlTarget(nested)).toBe(true);
  expect(isEditorControlTarget(document.getElementById("canvas")!)).toBe(false);
  document.getElementById("second")!.append(nested);
  expect(editorInputOwner(nested)).toBe(document.getElementById("second"));
  expect(isEditorControlTarget(nested)).toBe(false);
});


test("held input stays in the exact connected pane and shell", () => {
  document.body.innerHTML = `<main data-shell-id="one"><section data-slot="window" id="pane"><button id="source"></button><input id="same"></section></main>
    <main data-shell-id="two"><section data-slot="window" id="spare"><input id="other"></section></main>`;
  const source = document.querySelector("#source")!;
  const same = document.querySelector("#same")!;
  const pane = document.querySelector("#pane")!;
  const other = document.querySelector("#other")!;
  const owns = captureEditorInputOwner(source);
  expect(owns(source)).toBe(true);
  expect(owns(same)).toBe(true);
  expect(owns(other)).toBe(false);
  pane.id = "reassigned";
  expect(owns(same)).toBe(false);
  pane.id = "pane";
  document.querySelector('[data-shell-id="two"]')!.append(pane);
  expect(owns(same)).toBe(false);
  pane.remove();
  expect(owns(same)).toBe(false);
});
