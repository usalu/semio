import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";

/** ⌨️ The chords of the wfc3d editor, held against the framework's own chord table. */
type Chords = { editor: { keys: string; action: string }[]; framework: { verb: string; action: string; keys: string }[] };

const at = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
const chords = JSON.parse(at("../../🧫️fixtures/⌨️chords.json")) as Chords;
const repository = "../".repeat(13);
const framework = at(`${repository}🧰️framework/🔨️modules/⏯️tool-run/🏷️actions-labels/🦀️.rs`);
const editor = at("../../../🦀️.rs");

describe("wfc3d keyboard", () => {
  test("no editor chord shadows another or a framework chord", () => {
    const keys = [...chords.editor, ...chords.framework].map((entry) => entry.keys);
    expect(new Set(keys).size).toBe(keys.length);
  });

  test("the editor declares exactly the listed chords", () => {
    const declared = [...editor.matchAll(/\.keybinding\("([^"]+)", "([^"]+)"\)/g)].map((match) => ({ keys: match[1], action: match[2] }));
    expect(declared).toEqual(chords.editor);
  });

  test("the run controls use the framework's chords", () => {
    const constants = [...framework.matchAll(/TOOL_RUN_\w+_CHORD: &str = "([^"]+)"/g)].map((match) => match[1]);
    for (const entry of chords.framework.filter((entry) => entry.action.startsWith("toolRun"))) expect(constants).toContain(entry.keys);
  });
});
