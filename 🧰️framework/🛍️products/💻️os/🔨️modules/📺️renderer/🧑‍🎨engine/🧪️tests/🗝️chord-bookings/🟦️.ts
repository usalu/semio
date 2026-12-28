/** 🗝️ Law: no chord of the Draw page is booked twice unseen. The shell's table, the framework's action keys and the editor's own keys are read from their sources, compared in one form (`mod` is Ctrl and Command), and every double booking has to stand in the list below with its reason. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const repo = resolve(import.meta.dir, "../../../../../../../..");
const text = (path: string) => readFileSync(resolve(repo, path), "utf8");

/** ⚖️ One form for every spelling of a chord that carries a modifier; a bare key belongs to whatever has the focus. */
export function chordFormsV1(chords: string): readonly string[] {
  return chords.split(",").map((chord) => chord.trim().toLowerCase()).filter(Boolean).flatMap((chord) => {
    const parts = chord.split("+"), key = parts.pop()!, modifiers = parts.filter((part) => part !== "mod");
    if (parts.length === 0) return [];
    return (parts.includes("mod") ? ["ctrl", "meta"] : [null]).map((mod) => [...new Set(mod === null ? modifiers : [...modifiers, mod])].sort().concat(key).join("+"));
  });
}

const shell = text("🧰️framework/🔨️modules/🖱️ui/🔨️modules/🕹️control-keybinding-context/🟦️.tsx");
const table = shell.slice(shell.indexOf("export const SHELL_KEYBINDINGS"), shell.indexOf("\n}", shell.indexOf("export const SHELL_KEYBINDINGS")));
const framework = ["⏪️history-and-host-event-actions", "🗃️utility-tool-and-document-actions"].map((name) => text(`🧰️framework/🔨️modules/🛂️manifest/🕹️actions/${name}/🦀️.rs`)).join("\n");
const editor = text("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs");

const bookings: readonly (readonly [string, string])[] = [
  ...[...table.matchAll(/"([a-zA-Z.]+)": "([^"]+)",/g)].map(([, control, keys]) => [keys!, `shell ${control}`] as const),
  ...[...framework.matchAll(/\.with_keys\("([^"]+)"\)/g)].map(([, keys], index) => [keys!, `framework action ${index + 1}`] as const),
  ...[...editor.matchAll(/\.keybinding(?:_with_args)?\("([^"]+)", "([a-zA-Z]+)"(?:, drawing_operation_args\("([a-zA-Z]+)"\))?/g)].map(([, keys, action, operation]) => [keys!, `draw ${operation ?? action}`] as const),
  ["mod+s", "shell file key"], ["mod+o", "shell file key"],
];

/** 📒️ The double bookings that are known, each with why it may stand. */
const known: Readonly<Record<string, string>> = {
  "ctrl+[": "back in the shell yields to the editor's send backward", "meta+[": "back in the shell yields to the editor's send backward",
  "ctrl+]": "forward in the shell yields to the editor's bring forward", "meta+]": "forward in the shell yields to the editor's bring forward",
  "alt+ctrl+v": "the viewer role yields to the editor's paste style", "alt+meta+v": "the viewer role yields to the editor's paste style",
  "ctrl+z": "history: the framework action and the editor's binding are the same step", "meta+z": "history: the framework action and the editor's binding are the same step",
  "ctrl+shift+z": "history: as above", "meta+shift+z": "history: as above",
  "ctrl+b": "OPEN: bold and the shell's top left panel both answer", "meta+b": "OPEN: bold and the shell's top left panel both answer",
};

test("every chord booked twice on the Draw page is known and explained", () => {
  const owners = new Map<string, Set<string>>();
  for (const [keys, owner] of bookings) for (const chord of chordFormsV1(keys)) (owners.get(chord) ?? owners.set(chord, new Set()).get(chord)!).add(owner);
  const doubled = [...owners].filter(([, who]) => who.size > 1);
  expect(doubled.filter(([chord]) => !(chord in known)).map(([chord, who]) => `${chord}: ${[...who].join(" | ")}`)).toEqual([]);
  expect(Object.keys(known).filter((chord) => !doubled.some(([found]) => found === chord))).toEqual([]);
  expect(bookings.length).toBeGreaterThan(90);
});

test("the order verbs have a chord every keyboard layout can type", () => {
  for (const [chord, operation] of [["mod+alt+arrowup", "bringForward"], ["mod+alt+arrowdown", "sendBackward"], ["mod+alt+shift+arrowup", "bringToFront"], ["mod+alt+shift+arrowdown", "sendToBack"]]) expect(bookings).toContainEqual([chord!, `draw ${operation}`]);
});
