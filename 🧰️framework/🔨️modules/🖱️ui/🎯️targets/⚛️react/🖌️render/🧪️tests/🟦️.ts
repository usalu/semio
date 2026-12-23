/** 🧪️ The owned DOM-test adapter sends the events Testing Library sends and answers the document queries it answers. */
import { fireEvent as reference } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { fireEvent, screen } from "../🟦️.ts";

const FIELDS = ["type", "bubbles", "cancelable", "composed", "data", "inputType", "isComposing", "deltaX", "deltaY", "deltaZ", "deltaMode", "clientX", "clientY", "ctrlKey", "shiftKey", "altKey", "metaKey"] as const;

/** 👂️ What a listener on a fresh textarea receives from one dispatch: the event class, its fields and the field's value. */
function received(type: string, dispatch: (target: HTMLTextAreaElement) => void): Record<string, unknown>[] {
  const target = document.body.appendChild(document.createElement("textarea"));
  const events: Record<string, unknown>[] = [];
  target.addEventListener(type, (event) => {
    const clipboard = (event as ClipboardEvent).clipboardData;
    events.push({ class: event.constructor.name, value: target.value, clipboard: clipboard?.getData("text"), ...Object.fromEntries(FIELDS.map((field) => [field, (event as unknown as Record<string, unknown>)[field]])) });
  });
  dispatch(target);
  target.remove();
  return events;
}

afterEach(() => document.body.replaceChildren());

describe("the UI test adapter", () => {
  const clipboardData = { getData: () => "pasted" };
  const cases = [
    ["input", (fire: typeof fireEvent, target: HTMLTextAreaElement) => fire.input(target, { target: { value: "typed" }, inputType: "insertText", data: "d", isComposing: true })],
    ["compositionstart", (fire: typeof fireEvent, target: HTMLTextAreaElement) => fire.compositionStart(target)],
    ["compositionupdate", (fire: typeof fireEvent, target: HTMLTextAreaElement) => fire.compositionUpdate(target, { data: "に" })],
    ["compositionend", (fire: typeof fireEvent, target: HTMLTextAreaElement) => fire.compositionEnd(target, { data: "日" })],
    ["paste", (fire: typeof fireEvent, target: HTMLTextAreaElement) => fire.paste(target, { clipboardData })],
    ["wheel", (fire: typeof fireEvent, target: HTMLTextAreaElement) => fire.wheel(target, { deltaX: 1, deltaY: 40, deltaMode: 1, clientX: 3, clientY: 4, ctrlKey: true })],
  ] as const;

  for (const [type, dispatch] of cases) {
    it(`sends ${type} as Testing Library does`, () => {
      const events = received(type, (target) => void dispatch(fireEvent, target));
      expect(events).toHaveLength(1);
      expect(events).toEqual(received(type, (target) => void dispatch(reference as unknown as typeof fireEvent, target)));
    });
  }

  it("queries the document by role, null when nothing has it", () => {
    document.body.appendChild(document.createElement("button")).textContent = "Save";
    expect(screen.queryByRole("button", { name: "Save" })).toBe(screen.getByRole("button", { name: "Save" }));
    expect(screen.queryByRole("button", { name: /save/iu })).not.toBeNull();
    expect(screen.queryByRole("menu")).toBeNull();
  });
});
