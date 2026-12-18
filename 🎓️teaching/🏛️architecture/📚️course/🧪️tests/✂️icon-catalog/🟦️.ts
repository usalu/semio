import { ICONS, SHORTCODE_EMOJI } from "@semio-tech/assets";
import { transformSync } from "esbuild";
import { describe, expect, it } from "vitest";
import { ICON_CATALOG_MINIMUM_ENTRIES, SHORTCODE_TABLE_MINIMUM_ENTRIES, mentionedIconNames, pruneIconCatalogs, pruneShortcodeTables } from "../../🏗️builder/🌐️vite/✂️icon-catalog/🟦️.ts";

const identifier = /^[A-Za-z_$][\w$]*$/u;
const catalogChunk = (icons: Readonly<Record<string, string>>, tail = ""): string => `const catalog={${Object.entries(icons).map(([name, svg]) => `${identifier.test(name) ? name : JSON.stringify(name)}:\`${svg}\``).join(",")}};${tail}`;
const generated = Object.fromEntries(Array.from({ length: 150 }, (_, index) => [`icon-${index}`, `<svg viewBox="0 0 24 24"><path d="M${index} 0"/></svg>`]));
const names = (code: string): string[] => [...code.matchAll(/(?:"([^"]+)"|([A-Za-z_$][\w$]*)):`<svg/gu)].map((match) => (match[1] ?? match[2])!);

describe("the icon catalog of the course bundle", () => {
  it("keeps the icons the rest of the bundle names and cuts every other", () => {
    const pruned = pruneIconCatalogs({ "catalog.js": catalogChunk(generated), "app.js": 'show("icon-3");show(`icon-7`);const x=\'icon-149\';' });
    expect(names(pruned["catalog.js"]!)).toEqual(["icon-3", "icon-7", "icon-149"]);
  });

  it("keeps every icon a leading part assembled at run time begins, in both spellings", () => {
    const grouped = Object.fromEntries(Object.entries(generated).map(([name, svg], index) => [`${index % 3 === 0 ? "wide" : index % 3 === 1 ? "tall" : "flat"}-${index}`, svg]));
    const pruned = pruneIconCatalogs({ "catalog.js": catalogChunk(grouped), "a.js": 'name("wide-"+side);', "b.js": "name(`tall-${side}`);" });
    const kept = names(pruned["catalog.js"]!);
    expect(kept.length).toBe(Object.keys(grouped).filter((name) => !name.startsWith("flat-")).length);
    expect(kept.some((name) => name.startsWith("flat-"))).toBe(false);
  });

  it("does not take a list of every valid name for use, nor a chunk with a handful of vectors for a catalog", () => {
    const list = `const valid=[${Object.keys(generated).map((name) => JSON.stringify(name)).join(",")}];`;
    const small = Object.fromEntries(Object.entries(generated).slice(0, ICON_CATALOG_MINIMUM_ENTRIES - 1));
    const pruned = pruneIconCatalogs({ "catalog.js": catalogChunk(generated, list), "small.js": catalogChunk(small) });
    expect(names(pruned["catalog.js"]!)).toEqual([]);
    expect(pruned["small.js"]).toBeUndefined();
    expect(mentionedIconNames({ "catalog.js": list }).names.size).toBe(0);
  });

  it("leaves code that still parses and the other statements of the chunk untouched", () => {
    const tail = 'export function find(name){return catalog[name]}use("icon-5");';
    const pruned = pruneIconCatalogs({ "catalog.js": catalogChunk(generated, tail) })["catalog.js"]!;
    expect(() => transformSync(pruned, { format: "esm", loader: "js" })).not.toThrow();
    expect(pruned.endsWith(tail)).toBe(true);
    expect(names(pruned)).toEqual(["icon-5"]);
    expect(Function("use", `${pruned.replace("export function", "function")};return catalog`)(() => undefined)["icon-5"]).toContain("<svg");
  });

  it("cuts the real generated catalog down to the icons that are named, keeping each byte of them", () => {
    const real = { "catalog.js": catalogChunk(ICONS), "app.js": 'icon("home");icon("chevron-down");icon("x");' };
    const pruned = pruneIconCatalogs(real)["catalog.js"]!;
    expect(names(pruned).sort()).toEqual(["chevron-down", "home", "x"]);
    const kept = Function(`${pruned};return catalog`)() as Record<string, string>;
    for (const name of Object.keys(kept)) expect(kept[name]).toBe((ICONS as Record<string, string>)[name]);
    expect(pruned.length).toBeLessThan(real["catalog.js"].length / 20);
  });

  it("cuts the real shortcode table down to the shortcodes the rest of the bundle quotes or writes as a token", () => {
    const table = `const table={${Object.entries(SHORTCODE_EMOJI).map(([name, emoji]) => `${identifier.test(name) ? name : JSON.stringify(name)}:${JSON.stringify(emoji)}`).join(",")}};`;
    expect(Object.keys(SHORTCODE_EMOJI).length).toBeGreaterThan(SHORTCODE_TABLE_MINIMUM_ENTRIES);
    const pruned = pruneShortcodeTables({ "table.js": table, "app.js": 'use("anchor");use("Hello :zany_face: and :+1:");' })["table.js"]!;
    const kept = Function(`${pruned};return table`)() as Record<string, string>;
    expect(Object.keys(kept).sort()).toEqual(["+1", "anchor", "zany_face"]);
    for (const name of Object.keys(kept)) expect(kept[name]).toBe((SHORTCODE_EMOJI as Record<string, string>)[name]);
    expect(pruneShortcodeTables({ "small.js": "const t={a:\"😀\"};" })["small.js"]).toBeUndefined();
  });
});
