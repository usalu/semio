const ts = require("typescript");
const path = require("node:path");

const [config, ...roots] = process.argv.slice(2).map(file => path.resolve(file));
const read = ts.readConfigFile(config, ts.sys.readFile);
if (read.error) throw new Error(ts.flattenDiagnosticMessageText(read.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(read.config, ts.sys, path.dirname(config), { noEmit: true }, config);
const program = ts.createProgram([...roots, ...parsed.fileNames.filter(file => file.endsWith(".d.ts"))], parsed.options);
const diagnostics = roots.flatMap(root => {
  const file = program.getSourceFile(root);
  if (!file) throw new Error(`Source not found: ${root}`);
  return [...program.getSyntacticDiagnostics(file), ...program.getSemanticDiagnostics(file)];
});
if (diagnostics.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics, {
    getCanonicalFileName: file => file,
    getCurrentDirectory: process.cwd,
    getNewLine: () => "\n",
  }));
  process.exitCode = 1;
}
console.log(`Checked ${roots.length} sources with ${diagnostics.length} errors`);
