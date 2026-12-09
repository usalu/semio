/** 🧬️ Every norm artifact schema, mutation aggregate and SQLite projection compiles with its actual TypeScript dependency closure. */
import { expect, test } from "bun:test";
import { existsSync, readdirSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import ts from "typescript";
import vectors from "../🧫️fixtures/🧬️schema-typecheck/🔣️.json" with { type: "json" };

const artifacts = join(import.meta.dir, "../../🗿️artifacts");
const owners = readdirSync(artifacts, { withFileTypes: true }).filter(row => row.isDirectory() && existsSync(join(artifacts, row.name, "🏅️standards")));
const roots = owners.flatMap(row => {
  const root = join(artifacts, row.name, "🏅️standards/🔖️1/🪆️subsets/✳️any");
  return [...vectors.facets.map(facet => join(root, "🧬️schema", facet, "🟦️.ts")), ...vectors.sourceFacets.map(facet => join(root, facet))];
});
const program = ts.createProgram(roots, { noEmit: true, strict: true, skipLibCheck: true, resolveJsonModule: true, esModuleInterop: true, allowImportingTsExtensions: true, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, target: ts.ScriptTarget.ESNext, types: ["bun"] });

const cohorts = new Map(owners.map(owner => [owner.name, [] as ts.SourceFile[]]));
const shared: ts.SourceFile[] = [];
for (const source of program.getSourceFiles()) {
  const owner = relative(artifacts, resolve(source.fileName)).split(sep)[0]!;
  (cohorts.get(owner) ?? shared).push(source);
}

function assertDiagnostics(rows: readonly ts.Diagnostic[]): void {
  expect(rows.map(row => `${row.file?.fileName ?? "compiler"}: ${ts.flattenDiagnosticMessageText(row.messageText, "\n")}`)).toEqual(vectors.expectedDiagnostics);
}

test("all norm schema and SQLite roots enter the compiler", () => {
  expect(owners.map(owner => owner.name).sort()).toEqual([...vectors.expectedArtifacts].sort());
  expect(roots).toHaveLength(vectors.expectedRoots);
  assertDiagnostics([...program.getConfigFileParsingDiagnostics(), ...program.getOptionsDiagnostics(), ...program.getGlobalDiagnostics()]);
}, 120000);

for (const [owner, sources] of [...cohorts, ["shared dependencies", shared] as const]) {
  test(`${owner} has zero syntax and semantic diagnostics`, () => {
    expect(sources.length).toBeGreaterThan(0);
    for (const source of sources) assertDiagnostics([...program.getSyntacticDiagnostics(source), ...program.getSemanticDiagnostics(source)]);
  }, 120000);
}
