/** 🧪️ The block 2D surface fixture checked against the editor and framework sources: bound chords, the chords the framework owns, and what the palette hides. */
import { describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import fixture from "./🧫️fixtures/🔣️surface.json";

const editor = readFileSync(resolve(import.meta.dir, "../🦀️.rs"), "utf8");
const rootOf = (folder: string): string => (existsSync(resolve(folder, "🧰️framework")) ? folder : rootOf(resolve(folder, "..")));
const root = rootOf(import.meta.dir);
const manifest = resolve(root, "🧰️framework/🔨️modules/🛂️manifest");
const chords = (keys: string) => keys.split(",");

function rustSources(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = resolve(folder, entry.name);
    if (entry.isDirectory()) return entry.name.includes("tests") ? [] : rustSources(path);
    return entry.name.endsWith(".rs") ? [readFileSync(path, "utf8")] : [];
  });
}

describe("block 2D surface fixture", () => {
  test("lists the editor's own keybindings", () => {
    expect([...editor.matchAll(/\.keybinding\("([^"]+)", "([^"]+)"\)/g)].map(([, keys, action]) => ({ keys: keys!, action: action! }))).toEqual(fixture.keybindings);
  });

  test("reserves every chord the framework actions declare, and no editor chord collides", () => {
    const declared = rustSources(manifest).flatMap((source) => [...source.matchAll(/(?:with_keys\(|keys: Some\()"([^"]+)"/g)].flatMap((match) => chords(match[1]!)));
    for (const chord of declared) expect(fixture.reservedChords).toContain(chord);
    const bound = fixture.keybindings.flatMap((binding) => chords(binding.keys));
    expect(new Set(bound).size).toBe(bound.length);
    for (const chord of bound) expect(fixture.reservedChords).not.toContain(chord);
  });

  test("names what the palette hides", () => {
    const hidden = [...editor.matchAll(/CommandDefinition::[a-z_]+\("([^"]+)".*with_in_palette\(false\)/g)].map((match) => match[1]!);
    expect(hidden).toEqual(fixture.palette.hidden);
    for (const id of fixture.palette.shown) expect(hidden).not.toContain(id);
  });
});
