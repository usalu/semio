import { describe, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import documentCases from "../../../🧪️tests/🎛️editor-controls/document-events.json";
import cases from "./🔣️.json";
import { capturePointerIfDownV1, editorOwnsEscape, editorWindowOwnsEvent, isEditableEventTarget, isEditorControlTarget } from "../🟦️.ts";

const dom = new JSDOM(`<div data-slot="window"><canvas id="canvas"></canvas><input id="text"><select id="select"></select><div contenteditable="true"><span id="rich"></span><span contenteditable="false" id="readonly-rich"><span id="readonly-child"></span><span contenteditable="plaintext-only" id="nested-rich"></span><input id="nested-input"></span></div><button id="button"></button><div data-slot="window"><canvas id="nested-canvas"></canvas></div><div role="dialog"><button id="dialog-button"></button></div></div><div data-slot="window"><canvas id="other-canvas"></canvas></div>`);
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
  test("retains input ownership when a pane moves into another document", () => {
    const destination = new JSDOM();
    const moved = destination.window.document;
    moved.body.append(...Array.from(doc.body.cloneNode(true).childNodes));
    const canvas = moved.getElementById("canvas")!;
    for (const sample of cases) {
      const target = moved.getElementById(sample.id)!;
      const event = new destination.window.KeyboardEvent("keydown", { key: "Escape", bubbles: true });
      target.dispatchEvent(event);
      expect(isEditableEventTarget(target)).toBe(sample.editable);
      expect(editorOwnsEscape(canvas, event)).toBe(sample.escape);
    }
    destination.window.close();
  });
  test("respects editing boundaries inside another document realm", () => {
    for (const [id, editable] of [["readonly-child", false], ["nested-rich", true], ["nested-input", true]] as const) {
      const target = doc.getElementById(id)!;
      expect(isEditableEventTarget(target)).toBe(editable);
      expect(isEditorControlTarget(target)).toBe(editable);
      expect(isEditorControlTarget(target, doc.querySelector("[data-slot=window]"))).toBe(editable);
    }
  });
  test("rejects foreign window and document events while preserving adopted control ownership", () => {
    const other = new JSDOM();
    const local = doc.createElement("canvas");
    doc.body.append(local);
    const targets = new Map<string, EventTarget>([["window", dom.window], ["document", doc], ["otherWindow", other.window], ["otherDocument", other.window.document], ["otherBody", other.window.document.body]]);
    try {
      for (const sample of documentCases) {
        if (sample.owned === undefined) {
          expect(sample.target).toBe("expiredPointer");
          local.setPointerCapture = () => { throw new other.window.DOMException("Expired", "NotFoundError"); };
          expect(() => capturePointerIfDownV1(local, 42)).not.toThrow();
          local.setPointerCapture = () => { throw new other.window.DOMException("Inactive", "InvalidStateError"); };
          expect(() => capturePointerIfDownV1(local, 42)).toThrow("Inactive");
          continue;
        }
        const event = new dom.window.KeyboardEvent("keydown", { key: "Escape" });
        targets.get(sample.target)!.dispatchEvent(event);
        expect(editorOwnsEscape(local, event)).toBe(sample.owned);
      }
    } finally {
      local.remove();
      other.window.close();
    }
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
