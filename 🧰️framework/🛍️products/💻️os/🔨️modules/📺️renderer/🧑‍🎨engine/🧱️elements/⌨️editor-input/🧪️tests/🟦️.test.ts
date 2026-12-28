import { describe, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./🔣️.json";
import { editorOwnsEscape, editorWindowOwnsEvent, isEditableEventTarget } from "../🟦️.ts";

const dom = new JSDOM(`<div data-slot="window"><canvas id="canvas"></canvas><input id="text"><select id="select"></select><div contenteditable="true"><span id="rich"></span><span contenteditable="false" id="readonly-rich"></span></div><button id="button"></button><div data-slot="window"><canvas id="nested-canvas"></canvas></div><div role="dialog"><button id="dialog-button"></button></div></div><div data-slot="window"><canvas id="other-canvas"></canvas></div>`);
const doc = dom.window.document;
const host = doc.getElementById("canvas")!;

describe("editor input ownership", () => {
  for (const sample of cases) test(sample.id, () => {
    const target = doc.getElementById(sample.id)!;
    const event = new dom.window.KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    target.dispatchEvent(event);
    expect(isEditableEventTarget(target)).toBe(sample.editable);
    expect(editorOwnsEscape(host, event)).toBe(sample.escape);
  });
  test("rejects composition, handled keys and other keys", () => {
    for (const options of [{ key: "Escape", isComposing: true }, { key: "Enter" }]) {
      const event = new dom.window.KeyboardEvent("keydown", { ...options, bubbles: true });
      host.dispatchEvent(event);
      expect(editorOwnsEscape(host, event)).toBe(false);
    }
    const event = new dom.window.KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    host.addEventListener("keydown", e => e.preventDefault(), { once: true });
    host.dispatchEvent(event);
    expect(editorOwnsEscape(host, event)).toBe(false);
  });
  test("limits pointer events to the host window", () => {
    for (const [id, owned] of [["button", true], ["other-canvas", false]] as const) {
      const event = new dom.window.MouseEvent("pointerdown", { bubbles: true });
      doc.getElementById(id)!.dispatchEvent(event);
      expect(editorWindowOwnsEvent(host, event)).toBe(owned);
    }
  });
});
