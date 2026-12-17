/** 🎨️ Law: the manifest `IconName` union, kept as a literal in the projection rows, names exactly the icons of the one catalogue (the icon folders of the assets module), so a command can never carry an icon the schema refuses.
 * @see ../../🎟️rows-h-t/🦀️.rs
 * @see ../../../../🖼️assets/🔣️icons/🏗️builder/📽️projection/🟦️.ts */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { readCatalogSources } from "../../../../🖼️assets/🔣️icons/🏗️builder/📽️projection/🟦️.ts";

const rows = join(import.meta.dir, "../../🎟️rows-h-t/🦀️.rs");
const icons = join(import.meta.dir, "../../../../🖼️assets/🔣️icons");

export function iconNameLiteral(source: string): readonly string[] {
  const match = /export type IconName = ([^;]*);/u.exec(source);
  if (match === null) throw new Error("the IconName literal of the projection rows is missing");
  return [...match[1]!.matchAll(/"([^"]+)"/gu)].map((row) => row[1]!);
}

export function iconNameDrift(literal: readonly string[], catalogue: readonly string[]): { readonly missing: readonly string[]; readonly surplus: readonly string[] } {
  const named = new Set(literal), known = new Set(catalogue);
  return { missing: catalogue.filter((name) => !named.has(name)).sort(), surplus: literal.filter((name) => !known.has(name)).sort() };
}

const catalogue = readCatalogSources(icons).map((row) => row.id);

test("the manifest IconName literal names exactly the icons of the catalogue", () => {
  expect(catalogue.length).toBeGreaterThan(0);
  expect(iconNameDrift(iconNameLiteral(readFileSync(rows, "utf8")), catalogue)).toEqual({ missing: [], surplus: [] });
});

test("the law names a missing and a surplus icon", () => {
  const literal = iconNameLiteral(readFileSync(rows, "utf8")).filter((name) => name !== "anchor").concat("not-an-icon");
  expect(iconNameDrift(literal, catalogue)).toEqual({ missing: ["anchor"], surplus: ["not-an-icon"] });
});
