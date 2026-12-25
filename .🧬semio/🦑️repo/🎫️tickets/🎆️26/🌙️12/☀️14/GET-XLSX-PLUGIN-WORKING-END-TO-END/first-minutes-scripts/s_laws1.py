exec(open("apply.py", encoding="utf-8").read())
SA = E + "🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🧪️tests/🚀️offer/"
put(SA + "🔣️.json", """{
  "asks": [
    { "name": "no argument", "args": [], "expected": false },
    { "name": "only hidden arguments", "args": [{ "presentation": { "kind": "hidden" }, "schema": { "kind": "text" } }], "expected": false },
    { "name": "every argument has a default", "args": [{ "default": "a", "schema": { "kind": "text" } }, { "default": 0, "schema": { "kind": "number" } }], "expected": false },
    { "name": "an unchecked box is a default", "args": [{ "schema": { "kind": "boolean" } }], "expected": false },
    { "name": "one argument without a default", "args": [{ "default": "a", "schema": { "kind": "text" } }, { "schema": { "kind": "text" } }], "expected": true }
  ],
  "labels": [
    { "label": "Charts and Pictures…", "asks": true, "expected": "Charts and Pictures…" },
    { "label": "Insert PivotTable……", "asks": false, "expected": "Insert PivotTable…" },
    { "label": "Sparklines ...", "asks": true, "expected": "Sparklines…" },
    { "label": "Page Setup…", "asks": false, "expected": "Page Setup…" },
    { "label": "Rename Worksheet", "asks": true, "expected": "Rename Worksheet…" },
    { "label": "Bold", "asks": false, "expected": "Bold" }
  ],
  "names": [
    { "declared": "Untitled spreadsheet", "locale": "en", "kept": [], "expected": "Untitled spreadsheet" },
    { "declared": "Unbenannte Tabelle", "locale": "de", "kept": ["Unbenannte Tabelle", "Unbenannte Tabelle 2"], "expected": "Unbenannte Tabelle 3" },
    { "declared": null, "locale": "de", "kept": ["Unbenannt"], "expected": "Unbenannt 2" },
    { "declared": null, "locale": "en", "kept": ["House"], "expected": "Untitled" }
  ],
  "tools": [
    { "label": "Bold (mod+b)", "apple": "Bold (⌘", "other": "Bold (Ctrl" },
    { "label": "Align left", "apple": "Align left", "other": "Align left" }
  ]
}
""")
put(SA + "🟦️.ts", '''/** 🚀️ When a menu entry asks, how it is labelled and how a new document is named; lodash trims and counts as the reference. */
import { expect, test } from "bun:test";
import range from "lodash/range";
import trimEnd from "lodash/trimEnd";
import { actionNeedsAnswer, offeredActionLabel } from "../../🟦️.tsx";
import { untitledLocalFileNameV1 } from "../../../../../🏛️ShellHost/🗂️local-catalog/📂️files/🟦️.tsx";
import { engagementOptionNameV1, windowEngagementToSpec } from "../../../../🛣️route-and-chrome/🟦️.tsx";
import fixture from "./🔣️.json";

test("an entry asks only where a person has to answer", () => {
  for (const row of fixture.asks) expect({ name: row.name, asks: actionNeedsAnswer({ args: row.args } as never) }).toEqual({ name: row.name, asks: row.expected });
});

test("a label ends in one ellipsis at most", () => {
  for (const row of fixture.labels) {
    expect(offeredActionLabel(row.label, row.asks)).toBe(row.expected);
    expect(trimEnd(offeredActionLabel(row.label, row.asks), "…. ")).toBe(trimEnd(row.label, "…. "));
  }
});

test("a new document is named by its app and numbered", () => {
  for (const row of fixture.names) {
    const kept = row.kept.map((name) => ({ name }));
    const name = untitledLocalFileNameV1(row.declared ?? undefined, kept, row.locale);
    expect(name).toBe(row.expected);
    const base = row.declared ?? (row.locale === "de" ? "Unbenannt" : "Untitled");
    expect(name).toBe([base, ...range(2, kept.length + 3).map((index) => `${base} ${index}`)].find((candidate) => !row.kept.includes(candidate))!);
  }
});

test("a toolbar entry is its icon, named with its chord, and groups are parted", () => {
  for (const row of fixture.tools) expect([row.apple, row.other].some((start) => engagementOptionNameV1(row.label).startsWith(start))).toBe(true);
  const action = { controllerId: "c", action: "toggle-bold" };
  const options = [{ id: "bold", label: "Bold (mod+b)", iconId: "bold", action }, { id: "separator-1" }, { id: "clear", label: "Clear formats", iconId: "eraser", action }] as never;
  const spec = windowEngagementToSpec({ options }, () => undefined)!;
  expect(spec.options!.map((option) => [option.id, option.separator === true, option.label])).toEqual([["bold", false, undefined], ["separator-1", true, undefined], ["clear", false, undefined]]);
  expect(spec.options![2]!.name).toBe("Clear formats");
});
''')
