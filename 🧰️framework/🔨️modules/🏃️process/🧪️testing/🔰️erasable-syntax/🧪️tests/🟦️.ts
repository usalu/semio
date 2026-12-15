import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";

/** 🔰️ Counts the compiler's own `erasableSyntaxOnly` diagnostics (TS1294) of one source text, with no files on disk. */
const erasableDiagnostics = (source: string): number => {
  const name = "/erasable/case.ts";
  const options: ts.CompilerOptions = { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext, noLib: true, noResolve: true, types: [], skipLibCheck: true, erasableSyntaxOnly: true, noEmit: true };
  const host = ts.createCompilerHost(options);
  const read = host.getSourceFile.bind(host);
  host.getSourceFile = (file, languageVersion) => file === name ? ts.createSourceFile(file, source, languageVersion, true) : read(file, languageVersion);
  host.fileExists = (file) => file === name;
  const program = ts.createProgram([name], options, host);
  return [...program.getSyntacticDiagnostics(),...program.getSemanticDiagnostics()].filter((diagnostic) => diagnostic.code === 1294).length;
};

test("The shared tsconfig enforces erasable syntax so Node strip-only TypeScript can run every module", () => {
  const fixture = JSON.parse(readFileSync(resolve(import.meta.dir, "🧫️fixtures/🔣️.json"), "utf8"));
  const root = resolve(import.meta.dir, "../../../../../..", fixture.policy.config);
  const read = ts.readConfigFile(root, ts.sys.readFile);
  expect(read.error).toBeUndefined();
  expect(read.config.compilerOptions[fixture.policy.option]).toBe(fixture.policy.value);
  for (const item of fixture.cases) expect({ name: item.name, diagnostics: erasableDiagnostics(item.source) }).toEqual({ name: item.name, diagnostics: item.diagnostics });
});
