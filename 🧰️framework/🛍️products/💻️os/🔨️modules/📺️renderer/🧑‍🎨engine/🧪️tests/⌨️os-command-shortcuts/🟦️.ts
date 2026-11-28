// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import userEvent from "@testing-library/user-event";
import { describe, expect, test } from "vitest";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";
import { SHELL_KEYBINDINGS } from "@semio-tech/ui/modules/control-keybinding-context";
import { buildOsCommands } from "../../🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import {
  keyboardEventMatchesChord,
  controlOwnsKeyboardEvent
} from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import controlCases from "../🧫️fixtures/⌨️control-key-ownership/🔣️.json";

const engineRoot = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const fixture = JSON.parse(readFileSync(join(engineRoot, "🧪️tests/🧫️fixtures", "⌨️os-command-shortcuts", "🔣️.json"), "utf8"));

describe("focused control keyboard ownership", () => {
  test.each(controlCases)("$id", (row) => {
    const make = (spec: { tag: string; attributes?: Record<string, string> }) => {
      const element = document.createElement(spec.tag);
      for (const [key, value] of Object.entries(spec.attributes ?? {})) element.setAttribute(key, value);
      return element;
    };
    const target = make(row);
    (row.within ?? []).reduceRight<Element>((child, spec) => { const parent = make(spec); parent.append(child); return parent; }, target);
    const event = new KeyboardEvent("keydown", {...row, bubbles:true});
    let owned: boolean | undefined;
    target.addEventListener("keydown", (event) => owned = controlOwnsKeyboardEvent(event));
    target.dispatchEvent(event);
    expect(owned).toBe(row.owned);
  });

  test("preserves native Enter and Space activation through the user-event oracle", async () => {
    const button = document.createElement("button");
    const input = document.createElement("input");
    document.body.append(button, input);
    let activations = 0;
    let shortcuts = 0;
    const route = (event: KeyboardEvent) => {
      if (controlOwnsKeyboardEvent(event)) return;
      if (!["Enter", " ", "z"].includes(event.key)) return;
      event.preventDefault();
      shortcuts += 1;
    };
    document.addEventListener("keydown", route);
    button.addEventListener("click", () => activations += 1);
    try {
      const user = userEvent.setup();
      button.focus();
      await user.keyboard("{Enter} ");
      expect(activations).toBe(2);
      expect(shortcuts).toBe(0);
      await user.keyboard("{Control>}z{/Control}");
      expect(shortcuts).toBe(1);
      await user.tab();
      expect(document.activeElement).toBe(input);
      await user.keyboard("vector");
      expect(input.value).toBe("vector");
    } finally {
      document.removeEventListener("keydown", route);
      button.remove();
      input.remove();
    }
  });
});

describe("⌨️ OS command shortcut ownership", () => {
  

  test("React's command producer is the platform-keymap oracle", () => {
    const command = buildOsCommands([], [], false).find(({ id }) => id === fixture.commandId);
    expect(command?.keybindings).toEqual(fixture.bindings);
    expect(command?.keybindings.some(({ chord }) => chord === fixture.retiredChord)).toBe(false);
  });

  test("the command registry alone owns the fullscreen chord, the shell table carries no row for it", () => {
    expect(fixture.commandId in SHELL_KEYBINDINGS).toBe(false);
    expect(Object.values(SHELL_KEYBINDINGS)).not.toContain(fixture.retiredChord);
  });

  test("React's matcher keeps the explicit Mac chord distinct from the Find mod chord", () => {
    const event = { key: fixture.collision.event.key, ctrlKey: fixture.collision.event.ctrl, metaKey: fixture.collision.event.meta, shiftKey: fixture.collision.event.shift, altKey: fixture.collision.event.alt };
    expect(keyboardEventMatchesChord(event, fixture.collision.matches)).toBe(true);
    expect(keyboardEventMatchesChord(event, fixture.collision.refuses)).toBe(false);
  });

  test("WGPU routes matched OS commands locally and leaves argument commands staged", () => {
    const shell = readModuleTreeSource(join(engineRoot, "🧱️elements", "🐚️Shell", "🎯️targets", "🧊️wgpu", "🦀️.rs"));
    expect(shell).not.toContain('(\"os.toggleFullscreen\", \"mod+shift+f\")');
    expect(shell).not.toContain("let fullscreen_chord =");
    expect(shell).toContain("self.as_actions().apply_os_command(&entry.definition.id, None).await?");
    expect(shell).toContain("self.input.overlay_state = OverlayState::Search");
    expect(shell).toContain("self.as_actions().dispatch_command(invocation).await?");
  });
});
