/** ⌨️ Keydown-level routing of an app chord over `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️keybinding-route/🔣️.json`, shared with the wgpu twin `route_app_keybinding_v1`: a real `KeyboardEvent` is matched against the chord, the editable-field ownership is read off the event target, and the route is decided by `routeAppKeybindingV1`. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { resolveProgramCommandAddressV1 } from "@semio-tech/framework";
import { resolveUtilityChordV1, routeAppKeybindingV1 } from "../../🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts";
import { controlOwnsKeyboardEvent, keyboardEventMatchesChord } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";

import utilityFixture from "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json";

const fixture = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️keybinding-route/🔣️.json"), "utf8"));
const ids = (values: readonly string[]) => values.map((id) => ({ id }));
const app = {
  id: fixture.app.id,
  actions: [],
  commands: ids(fixture.app.commands),
  modes: fixture.app.modes.map((mode: { id: string; commands: string[] }) => ({ id: mode.id, commands: ids(mode.commands) })),
  windowKinds: fixture.app.windowKinds.map((kind: { actions: string[] }) => ({ actions: ids(kind.actions) })),
};
const kinds = fixture.app.windowKinds.map((kind: { id: string; actions: string[] }) => ({ id: kind.id, actionIds: kind.actions }));

describe("⌨️ app chord routing", () => {
  for (const row of fixture.cases) {
    it(row.name, () => {
      const field = document.createElement(row.editableFocused ? "input" : "div");
      document.body.append(field);
      const event = new KeyboardEvent("keydown", { key: "Delete", bubbles: true });
      field.dispatchEvent(event);
      Object.defineProperty(event, "target", { value: field });
      expect(keyboardEventMatchesChord(event, "delete")).toBe(true);
      const route = routeAppKeybindingV1({
        kinds,
        mounted: fixture.mounted,
        focusedWindowId: row.focusedWindowId,
        actionId: row.actionId,
        editableFocused: controlOwnsKeyboardEvent(event),
        isCommand: resolveProgramCommandAddressV1({ pluginId: fixture.pluginId, app, activeModeId: row.activeModeId }, row.actionId) !== null,
      });
      expect(route.kind).toBe(row.expected.kind);
      if ("target" in route && row.expected.windowId !== undefined) expect(route.target.windowId).toBe(row.expected.windowId);
      field.remove();
    });
  }
});

describe("window utility routing", () => {
  const { kinds, mounted, cases } = utilityFixture.windows;
  it.each(cases)("$name", row => {
    const target = resolveUtilityChordV1(kinds, mounted, row.focused, row.utility, id => (row.armed as string[]).includes(id));
    expect(target).toEqual(row.expected);
  });
});
