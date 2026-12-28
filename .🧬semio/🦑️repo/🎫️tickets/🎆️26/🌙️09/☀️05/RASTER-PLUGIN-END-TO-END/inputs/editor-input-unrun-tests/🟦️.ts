import { JSDOM } from "jsdom";
import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json" with { type: "json" };
import { ESCAPE_OWNER_SELECTOR, isEditableEventTarget, editorOwnsEscape, editorWindowOwnsEvent, editorCanvasOwnsKey } from "../🟦️.ts";

const { window } = new JSDOM("<!doctype html><body></body>");
Object.assign(globalThis, { Element: window.Element, HTMLElement: window.HTMLElement });
const make = (selector: string) => { const element = window.document.createElement(selector.startsWith("[") ? "div" : selector); const match = /^\[([^=]+)=([^\]]+)\]$/u.exec(selector); if (match) element.setAttribute(match[1]!, match[2]!); window.document.body.append(element); return element; };
const key = (target: EventTarget, name = "Escape", composing = false) => ({ target, key: name, isComposing: composing } as KeyboardEvent);

describe("editor input ownership", () => {
  it("recognizes text-editing targets and their descendants", () => { for (const selector of fixture.editable) { const owner = make(selector), child = window.document.createElement("span"); owner.append(child); expect(isEditableEventTarget(owner), selector).toBe(true); expect(isEditableEventTarget(child), selector).toBe(true); owner.remove(); } for (const selector of fixture.plain) { const owner = make(selector); expect(isEditableEventTarget(owner), selector).toBe(false); owner.remove(); } expect(isEditableEventTarget(null)).toBe(false); });
  it("recognizes Escape-owning popups", () => { for (const selector of fixture.escapeOwners) { const owner = make(selector); expect(owner.matches(ESCAPE_OWNER_SELECTOR), selector).toBe(true); owner.remove(); } });
  it("scopes canvas and Escape to the owning window and leaves editable and composing input alone", () => { window.document.body.innerHTML = '<div data-slot="window-body" id="a"><div data-drawing-surface id="canvas" tabindex="0"></div><input id="field"></div><div data-slot="window-body" id="b"><div data-drawing-surface id="other"></div></div>'; const canvas = window.document.getElementById("canvas")!, other = window.document.getElementById("other")!, field = window.document.getElementById("field")!; expect(editorWindowOwnsEvent(canvas, key(canvas))).toBe(true); expect(editorWindowOwnsEvent(canvas, key(other))).toBe(false); expect(editorCanvasOwnsKey(canvas, key(canvas, " ", false))).toBe(true); expect(editorCanvasOwnsKey(canvas, key(field, " ", false))).toBe(false); expect(editorOwnsEscape(canvas, key(canvas))).toBe(true); expect(editorOwnsEscape(canvas, key(other))).toBe(false); expect(editorOwnsEscape(canvas, key(field))).toBe(false); expect(editorOwnsEscape(canvas, key(canvas, "Escape", true))).toBe(false); expect(editorOwnsEscape(canvas, key(canvas, "Enter"))).toBe(false); });
});
