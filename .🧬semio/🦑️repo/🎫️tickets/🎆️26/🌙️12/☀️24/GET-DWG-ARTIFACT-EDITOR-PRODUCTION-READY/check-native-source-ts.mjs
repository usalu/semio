import ts from "typescript";
const [host, ...narrow] = process.argv.slice(2);
const options = { noEmit: true, strict: true, skipLibCheck: true, resolveJsonModule: true, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, target: ts.ScriptTarget.ESNext, jsx: ts.JsxEmit.ReactJSX, types: ["node", "bun"], allowImportingTsExtensions: true };
const sources = ts.createProgram(narrow, options);
const hostSyntax = ts.createSourceFile(host, ts.sys.readFile(host), ts.ScriptTarget.ESNext, true, ts.ScriptKind.TSX);
const diagnostics = [...ts.getPreEmitDiagnostics(sources), ...hostSyntax.parseDiagnostics];
if (diagnostics.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics, { getCanonicalFileName: path => path, getCurrentDirectory: ts.sys.getCurrentDirectory, getNewLine: () => "\n" }));
  process.exitCode = 1;
} else {
  console.log("Strict TypeScript passed for " + narrow.length + " focused sources; the ShellHost scope parsed.");
}
