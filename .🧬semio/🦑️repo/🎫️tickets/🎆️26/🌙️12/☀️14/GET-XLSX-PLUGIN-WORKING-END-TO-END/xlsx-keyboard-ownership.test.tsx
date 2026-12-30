import { useRef } from "react";
import { afterEach, expect, test } from "vitest";
import { cleanup, render } from "@semio-tech/ui-react/test";
import { claimKeyboardEvent, keyboardEventClaimed, useShellKeydown } from "@semio-tech/ui-react";
import { matchAppShortcutV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import vectors from "./xlsx-keyboard-ownership.json";

afterEach(cleanup);

test.each(vectors.turns)("shell key turns for $key", ({ key, invoked, claimed }) => {
  const calls: string[] = [];
  function KeyboardShell() {
    const root = useRef<HTMLDivElement>(null);
    useShellKeydown(root, () => { calls.push("command"); }, "command");
    useShellKeydown(root, event => {
      calls.push("shortcut");
      if (event.key === "v") claimKeyboardEvent(event);
    });
    useShellKeydown(root, () => { calls.push("typing"); }, "typing");
    useShellKeydown(root, () => { calls.push("reserved"); }, "reserved");
    return <div ref={root}><button>Focus</button></div>;
  }
  const { getByRole } = render(<KeyboardShell />);
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
  getByRole("button").dispatchEvent(event);
  expect(calls).toEqual(invoked);
  expect(keyboardEventClaimed(event)).toBe(claimed);
  expect(event.defaultPrevented).toBe(false);
});

test.each(vectors.matches)("$id", ({ keys, reserved, utilities, owned, action, utilityId }) => {
  const bindings = [
    { keys, action: { action: "copy" } },
    { keys, action: { action: "paste" } },
    { keys, action: { action: "setActiveUtility", args: { utilityId: "paste-tool" } } },
  ];
  const event = { key: "v", ctrlKey: true, metaKey: false, altKey: false, shiftKey: false };
  const selected = matchAppShortcutV1(bindings, event, new Set(reserved), utilities, binding => owned.includes(binding.action.action));
  expect(selected?.binding.action.action ?? null).toBe(action);
  expect(selected?.utilityId ?? null).toBe(utilityId);
});
