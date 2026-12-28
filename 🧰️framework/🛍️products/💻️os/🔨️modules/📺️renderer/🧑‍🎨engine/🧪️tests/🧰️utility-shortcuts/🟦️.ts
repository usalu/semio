/** 🧰️ Window utility shortcuts over `🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json`: a real jsdom `KeyboardEvent` dispatched on the focused element resolves to the utility a declared binding arms, or none, and every text surface keeps its letters. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { matchAppShortcutV1, toolShortcutBlockedByFocus } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";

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
  for (const row of fixture.collisions.cases) {
    it(row.window + " claims " + row.key, () => {
      const event = new KeyboardEvent("keydown", { key: row.key });
      const kind = fixture.windows.mounted.find((item: { id: string }) => item.id === row.window)?.windowKindId;
      const utilities = fixture.windows.kinds.find((item: { id: string }) => item.id === kind)?.utilities ?? [];
      const hit = matchAppShortcutV1(fixture.collisions.bindings, event, new Set(), utilities,
        ({ action }) => fixture.collisions.commands.includes(action.action) || fixture.collisions.actions[kind]?.includes(action.action));
      expect(hit?.utilityId ?? hit?.binding.action.action ?? null).toBe(row.expected);
    });
  }
  it("reserves each shell chord independently and keeps the remaining utility chord", () => {
    const blocked = new Set(["r"]);
    const bindings = fixture.collisions.bindings;
    const match = (key: string) => matchAppShortcutV1(bindings, new KeyboardEvent("keydown", { key }), blocked, ["selectMarquee"], () => false);
    expect(match("r")).toBeNull();
    expect(match("v")?.utilityId).toBe("selectMarquee");
  });
  for (const row of fixture.cases) {
    it(row.name, () => {
      const target = focusTarget(row.focus);
      const event = new KeyboardEvent("keydown", { bubbles: true, ...row.event });
      target.dispatchEvent(event);
      const utilities = toolShortcutBlockedByFocus(event) ? [] : fixture.windows.kinds.find((item: { id: string }) => item.id === "canvas").utilities;
      expect(matchAppShortcutV1(fixture.bindings, event, new Set(), utilities, () => false)?.utilityId ?? null).toBe(row.expected);
      target.remove();
    });
  }
});
