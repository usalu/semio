/** 🫥️ Checks the snapshot fixture reader lookup with the real TypeScript compiler. */
import ts from "typescript";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const path = resolve(process.argv[2]!);
const fixturePath = join(dirname(path), "🔣️.json");
const test = readFileSync(path, "utf8");
const readers = test.indexOf("    const readers:");
const start = readers < 0 ? test.indexOf("    const memory=") : readers;
const end = test.indexOf("    const believed=", start);
if (start < 0 || end < 0) throw new Error("Missing membership reader lookup");
const text = `import fixture from ${JSON.stringify(fixturePath)};
declare const scenario: (typeof fixture.scenarios)[number];
${test.slice(start,end)}`;

const virtual = join(import.meta.dir, "🗑️generated", "snapshot-membership-readers.ts");
const options: ts.CompilerOptions = {
  module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, target: ts.ScriptTarget.ES2022,
  resolveJsonModule: true, strict: true, noEmit: true, types: [], skipLibCheck: true,
};
const host = ts.createCompilerHost(options);
const source = host.getSourceFile.bind(host);
host.getSourceFile = (name, ...args) => name === virtual ? ts.createSourceFile(name, text, ts.ScriptTarget.ES2022) : source(name, ...args);
const diagnostics = ts.getPreEmitDiagnostics(ts.createProgram([virtual], options, host));
for (const diagnostic of diagnostics) console.error(`TS${diagnostic.code} ${ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n")}`);
process.exitCode = diagnostics.length ? 1 : 0;
