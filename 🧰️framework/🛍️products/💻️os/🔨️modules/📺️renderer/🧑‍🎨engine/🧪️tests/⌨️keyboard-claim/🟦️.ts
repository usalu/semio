/** 🪪️ One keydown, one owner: paste keeps its keydown un-prevented (the native `paste` event carries the system clipboard), so the app keybinding claims it and the command palette must not run the same command again (the Draw double paste of layers-arrange steps 30 to 32). Corpus rows live in the JSON beside this file. */
import { describe, expect, it } from "vitest";
import corpus from "./🔣️.json";
import { claimKeyboardEvent, keyboardEventClaimed } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";

type Row = { readonly name: string; readonly key: string; readonly appBinds: boolean; readonly expectedApp: number; readonly expectedPalette: number; readonly expectedDefaultPrevented: boolean };

const keydown = (key: string) => {
  const event = { key, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; } };
  return event;
};

describe("a shell keydown has exactly one owner", () => {
  for (const row of corpus as readonly Row[]) it(row.name, () => {
    const event = keydown(row.key);
    let app = 0, palette = 0;
    const appListener = () => {
      if (!row.appBinds) return;
      app += 1;
      if (row.key === "v") claimKeyboardEvent(event); else event.preventDefault();
    };
    const paletteListener = () => {
      if (event.defaultPrevented || keyboardEventClaimed(event)) return;
      palette += 1;
      event.preventDefault();
    };
    appListener();
    paletteListener();
    expect({ app, palette, defaultPrevented: event.defaultPrevented }).toEqual({ app: row.expectedApp, palette: row.expectedPalette, defaultPrevented: row.expectedDefaultPrevented });
  });

  it("claims are per event", () => {
    const first = keydown("v"), second = keydown("v");
    claimKeyboardEvent(first);
    expect([keyboardEventClaimed(first), keyboardEventClaimed(second)]).toEqual([true, false]);
  });
});
