/** 🛠️ Mode tool shortcuts over `🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json`: a real jsdom `KeyboardEvent` dispatched on the focused element resolves to the first declared tool of the active mode, or none. Independent chord oracle: no key-chord library (tinykeys, hotkeys-js, is-hotkey, mousetrap) is installed in the workspace, so the chord table is checked against an inline reference instead. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, it } from "vitest";
import { resolveModeTools } from "@semio-tech/framework";
import { appShortcutBlockedByFocusV1, keybindingInvokesWithArgs, keyboardEventMatchesChord, resolveToolShortcutIdV1, toolShortcutBlockedByFocus } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { chordKeyV1 } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🔤️chord-key/🟦️.ts";

type EventInit = { key: string; code?: string; ctrlKey?: boolean; metaKey?: boolean; shiftKey?: boolean; altKey?: boolean; isComposing?: boolean };
const fixture = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json"), "utf8"));
const chordKeys = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️chord-key/🔣️.json"), "utf8"));
const app = { tools: fixture.app.tools.map((tool: { id: string; keys?: string }) => ({ ...tool, label: tool.id, iconId: "x" })), modes: fixture.app.modes };

function focusTarget(focus: string): HTMLElement {
  const make = (tag: string, attributes: Record<string, string> = {}) => {
    const element = document.createElement(tag);
    for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
    document.body.append(element);
    return element;
  };
  switch (focus) {
    case "input": return make("input");
    case "textarea": return make("textarea");
    case "contenteditable": return make("div", { contenteditable: "true" });
    case "textbox": return make("div", { role: "textbox" });
    case "gridcell": return make("div", { role: "gridcell" });
    case "button": return make("button");
    case "checkbox": return make("input", { type: "checkbox" });
    case "range": return make("input", { type: "range" });
    case "number": return make("input", { type: "number" });
    case "slider": return make("div", { role: "slider" });
    case "treeitem": return make("div", { role: "treeitem" });
    case "combobox": return make("div", { role: "combobox" });
    default: return make("div");
  }
}

function dispatch(init: EventInit, target: HTMLElement): KeyboardEvent {
  const event = new KeyboardEvent("keydown", { bubbles: true, ...init });
  target.dispatchEvent(event);
  return event;
}

describe("🛠️ mode tool shortcuts", () => {
  for (const row of fixture.cases) {
    it(row.name, () => {
      const target = focusTarget(row.focus);
      const event = dispatch(row.event, target);
      const tools = resolveModeTools(app, row.mode);
      expect(resolveToolShortcutIdV1(tools, event, toolShortcutBlockedByFocus(event))).toBe(row.expected);
      target.remove();
    });
  }

  for (const row of fixture.appShortcuts) {
    it(row.name, () => {
      const target = focusTarget(row.focus);
      expect(appShortcutBlockedByFocusV1(dispatch(row.event, target))).toBe(row.blocked);
      target.remove();
    });
  }

  for (const row of chordKeys.rows) {
    it(`${row.layout} ${row.platform} ${row.chord} vs ${JSON.stringify(row.event)}`, () => {
      expect(chordKeyV1(row.event.key, row.event.code, row.event.metaKey === true, row.event.ctrlKey === true, row.event.altKey === true)).toBe(row.chordKey);
      expect(keyboardEventMatchesChord(dispatch(row.event, document.body), row.chord)).toBe(row.matches);
    });
  }

  for (const row of fixture.shiftedDigitChords) {
    it(`${row.layout} ${row.chord} vs ${JSON.stringify(row.event)}`, () => {
      expect(keyboardEventMatchesChord(dispatch(row.event, document.body), row.chord)).toBe(row.matches);
    });
  }

  for (const row of fixture.chords) {
    it(`chord ${row.chord} vs ${JSON.stringify(row.event)}`, () => {
      const event = dispatch(row.event, document.body);
      expect(keyboardEventMatchesChord(event, row.chord)).toBe(row.matches);
      expect(referenceChordMatch(event, row.chord)).toBe(row.matches);
    });
  }
});

describe("▶️ keys that carry the arguments of their action", () => {
  const cases = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️keybinding-arguments/🔣️.json"), "utf8")).cases as readonly { readonly id: string; readonly args: readonly { readonly id: string; readonly required: boolean; readonly schema: { readonly type: "string" | "number"; readonly options?: readonly string[] } }[]; readonly binding: unknown; readonly runs: boolean }[];
  for (const row of cases) {
    it(row.id, () => {
      const definitions = row.args.map((arg) => ({ ...arg, label: arg.id, schema: { kind: arg.schema.type, options: (arg.schema.options ?? []).map((value) => ({ value, label: value })) } }));
      expect(keybindingInvokesWithArgs({ args: definitions } as unknown as Parameters<typeof keybindingInvokesWithArgs>[0], row.binding)).toBe(row.runs);
      const schema = { type: "object", required: row.args.filter((arg) => arg.required).map((arg) => arg.id), properties: Object.fromEntries(row.args.map((arg) => [arg.id, { type: arg.schema.type, ...(arg.schema.options ? { enum: arg.schema.options } : {}) }])) };
      expect(new Ajv2020().validate(schema, row.binding)).toBe(row.runs);
    });
  }
});

/** 🔬️ Independent reference: parse the chord into a modifier set + key and compare the event's pressed modifiers exactly (`mod` = ctrl xor meta). */
function referenceChordMatch(event: KeyboardEvent, chord: string): boolean {
  const parts = chord.toLowerCase().split("+");
  const key = parts.pop()!;
  const mods = new Set(parts);
  const pressed = new Set<string>();
  if (event.shiftKey) pressed.add("shift");
  if (event.altKey) pressed.add("alt");
  if (mods.has("mod")) {
    if (event.ctrlKey === event.metaKey) return false;
  } else {
    if (event.ctrlKey) pressed.add("ctrl");
    if (event.metaKey) pressed.add("meta");
  }
  mods.delete("mod");
  return mods.size === pressed.size && [...mods].every((mod) => pressed.has(mod)) && (event.key === " " ? "space" : event.key.toLowerCase()) === key;
}
