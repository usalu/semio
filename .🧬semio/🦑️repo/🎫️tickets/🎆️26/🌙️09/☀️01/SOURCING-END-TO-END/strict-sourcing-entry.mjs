import ts from "typescript";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";

const [source, target] = process.argv.slice(2);
const program = ts.createProgram([resolve(source)], {
  module: ts.ModuleKind.ESNext,
  target: ts.ScriptTarget.ESNext,
  moduleResolution: ts.ModuleResolutionKind.Bundler,
  jsx: ts.JsxEmit.ReactJSX,
  strict: true,
  noEmit: true,
  allowImportingTsExtensions: true,
  resolveJsonModule: true,
  skipLibCheck: true,
  types: ["node", "vite/client"],
});
const diagnostics = ts.getPreEmitDiagnostics(program).map(diagnostic => ({
  file: diagnostic.file?.fileName,
  line: diagnostic.file && diagnostic.start !== undefined ? diagnostic.file.getLineAndCharacterOfPosition(diagnostic.start).line + 1 : undefined,
  code: diagnostic.code,
  message: ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n"),
}));
await mkdir(dirname(target), { recursive: true });
await writeFile(target, JSON.stringify(diagnostics, null, 2) + "\n");
console.log({ sources: program.getSourceFiles().length, errors: diagnostics.length });
process.exitCode = Number(diagnostics.length > 0);
