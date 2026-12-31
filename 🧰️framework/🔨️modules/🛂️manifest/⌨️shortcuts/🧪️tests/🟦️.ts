/** ⌨️ Neutral shortcut-catalogue cases, shared with `🦀️.rs`, and the shell table against React's own. */
import { expect, test } from "bun:test";
import { SHELL_KEYBINDINGS } from "../../../🖱️ui/🔨️modules/🕹️control-keybinding-context/🟦️.tsx";
import { APP_YIELDING_SHELL_CONTROL_IDS, effectiveChordsV1 } from "../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts";
import { appFindV1, appShortcutRowsV1, canonicalShortcutChordV1, declaredAppFindV1, shellOverridesForAppV1, keybindingControlIdV1, shortcutConflictsV1, shortcutOverviewV1, type ShortcutRowV1 } from "../🟦️.ts";
import shell from "../🔣️shell.json";
import fixture from "./🧫️fixtures/🔣️.json";
import addressedActivation from "./🧫️fixtures/addressed-activation.json";

test("addressed activation catalogue controls match their dispatched override keys", () => {
  for (const row of addressedActivation) {
    const rows = appShortcutRowsV1({ keybindings: [{ keys: "p", action: { action: row.action, args: row.args } }] }, String);
    expect(rows[0]?.controlId).toBe(row.expected);
    expect(rows[0]?.controlId).toBe(keybindingControlIdV1(row.action, row.args));
    expect(effectiveChordsV1("p", keybindingControlIdV1(row.action, row.args), { [rows[0]!.controlId]: "mod+k" })).toEqual(["mod+k"]);
  }
});

test("control ids, chords and conflicts follow the neutral cases", () => {
  for (const row of fixture.controlIds) expect(keybindingControlIdV1(row.action, row.args)).toBe(row.expected);
  for (const row of fixture.chords) expect(canonicalShortcutChordV1(row.chord, row.apple)).toBe(row.expected);
  const listed = fixture.overview.rows.map((row) => ({ controlId: row.controlId, label: { en: row.en, de: row.de }, keys: row.keys, topic: row.topic as ShortcutRowV1["topic"], scope: "app" as const, yields: false, contexts: [] }));
  for (const item of fixture.overview.cases) expect<unknown>(shortcutOverviewV1(listed, item.query, item.locale as "en" | "de").map((group) => [group.topic, group.rows.map((row) => row.controlId)])).toEqual(item.expected);
  for (const item of fixture.conflicts) {
    const rows = item.rows.map((row): ShortcutRowV1 => ({ label: { en: row.controlId, de: row.controlId }, topic: "edit", yields: false, contexts: [], ...(row as Pick<ShortcutRowV1, "controlId" | "keys" | "scope">) }));
    expect<unknown>(shortcutConflictsV1(rows, item.apple)).toEqual(item.expected);
  }
});

test("an app's declared find and the shell chord that yields to it follow the neutral cases", () => {
  for (const row of fixture.appFind.declarations) {
    expect<unknown>(appFindV1(row.action, row.args)).toEqual(row.expected);
    expect<unknown>(declaredAppFindV1({ keybindings: [{ action: { action: row.action, args: row.args } }] })).toEqual(row.expected);
  }
  for (const row of fixture.appFind.overrides) expect<unknown>(shellOverridesForAppV1(row.user as Record<string, string>, row.declaresFind)).toEqual(row.expected);
});

test("the shell rows are React's shell table", () => {
  expect(Object.fromEntries(shell.map((row) => [row.controlId, row.keys]))).toEqual(SHELL_KEYBINDINGS);
  expect(new Set(shell.filter((row) => row.yields).map((row) => row.controlId))).toEqual(new Set(APP_YIELDING_SHELL_CONTROL_IDS));
});

test("an argument binding is its own control with the option's label and a dropped utility key is reported", () => {
  const rows = appShortcutRowsV1(
    {
      keybindings: [{ keys: "p", action: { action: "arrange", args: { operation: "group" } } }],
      commands: [{ id: "arrange", label: "Arrange", args: [{ id: "operation", schema: { options: [{ value: "group", label: "Group" }] } }] }],
      utilities: [{ id: "pen", label: "Pen", keys: "p" }],
    },
    (label) => String(label),
  );
  expect(rows.map((row) => [row.controlId, row.label.en])).toEqual([["arrange:operation=group", "Arrange: Group"], ["setActiveUtility:utilityId=pen", "Pen"]]);
  expect(shortcutConflictsV1(rows, false)).toHaveLength(1);
});
