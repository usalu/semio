/** 🧪️ No default language: every built-in palette row, section and artifact port must speak every language. */

import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import outputs from "../../🔗️artifact-nodes/🚪️outputs/🔣️.json";
import translations from "../🌐️translations/🔣️.json";

const languages = ["en", "de"] as const;
const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
const catalogue = read("../🦀️.rs");
const palette = catalogue.slice(catalogue.indexOf("pub fn static_catalogue_sections"), catalogue.indexOf("pub fn flow_operator_catalogue_json"));
const ports = read("../../🔗️artifact-nodes/🔌️ports/🦀️.rs");
const builtin = translations as unknown as Record<string, { readonly name?: unknown; readonly summary?: unknown; readonly channels?: Record<string, unknown> }>;

/** 🔎️ Every translated text below `value`, with its path. */
function texts(value: unknown, path: string): [string, Record<string, unknown>][] {
  if (typeof value !== "object" || value === null) return [];
  if (languages.some((language) => language in value)) return [[path, value as Record<string, unknown>]];
  return Object.entries(value).flatMap(([key, inner]) => texts(inner, `${path}.${key}`));
}

describe("flow built-in translations", () => {
  it("carries every language in every text", () => {
    const found = [...texts(translations, "translations"), ...texts(outputs, "outputs")];
    expect(found.length).toBeGreaterThan(50);
    expect(found.filter(([, text]) => languages.some((language) => typeof text[language] !== "string" || text[language] === "")).map(([path]) => path)).toEqual([]);
  });

  it("names every static palette row and section", () => {
    const widgets = [...palette.matchAll(/CatalogueItem\s*\{\s*kind: "(\w+)"\.into\(\)/g)].map((match) => match[1]!).filter((kind) => kind !== "neuron" && kind !== "outputExport");
    const contract = [...palette.matchAll(/neuron_kind: Some\((\w+)_KIND\.into\(\)\)/g)].map((match) => match[1]!.toLowerCase());
    const sections = [...palette.matchAll(/CatalogueSection \{\s*id: "(\w+)"\.into\(\)/g)].map((match) => `section:${match[1]!}`);
    const keys = [...widgets, ...contract, ...sections, "section:artifact", "artifact.read", "artifact.create", "artifact.update"];
    expect(widgets.length + contract.length + sections.length).toBeGreaterThan(10);
    expect(keys.filter((key) => !builtin[key]?.name)).toEqual([]);
  });

  it("names every fixed port of the artifact operators", () => {
    const declared = [...ports.matchAll(/fixed\("([@\w]+)"/g)].map((match) => match[1]!);
    const translated = new Set(["artifact.read", "artifact.create", "artifact.update"].flatMap((operator) => Object.keys(builtin[operator]?.channels ?? {})));
    expect(declared.length).toBeGreaterThan(8);
    expect(declared.filter((port) => !translated.has(port))).toEqual([]);
  });
});
