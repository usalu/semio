// @vitest-environment jsdom
/** ⏪️ The keyboard route to Undo and Redo as laws over ONE language-neutral fixture
 * (`🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️history-key-route/🔣️.json`):
 *   1. which verb a keydown asks for under the user's overrides (default chords, moved chords, freed defaults, unbound);
 *   2. which focused element keeps the chord for itself — only text editing surfaces do; a canvas, a button, a tree row and
 *      every field that edits no text (a `select` left focused by an earlier edit, a checkbox, a slider) let it through to the history.
 *
 * ⚖️ Every chord row runs through the shipped matcher, through an independent in-file oracle and, for the defaults, through real
 * events minted by the third-party `@testing-library/user-event` keyboard model. */

import foreignControls from "../🎛️editor-controls/keyboard-document.json";
import shortcutOwners from "./shortcut-owners.json";
import { programModeIdV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";
import type { ShellInputActionV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { withDeclaredCommandAddressV1, invokeProgramInputV1 } from "../../🧱️elements/🏛️ShellHost/📨️program-invocation/🟦️.ts";
import { HISTORY_VERB_CHORDS_V1, effectiveChordsV1, historyVerbForChordV1 } from "../../🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts";
import { controlOwnsKeyboardEvent, keyboardEventMatchesChord, toolShortcutBlockedByFocus } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";

type ChordRow = { readonly id: string; readonly key: string; readonly ctrl: boolean; readonly meta: boolean; readonly shift: boolean; readonly alt: boolean; readonly overrides: Readonly<Record<string, string>>; readonly expected: "undo" | "redo" | null };
type FocusRow = { readonly id: string; readonly target: string; readonly ownsChord: boolean };
type NativeProjection = { readonly id: string; readonly platform: "mac" | "other"; readonly declared: string; readonly override: string | null; readonly expected: string | null };
type Fixture = { readonly nativeProjection: readonly NativeProjection[]; readonly defaults: { readonly undo: string; readonly redo: string }; readonly chords: readonly ChordRow[]; readonly focus: readonly FocusRow[] };

const fixture = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️history-key-route/🔣️.json"), "utf8")) as Fixture;

/** ⚖️ The same decision written without the shipped helpers: split, trim, lower-case, compare modifiers one by one. */
function oracleVerb(row: Pick<ChordRow, "key" | "ctrl" | "meta" | "shift" | "alt" | "overrides">): "undo" | "redo" | null {
  for (const verb of ["undo", "redo"] as const) {
    for (const raw of (row.overrides[verb] ?? fixture.defaults[verb]).split(",")) {
      const parts = raw.trim().toLowerCase().split("+").filter(Boolean);
      if (parts.length === 0) continue;
      const wantsMod = parts.includes("mod");
      const modifiersMatch = wantsMod ? row.ctrl !== row.meta : row.ctrl === parts.includes("ctrl") && row.meta === parts.includes("meta");
      if (modifiersMatch && row.shift === parts.includes("shift") && row.alt === parts.includes("alt") && row.key.toLowerCase() === parts[parts.length - 1]) return verb;
    }
  }
  return null;
}

function mount(kind: string): HTMLElement {
  const make = (tag: string, configure: (element: HTMLElement) => void = () => undefined) => {
    const element = document.createElement(tag);
    configure(element);
    document.body.append(element);
    return element;
  };
  const input = (type: string, configure: (element: HTMLInputElement) => void = () => undefined) => make("input", (element) => { (element as HTMLInputElement).type = type; configure(element as HTMLInputElement); });
  switch (kind) {
    case "canvas": return make("canvas", (element) => { element.tabIndex = 0; });
    case "body": return document.body;
    case "button": return make("button");
    case "treeitem": return make("div", (element) => { element.setAttribute("role", "treeitem"); element.tabIndex = 0; });
    case "select": return make("select");
    case "checkbox": return input("checkbox");
    case "range": return input("range");
    case "interpreter-clean": return input("text", (element) => { element.setAttribute("data-ui-node-id", "field"); element.setAttribute("data-draft-dirty", "false"); });
    case "interpreter-dirty": return input("text", (element) => { element.setAttribute("data-ui-node-id", "field"); element.setAttribute("data-draft-dirty", "true"); });
    case "text": return input("text");
    case "number": return input("number");
    case "textarea": return make("textarea");
    case "contenteditable": return make("div", (element) => { element.setAttribute("contenteditable", "true"); });
    case "textbox": return make("div", (element) => { element.setAttribute("role", "textbox"); element.tabIndex = 0; });
    default: throw new Error(`unknown focus target ${kind}`);
  }
}

afterEach(() => document.body.replaceChildren());

describe("⏪️ history key route", () => {
  it("pins the declared defaults to the fixture", () => {
    expect(HISTORY_VERB_CHORDS_V1).toEqual(fixture.defaults);
  });

  for (const row of fixture.chords) {
    it(`${row.id}: the shipped matcher, the oracle and the fixture agree`, () => {
      const event = { key: row.key, ctrlKey: row.ctrl, metaKey: row.meta, shiftKey: row.shift, altKey: row.alt };
      expect(historyVerbForChordV1(event, row.overrides, keyboardEventMatchesChord)).toBe(row.expected);
      expect(oracleVerb(row)).toBe(row.expected);
    });
  }

  it("native ARIA alternatives agree with independently generated keyboard events", async () => {
    const user = userEvent.setup();
    const button = document.createElement("button");
    document.body.append(button);
    button.focus();
    for (const row of fixture.nativeProjection) {
      const chords = (row.override ?? row.declared).split(",").filter(Boolean);
      const seen: string[] = [];
      const listener = (event: KeyboardEvent) => {
        if (["Control", "Meta", "Shift", "Alt"].includes(event.key)) return;
        seen.push([event.ctrlKey && "Control", event.metaKey && "Meta", event.shiftKey && "Shift", event.altKey && "Alt", event.key.toUpperCase()].filter(Boolean).join("+"));
      };
      button.addEventListener("keydown", listener);
      for (const chord of chords) {
        const parts = chord.trim().toLowerCase().split("+");
        const key = parts.pop()!;
        const modifiers = parts.map((part) => part === "mod" ? (row.platform === "mac" ? "Meta" : "Control") : ({ ctrl: "Control", meta: "Meta", shift: "Shift", alt: "Alt" } as Record<string, string>)[part]);
        await user.keyboard(modifiers.map((modifier) => "{" + modifier + ">}").join("") + key + modifiers.reverse().map((modifier) => "{/" + modifier + "}").join(""));
      }
      button.removeEventListener("keydown", listener);
      expect(seen.join(" ") || null, row.id).toBe(row.expected);
    }
  });

  it("routes each History panel or keyboard verb through the addressed command port", async () => {
    const calls: unknown[] = [];
    const target = { pluginId: "layout", app: { id: "editor", commands: [{ id: "undo" }, { id: "redo" }], modes: [] } } as unknown as Parameters<typeof withDeclaredCommandAddressV1>[1];
    const plugin = { handleAction: async () => { throw new Error("History must not use a window action"); }, handleCommand: async (...args: unknown[]) => { calls.push(args); return true; } };
    for (const verb of ["undo", "redo"] as const) {
      const requested: ShellInputActionV1 = { controllerId: "editor", action: verb };
      const action = withDeclaredCommandAddressV1(requested, target);
      expect(action.commandAddress?.commandId).toBe(verb);
      await invokeProgramInputV1(plugin, 3, action, () => { throw new Error("unexpected action"); }, { locale: "de" }, { sequence: 4 });
      expect(JSON.parse((calls.at(-1) as unknown[])[1] as string)).toEqual({ address: action.commandAddress, arguments: {} });
    }
  });

  it("an override replaces the declared chord of its control id and nothing else", () => {
    expect(effectiveChordsV1("mod+z", "undo", {})).toEqual(["mod+z"]);
    expect(effectiveChordsV1("mod+z", "undo", { undo: "Mod+U, mod+q" })).toEqual(["mod+u", "mod+q"]);
    expect(effectiveChordsV1("mod+z", "undo", { redo: "mod+r" })).toEqual(["mod+z"]);
    expect(effectiveChordsV1("mod+z", "undo", { undo: "" })).toEqual([]);
  });

  it("real keyboard events from the user-event model resolve to the same verbs", async () => {
    const seen: ("undo" | "redo" | null)[] = [];
    const user = userEvent.setup();
    mount("canvas").focus();
    const listener = (event: KeyboardEvent) => { if (!["Control", "Shift"].includes(event.key)) seen.push(historyVerbForChordV1(event, {}, keyboardEventMatchesChord)); };
    document.addEventListener("keydown", listener);
    await user.keyboard("{Control>}z{/Control}");
    await user.keyboard("{Control>}{Shift>}z{/Shift}{/Control}");
    await user.keyboard("{Control>}y{/Control}");
    await user.keyboard("{Control>}{Shift>}y{/Shift}{/Control}");
    document.removeEventListener("keydown", listener);
    expect(seen).toEqual(["undo", "redo", "redo", null]);
  });

  for (const row of fixture.focus) {
    it(`${row.id}: ${row.ownsChord ? "keeps" : "yields"} Ctrl+Z, Ctrl+Shift+Z and Ctrl+Y`, () => {
      const target = mount(row.target);
      for (const key of [{ key: "z", ctrlKey: true, shiftKey: false }, { key: "Z", ctrlKey: true, shiftKey: true }, { key: "y", ctrlKey: true, shiftKey: false }]) {
        expect(controlOwnsKeyboardEvent({ ...key, metaKey: false, altKey: false, target }), `${row.id} ${key.key}`).toBe(row.ownsChord);
      }
    });
  }
});

describe("keyboard ownership across programs", () => {
  for (const row of shortcutOwners.cases) it(`resolves ${row.action} in ${row.mode ?? "the default mode"}`, () => {
    const { app, pluginId, hostMode } = shortcutOwners;
    const activeModeId = programModeIdV1(app, row.mode);
    expect(activeModeId).toBe(row.expectedMode);
    expect(activeModeId).not.toBe(hostMode);
    const requested: ShellInputActionV1 = { controllerId: app.id, action: row.action };
    const addressed = withDeclaredCommandAddressV1(requested, { pluginId, app, activeModeId });
    expect(addressed.commandAddress?.owner ?? null).toEqual(row.owner);
  });
});

it.each(foreignControls)("preserves keyboard ownership for $html across document transfer", ({ html, history, tool }) => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  try {
    const body = frame.contentDocument!.body;
    body.innerHTML = html;
    const target = body.firstElementChild!;
    for (const owner of [body, document.body]) {
      owner.append(target);
      const event = { target, key: "z", ctrlKey: true, altKey: false, metaKey: false, shiftKey: false };
      expect(controlOwnsKeyboardEvent(event)).toBe(history);
      expect(toolShortcutBlockedByFocus({ target })).toBe(tool);
    }
    target.remove();
  } finally {
    frame.remove();
  }
});
