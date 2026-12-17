/** 🧪 Type-check exact staged sources through a read-only compiler overlay. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";

const root = process.cwd();
const require = createRequire(resolve(root, "package.json"));
const ts = require("typescript");
const input = JSON.parse(readFileSync(0, "utf8"));
const config = resolve(root, input.config);
const configSource = ts.readConfigFile(config, ts.sys.readFile);
if (configSource.error) throw Error(ts.flattenDiagnosticMessageText(configSource.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(configSource.config, ts.sys, dirname(config), {}, config);
const options = { ...parsed.options, noEmit: true, incremental: false, tsBuildInfoFile: undefined };
const canonical = path => resolve(path).normalize("NFC");
const overlay = new Map(Object.entries(input.overlay).map(([path, text]) => [canonical(path), text]));
const target = new Set(input.roots.map(canonical));
const host = ts.createCompilerHost(options);
const read = host.readFile.bind(host);
const exists = host.fileExists.bind(host);
const actual = host.getSourceFile.bind(host);
host.readFile = path => overlay.get(canonical(path)) ?? read(path);
host.fileExists = path => overlay.has(canonical(path)) || exists(path);
host.getSourceFile = (path, version, onError, create) => {
  const text = overlay.get(canonical(path));
  return text === undefined ? actual(path, version, onError, create) : ts.createSourceFile(path, text, version, true);
};
const program = ts.createProgram([...target, ...input.context.map(canonical)], options, host);
const seen = new Set(program.getSourceFiles().map(source => canonical(source.fileName)));
if ([...target].some(path => !seen.has(path))) throw Error("missing staged root");
const output = [];
const format = diagnostic => ({
  file: diagnostic.file?.fileName,
  code: diagnostic.code,
  line: diagnostic.file && diagnostic.start !== undefined ? diagnostic.file.getLineAndCharacterOfPosition(diagnostic.start).line + 1 : undefined,
  message: ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n"),
});
for (const diagnostic of program.getOptionsDiagnostics()) output.push(format(diagnostic));
for (const source of program.getSourceFiles()) {
  if (target.has(canonical(source.fileName))) {
    for (const diagnostic of [...program.getSyntacticDiagnostics(source), ...program.getSemanticDiagnostics(source)]) output.push(format(diagnostic));
  }
}
process.stdout.write(JSON.stringify({ fileCount: seen.size, targetCount: target.size, diagnostics: output }));
