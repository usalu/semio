/** 🧰️ Window utility shortcuts over `🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json`: a real jsdom `KeyboardEvent` dispatched on the focused element resolves to the utility a declared binding arms, or none, and every text surface keeps its letters. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { resolveUtilityShortcutIdV1, toolShortcutBlockedByFocus } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";

const fixture = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json"), "utf8"));
const roles: Readonly<Record<string, string>> = { textbox: "textbox", gridcell: "gridcell", combobox: "combobox" };

function focusTarget(focus: string): HTMLElement {
  const element = document.createElement(focus === "input" || focus === "textarea" || focus === "button" ? focus : "div");
  if (focus === "contenteditable") element.setAttribute("contenteditable", "true");
  if (roles[focus]) element.setAttribute("role", roles[focus]!);
  document.body.append(element);
  return element;
}

describe("🧰️ window utility shortcuts", () => {
  for (const row of fixture.cases) {
    it(row.name, () => {
      const target = focusTarget(row.focus);
      const event = new KeyboardEvent("keydown", { bubbles: true, ...row.event });
      target.dispatchEvent(event);
      expect(resolveUtilityShortcutIdV1(fixture.bindings, event, toolShortcutBlockedByFocus(event))).toBe(row.expected);
      target.remove();
    });
  }
});
