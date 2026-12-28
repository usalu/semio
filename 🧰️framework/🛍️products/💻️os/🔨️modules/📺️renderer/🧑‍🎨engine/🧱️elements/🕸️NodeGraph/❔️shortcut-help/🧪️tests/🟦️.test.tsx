// @vitest-environment jsdom
/** 🧪️ The declared shortcuts against the key map, their shape judged by Ajv, the dialog's names by dom-accessibility-api and its markup by axe-core. */

import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import Ajv2020 from "ajv/dist/2020";
import axe from "axe-core";
import { computeAccessibleName } from "dom-accessibility-api";
import { afterEach, describe, expect, it } from "vitest";
import { graphKeyIntent, type GraphKeyPress } from "../../⌨️keymap/🟦️.ts";
import keymapSource from "../../⌨️keymap/🟦️.ts?raw";
import { GRAPH_SHORTCUT_GROUPS, GraphShortcutHelp, graphChordNames } from "../🟦️.tsx";
import shortcuts from "../🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";

afterEach(cleanup);

const rows = GRAPH_SHORTCUT_GROUPS.flatMap((group) => group.rows) as readonly { readonly id: string; readonly intent?: string; readonly chords: readonly (readonly string[])[] }[];
const GESTURES = ["doubleclick", "wheel", "scroll", "pinch", "middledrag"];
const KEYS: Readonly<Record<string, readonly string[]>> = { arrows: ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"], plus: ["+"], minus: ["-"], enter: ["Enter"], escape: ["Escape"], delete: ["Delete"], backspace: ["Backspace"], contextmenu: ["ContextMenu"], f2: ["F2"], f10: ["F10"] };

function presses(chord: readonly string[], primary: "ctrlKey" | "metaKey"): GraphKeyPress[] {
  const last = chord.at(-1)!;
  const shiftKey = chord.includes("shift") || last === "?";
  return (KEYS[last] ?? [shiftKey && last.length === 1 ? last.toUpperCase() : last]).map((key) => ({
    key, code: last === "0" ? "Digit0" : undefined, ctrlKey: false, metaKey: false, shiftKey, altKey: chord.includes("alt"), [primary]: chord.includes("mod"),
  }));
}

describe("declared shortcuts", () => {
  it("has the declared shape", () => {
    const validate = new Ajv2020().compile(schema);
    expect(validate(shortcuts), JSON.stringify(validate.errors)).toBe(true);
  });

  it("lists every key intent kind", () => {
    const declared = [...keymapSource.matchAll(/readonly kind: "(\w+)"/g)].map((match) => match[1]!);
    expect(declared).toContain("help");
    expect([...new Set(rows.flatMap((row) => (row.intent ? [row.intent] : [])))].sort()).toEqual(declared.sort());
  });

  it.each(rows)("$id: every listed press means what the row says", (row) => {
    for (const chord of row.chords.filter((entry) => !GESTURES.includes(entry[0]!))) {
      for (const primary of ["ctrlKey", "metaKey"] as const) {
        for (const press of presses(chord, primary)) expect(graphKeyIntent(press)?.kind ?? null, JSON.stringify(press)).toBe(row.intent ?? null);
      }
    }
  });

  it.each(fixture.chords)("names $chord for apple=$apple in $language", ({ chord, apple, language, names }) => {
    expect(graphChordNames(chord, language, apple)).toEqual(names);
  });
});

describe("shortcut dialog", () => {
  const Surface = ({ language }: { readonly language: string }) => {
    const [open, setOpen] = React.useState(false);
    return <GraphShortcutHelp open={open} onOpenChange={setOpen} language={language} apple={false} />;
  };

  it.each(["en", "de"] as const)("opens by its button, names itself in %s, passes axe and returns focus on Escape", async (language) => {
    const view = render(<Surface language={language} />);
    const button = view.getByRole("button", { name: shortcuts.text.open[language] });
    button.focus();
    fireEvent.click(button);
    const dialog = view.getByRole("dialog");
    expect(computeAccessibleName(dialog)).toBe(shortcuts.text.title[language]);
    expect([...dialog.querySelectorAll("h3")].map((heading) => heading.textContent)).toEqual(shortcuts.groups.map((group) => group.title[language]));
    expect(dialog.querySelectorAll("[data-graph-shortcut]")).toHaveLength(rows.length);
    expect((await axe.run(dialog, { rules: { "color-contrast": { enabled: false }, region: { enabled: false } } })).violations).toEqual([]);
    fireEvent.keyDown(dialog, { key: "Escape" });
    expect(view.queryByRole("dialog")).toBeNull();
    expect(document.activeElement).toBe(button);
  });

  it.each(fixture.sections)("folds a shortcut section in $language", ({ language, initial, toggled }) => {
    const view = render(<Surface language={language} />);
    fireEvent.click(view.getByRole("button", { name: shortcuts.text.open[language as "en" | "de"] }));
    const heading = view.getAllByRole("heading", { level: 3 })[0]!;
    const trigger = heading.querySelector("button")!;
    expect(trigger.getAttribute("aria-expanded")).toBe(String(initial));
    fireEvent.click(trigger);
    expect(trigger.getAttribute("aria-expanded")).toBe(String(toggled));
    expect(document.getElementById(trigger.getAttribute("aria-controls")!)?.hidden).toBe(true);
  });

  it("keeps keys pressed in the dialog off the graph", () => {
    const heard: string[] = [];
    const view = render(<div onKeyDown={(event) => heard.push(event.key)}><Surface language="en" /></div>);
    fireEvent.click(view.getByRole("button", { name: shortcuts.text.open.en }));
    fireEvent.keyDown(view.getByRole("dialog"), { key: "Delete" });
    expect(heard).toEqual([]);
  });
});
