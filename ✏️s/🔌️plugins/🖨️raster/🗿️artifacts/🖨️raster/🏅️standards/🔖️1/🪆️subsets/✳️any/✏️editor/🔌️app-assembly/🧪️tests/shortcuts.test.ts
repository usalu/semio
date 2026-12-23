/** 🧪️ Checks the shared shortcut table against the declared bindings and labels, with i18next resolving each language. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import i18next from "i18next";
import fixture from "./shortcuts.json";

const source = readFileSync(resolve(import.meta.dir, "../🦀️.rs"), "utf8");
const table = readFileSync(resolve(import.meta.dir, "../../🎮️commands/🔭️view/📇️contracts/🦀️.rs"), "utf8");
const viewCommands = [...table.matchAll(/\("(\w+)", \["([^"]+)", "([^"]+)"\], \[[^\]]+\], "\w+", "([^"]+)"\)/gu)].map(([, action, en, de, keys]) => ({ action: action!, en: en!, de: de!, keys: keys! }));
const bindings = [...source.matchAll(/\.keybinding\("([^"]+)", "([^"]+)"\)/gu)].map(([, keys, action]) => ({ keys: keys!, action: action! })).concat(viewCommands.map(({ keys, action }) => ({ keys, action })));
const toolKeys = [...source.matchAll(/keys: Some\("([^"]+)"\.into\(\)\)/gu)].map(([, keys]) => keys!);

describe("⌨️ raster keyboard shortcuts", () => {
  test("every table row is declared once and no chord is bound twice", () => {
    for (const { keys, action } of fixture.shortcuts) expect(bindings.filter((binding) => binding.keys === keys)).toEqual([{ keys, action }]);
    const chords = [...bindings.map((binding) => binding.keys), ...toolKeys, ...fixture.framework.map((row) => row.keys)].flatMap((keys) => keys.split(","));
    expect(chords.filter((chord, at) => chords.indexOf(chord) !== at)).toEqual([]);
  });

  test("each command is labelled in both languages", async () => {
    const oracle = i18next.createInstance();
    await oracle.init({ initAsync: false, showSupportNotice: false, lng: "en", keySeparator: false, nsSeparator: false, resources: Object.fromEntries((["en", "de"] as const).map((locale) => [locale, { translation: Object.fromEntries(fixture.shortcuts.map((row) => [row.action, row[locale]])) }])) });
    for (const row of fixture.shortcuts) {
      const declared = new RegExp(`CommandDefinition::bounded_catalog\\("${row.action}", LocalizedLabel::native\\("([^"]+)", "([^"]+)"\\)`, "u").exec(source);
      const viewed = viewCommands.find((command) => command.action === row.action);
      expect(viewed ? [viewed.en, viewed.de] : [declared?.[1], declared?.[2]], row.action).toEqual([oracle.t(row.action, { lng: "en" }), oracle.t(row.action, { lng: "de" })]);
    }
  });
});
