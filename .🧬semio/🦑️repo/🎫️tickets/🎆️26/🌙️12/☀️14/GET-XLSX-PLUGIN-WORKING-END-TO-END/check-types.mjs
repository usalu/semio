import ts from "typescript";
import { dirname, resolve } from "node:path";

const configPath = resolve("tsconfig.json");
const read = ts.readConfigFile(configPath, ts.sys.readFile);
if (read.error) throw Error(ts.flattenDiagnosticMessageText(read.error.messageText, "\n"));
const files = process.argv.slice(2).map(file => resolve(file));
const parsed = ts.parseJsonConfigFileContent({
  ...read.config,
  files,
  include: [],
}, ts.sys, dirname(configPath));
const program = ts.createProgram(parsed.fileNames, parsed.options);
const selected = new Set(files);
const diagnostics = [...parsed.errors, ...program.getOptionsDiagnostics()];
for (const source of program.getSourceFiles()) {
  if (!selected.has(source.fileName)) continue;
  selected.delete(source.fileName);
  diagnostics.push(...program.getSyntacticDiagnostics(source), ...program.getSemanticDiagnostics(source));
}
if (selected.size) throw Error("Source files not checked: " + [...selected].join(", "));
if (diagnostics.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics, {
    getCanonicalFileName: filename => filename,
    getCurrentDirectory: ts.sys.getCurrentDirectory,
    getNewLine: () => ts.sys.newLine,
  }));
  process.exitCode = 1;
} else {
  console.log(`Type-checked ${files.length} files.`);
}
