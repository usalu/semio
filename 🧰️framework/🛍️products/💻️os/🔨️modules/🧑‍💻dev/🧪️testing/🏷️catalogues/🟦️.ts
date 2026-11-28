/** 🏷️ The product text catalogues journeys read labels from: the shell's UI bundle, plugin terminology tables, plugin example modules and JSON catalogues, each read as-is from the repository, so a label renamed in its catalogue is the label every journey expects in every language.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts */
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { uiChromeTranslationBundles } from "@semio-tech/ui-react/i18n";
import { validateJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type { LabelCataloguesV1, LabelLanguageV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 📐️ The closed policy of catalogue sources. */
export const LABEL_CATALOGUE_POLICY_V1 = schema.definitions.Policy.const;
/** 📚️ One product text source. */
export type LabelCatalogueSourceV1 = Readonly<{ kind: "ui-chrome" } | { kind: "rust-terminology"; file: string } | { kind: "rust-examples"; directory: string } | { kind: "json-files"; directory: string }>;
/** 🗂️ An app's named catalogue sources. */
export type LabelCatalogueSourcesV1 = Readonly<Record<string, LabelCatalogueSourceV1>>;

const quoted = String.raw`"((?:[^"\\]|\\.)*)"`;
const unquote = (text: string): string => JSON.parse(`"${text}"`) as string;
const read = (path: string): string => { if (statSync(path).size > LABEL_CATALOGUE_POLICY_V1.maximumBytes) throw Error(`Label catalogue exceeds its bound: ${path}`); return readFileSync(path, "utf8"); };
const record = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === "object" && !Array.isArray(value);

/** 📜️ Reads a plugin terminology table into `{<key>: {native: {en, de}, reuse: {en, de}}}`; a table without rows is refused. */
export function readRustTerminologyV1(text: string): Readonly<Record<string, unknown>> {
  const rows = [...text.matchAll(new RegExp(String.raw`^\s*([a-z][a-z0-9_]*):\s*native_en\s+${quoted},\s*native_de\s+${quoted},\s*reuse_en\s+${quoted},\s*reuse_de\s+${quoted};`, "gmu"))];
  if (rows.length === 0) throw Error("Terminology table has no rows");
  return Object.freeze(Object.fromEntries(rows.map(row => [row[1]!, { native: { en: unquote(row[2]!), de: unquote(row[3]!) }, reuse: { en: unquote(row[4]!), de: unquote(row[5]!) } }])));
}

/** 📚️ Reads one example module into its id and bilingual label, or `undefined` when the folder holds no example. */
export function readRustExampleV1(text: string): Readonly<{ id: string; label: Readonly<{ native: Readonly<Record<LabelLanguageV1, string>> }> }> | undefined {
  const id = new RegExp(String.raw`pub const ID: &str = ${quoted};`, "u").exec(text), label = new RegExp(String.raw`fn label\(\) -> LocalizedLabel \{\s*LocalizedLabel::native\(${quoted},\s*${quoted}\)`, "u").exec(text);
  return id && label ? Object.freeze({ id: unquote(id[1]!), label: { native: { en: unquote(label[1]!), de: unquote(label[2]!) } } }) : undefined;
}

function merge(into: Record<string, unknown>, value: unknown): void {
  if (!record(value)) throw Error("JSON catalogue documents must be objects");
  for (const [key, item] of Object.entries(value)) {
    const prior = into[key];
    into[key] = Array.isArray(prior) && Array.isArray(item) ? [...prior, ...item] : record(prior) && record(item) ? (merge(prior, item), prior) : Array.isArray(item) && prior === undefined ? [...item] : item;
  }
}

function load(workspace: string, source: LabelCatalogueSourceV1): (language: LabelLanguageV1) => unknown {
  if (source.kind === "ui-chrome") return language => uiChromeTranslationBundles[language].translation;
  if (source.kind === "rust-terminology") { const tree = readRustTerminologyV1(read(join(workspace, source.file))); return () => tree; }
  const directory = join(workspace, source.directory);
  if (source.kind === "rust-examples") {
    const examples = readdirSync(directory, { withFileTypes: true }).filter(entry => entry.isDirectory() && existsSync(join(directory, entry.name, LABEL_CATALOGUE_POLICY_V1.exampleModule))).map(entry => readRustExampleV1(read(join(directory, entry.name, LABEL_CATALOGUE_POLICY_V1.exampleModule)))).filter(row => row !== undefined).sort((a, b) => a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
    if (examples.length === 0) throw Error(`Examples folder declares no example: ${source.directory}`);
    const tree = Object.freeze({ examples }); return () => tree;
  }
  const tree: Record<string, unknown> = {};
  for (const name of readdirSync(directory).filter(name => name.endsWith(".json")).sort()) merge(tree, JSON.parse(read(join(directory, name))));
  return () => tree;
}

/** 📍️ Where the shell's UI bundle lives, the source of the `ui-chrome` catalogue. */
export const UI_CHROME_SOURCE_PATH_V1 = "🧰️framework/🔨️modules/🖱️ui/🌐️i18n";

/** 📍️ The repository path a catalogue is read from, so a change below it is a label change. */
export function labelCatalogueSourcePathV1(source: LabelCatalogueSourceV1): string {
  return source.kind === "ui-chrome" ? UI_CHROME_SOURCE_PATH_V1 : source.kind === "rust-terminology" ? source.file : source.directory;
}

/** 🏷️ The label catalogues of an app, validated against the schema and read once from `workspace`. */
export function productLabelCataloguesV1(workspace: string, sources: unknown): LabelCataloguesV1 {
  const errors = validateJsonSchemaSubset({ $ref: "#/definitions/Catalogues" }, sources, schema);
  if (errors.length > 0) throw Error(`Invalid label catalogue sources: ${String(errors[0]).slice(0, 300)}`);
  return Object.freeze(Object.fromEntries(Object.entries(sources as LabelCatalogueSourcesV1).map(([name, source]) => [name, load(workspace, source)])));
}
