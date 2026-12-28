/** 🪪️ One keydown, one owner: paste keeps its keydown un-prevented (the native `paste` event carries the system clipboard), so the app keybinding claims it and the command palette must not run the same command again (the Draw double paste of layers-arrange steps 30 to 32). Corpus rows live in the JSON beside this file. */
import { describe, expect, it } from "vitest";
import { renderHook } from "@testing-library/react";
import { claimKeyboardEvent, keyboardEventClaimed, useShellKeydown } from "@semio-tech/ui-react";
import corpus from "./🔣️.json";

type Row = { readonly name: string; readonly key: string; readonly appBinds: boolean; readonly expectedApp: number; readonly expectedPalette: number; readonly expectedDefaultPrevented: boolean };

const keydown = (key: string) => new KeyboardEvent("keydown", { key, ctrlKey: true, cancelable: true, bubbles: true });

describe("a shell keydown has exactly one owner", () => {
  for (const row of corpus as readonly Row[]) it(row.name, () => {
    const root = document.createElement("main");
    document.body.append(root);
    const scope = { current: root };
    let app = 0, palette = 0, typing = 0;
    const hook = renderHook(() => {
      useShellKeydown(scope, event => {
        if (event.defaultPrevented) return;
        palette++;
        event.preventDefault();
      }, "command");
      useShellKeydown(scope, event => {
        if (!row.appBinds) return;
        app++;
        if (row.key === "v") claimKeyboardEvent(event);
        else event.preventDefault();
      });
      useShellKeydown(scope, event => {
        if (!event.defaultPrevented) typing++;
      }, "typing");
    });
    try {
      const event = keydown(row.key);
      expect(root.dispatchEvent(event)).toBe(!row.expectedDefaultPrevented);
      expect({ app, palette, typing }).toEqual({ app: row.expectedApp, palette: row.expectedPalette, typing: 0 });
    } finally {
      hook.unmount();
      root.remove();
    }
  });

  it("keeps the palette subscribed when the last window shortcut unmounts", () => {
    const root = document.createElement("main");
    document.body.append(root);
    const scope = { current: root };
    const calls: string[] = [];
    const command = renderHook(() => useShellKeydown(scope, () => calls.push("command"), "command"));
    const shortcut = renderHook(() => useShellKeydown(scope, () => calls.push("shortcut")));
    shortcut.unmount();
    try {
      root.dispatchEvent(keydown("k"));
      expect(calls).toEqual(["command"]);
    } finally {
      command.unmount();
      root.remove();
    }
  });

  it("claims are per event", () => {
    const first = keydown("v"), second = keydown("v");
    claimKeyboardEvent(first);
    expect([keyboardEventClaimed(first), keyboardEventClaimed(second)]).toEqual([true, false]);
  });
});
