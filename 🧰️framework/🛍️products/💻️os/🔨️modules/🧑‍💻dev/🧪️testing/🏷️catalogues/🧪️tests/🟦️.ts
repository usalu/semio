/** 🏷️ Law: every migrated journey reads its labels from the product's own catalogues — the readers agree with an independent Python parse of the real Rust tables, every reference resolves in English and German to exactly the label the journey used to spell, no journey spells a label any more, and renaming a label in its catalogue renames it for the journeys in both languages. Ajv admits exactly the catalogue sources the in-repo validator admits. */
import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { resolveLabelPairV1, type LabelCataloguesV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import vectors from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { productLabelCataloguesV1, readRustExampleV1, readRustTerminologyV1 } from "../🟦️.ts";

const workspace = findWorkspaceRoot(), here = dirname(fileURLToPath(import.meta.url));
const journey = (row: (typeof vectors.journeys)[number]) => JSON.parse(readFileSync(join(workspace, row.file), "utf8")) as Record<string, unknown>;
const cataloguesOf = (row: (typeof vectors.journeys)[number]): LabelCataloguesV1 => productLabelCataloguesV1(workspace, "cataloguesAt" in row ? journey(row)[row.cataloguesAt as string] : row.catalogues);
const referencesOf = (row: (typeof vectors.journeys)[number]): string[] => row.references === "labels" ? Object.values(journey(row).labels as Record<string, string>) : (journey(row).steps as { labelKeys?: string[] }[]).flatMap(step => step.labelKeys ?? []);

describe("product label catalogues", () => {
  test("the Rust readers agree with the Python oracle on the real tables", () => {
    const oracle = spawnSync("python3", ["-I", join(here, "🐍️.py"), workspace], { encoding: "utf8", maxBuffer: 1 << 26 });
    expect(oracle.status, oracle.stderr).toBe(0);
    const expected = JSON.parse(oracle.stdout) as { terminology: unknown; examples: unknown[] };
    expect(readRustTerminologyV1(readFileSync(join(workspace, vectors.oracle.terminology), "utf8"))).toEqual(expected.terminology as never);
    const directory = join(workspace, vectors.oracle.examples), ours = readdirSync(directory).flatMap(name => { try { const row = readRustExampleV1(readFileSync(join(directory, name, "🦀️.rs"), "utf8")); return row ? [row] : []; } catch { return []; } }).sort((a, b) => a.id < b.id ? -1 : 1);
    expect(ours).toEqual(expected.examples as never);
  });
  test("catalogue sources are admitted alike by Ajv and the in-repo validator", () => {
    const ajv = new Ajv2020({ strict: false }).compile(schema);
    for (const [value, admitted] of [[{ ui: { kind: "ui-chrome" } }, true], [{ g: { kind: "rust-terminology", file: "a/b.rs" } }, true], [{ g: { kind: "rust-terminology" } }, false], [{ G: { kind: "ui-chrome" } }, false], [{ g: { kind: "json-files", directory: "../x" } }, false], [{ g: { kind: "css" } }, false], [{}, false]] as const) {
      expect([value, ajv(value)]).toEqual([value, admitted]);
      expect([value, (() => { try { productLabelCataloguesV1(workspace, value); return true; } catch (error) { return !String(error).includes("Invalid label catalogue sources"); } })()]).toEqual([value, admitted]);
    }
  });
  for (const row of vectors.journeys) test(`${row.file.split("/").at(-2)} spells no label and resolves every reference to its former label`, () => {
    const document = journey(row), catalogues = cataloguesOf(row), references = referencesOf(row);
    for (const key of row.forbidden) expect(JSON.stringify(document)).not.toContain(`"${key}":`);
    expect(references.sort()).toEqual(Object.keys(row.expected).sort());
    for (const reference of references) expect([reference, resolveLabelPairV1(catalogues, reference)] as unknown[]).toEqual([reference, (row.expected as Record<string, unknown>)[reference]]);
  });
  for (const rename of vectors.renames) test(`a ${rename.kind} rename reaches the journeys in both languages`, () => {
    const row = vectors.journeys[0]!, catalogues = { ...cataloguesOf(row) } as Record<string, LabelCataloguesV1[string]>, sources = journey(row).catalogues as Record<string, { file?: string; directory?: string }>;
    const before = resolveLabelPairV1(catalogues, rename.reference), source = sources[rename.catalogue]!;
    if (rename.kind === "rust-terminology") { const text = readFileSync(join(workspace, source.file!), "utf8"); expect(text).toContain(rename.from); const tree = readRustTerminologyV1(text.replace(rename.from, rename.to)); catalogues[rename.catalogue] = () => tree; }
    else { const directory = join(workspace, source.directory!), examples = readdirSync(directory).flatMap(name => { try { const text = readFileSync(join(directory, name, "🦀️.rs"), "utf8"); const value = readRustExampleV1(text.replace(rename.from, rename.to)); return value ? [value] : []; } catch { return []; } }); catalogues[rename.catalogue] = () => ({ examples }); }
    expect(before).not.toEqual(rename.expected);
    expect(resolveLabelPairV1(catalogues, rename.reference)).toEqual(rename.expected);
    for (const other of Object.keys(row.expected).filter(reference => reference !== rename.reference)) expect(resolveLabelPairV1(catalogues, other)).toEqual((row.expected as Record<string, unknown>)[other] as never);
  });
});
