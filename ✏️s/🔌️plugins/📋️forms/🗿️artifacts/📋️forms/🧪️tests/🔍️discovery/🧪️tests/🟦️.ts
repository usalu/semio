/** 🧪️ Forms suite discovery agrees with its neutral fixture and with the TypeScript compiler's own parser, and the live artifact has no forgotten suite. */
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import ts from "typescript";
import { discoverFormsCaseOwners, discoverFormsCrates, discoverFormsFunctions, discoverFormsSuites } from "../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

const write = (root: string, files: Readonly<Record<string, string>>): void => {
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
};
const scratch = (run: (root: string) => void): void => {
  const root = mkdtempSync(join(tmpdir(), "forms-discovery-"));
  try {
    write(root, fixture.files);
    run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
};
const registersTests = (path: string): boolean => {
  const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest);
  return source.statements.some((row) => ts.isImportDeclaration(row) && row.importClause?.namedBindings !== undefined && ts.isNamedImports(row.importClause.namedBindings) && row.importClause.namedBindings.elements.some((binding) => ["test", "it", "describe"].includes(binding.name.text)));
};

test("finds every registering suite and crate of the fixture tree", () =>
  scratch((root) => {
    expect(() => discoverFormsSuites(root)).toThrow(fixture.forgotten.join(", "));
    for (const row of fixture.forgotten) rmSync(join(root, row.split("#")[0]!));
    expect(discoverFormsSuites(root)).toEqual(fixture.suites);
    expect(discoverFormsFunctions(root)).toEqual(fixture.functions.filter((row) => !fixture.forgotten.some((path) => path.startsWith(row.path))));
    expect(discoverFormsCrates(root)).toEqual(fixture.crates);
    expect(discoverFormsCaseOwners(root)).toEqual(fixture.owners);
    write(root, fixture.unlisted);
    expect(() => discoverFormsCrates(root)).toThrow("three");
  }));

test("every live Forms suite is found and registers tests by the compiler's account", () => {
  const artifact = resolve(import.meta.dir, "../../.."), suites = discoverFormsSuites(artifact);
  expect(suites.length).toBeGreaterThan(0);
  expect(suites.filter((path) => !registersTests(join(artifact, path)))).toEqual([]);
  expect(discoverFormsCrates(artifact).length).toBeGreaterThan(0);
  const workspace = resolve(artifact, "../../../../.."), declared = JSON.parse(readFileSync(join(artifact, "📦️packages/🦀️rust/📋️project.json"), "utf8")).targets["test-cases"].metadata.semio.testCaseOwners;
  expect(declared).toEqual(discoverFormsCaseOwners(artifact).map((owner) => relative(workspace, join(artifact, owner))));
});
