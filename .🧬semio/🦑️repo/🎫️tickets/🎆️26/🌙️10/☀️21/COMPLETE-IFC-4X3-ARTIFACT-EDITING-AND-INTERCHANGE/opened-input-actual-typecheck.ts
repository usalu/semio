import { createRequire } from "node:module";
import { resolve } from "node:path";
const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
const root = resolve(import.meta.dirname, "../../../../../../..");
const base = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened");
const files = ["🟦️.ts", "🔒️adapter/🟦️.ts", "🧪️tests/🟦️.ts", "🧪️tests/🌐️browser.ts"].map(name => resolve(base, name));
const config = ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile);
if (config.error) throw Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root, undefined, resolve(root, "tsconfig.json"));
if (parsed.errors.length) throw Error(parsed.errors.map(d => ts.flattenDiagnosticMessageText(d.messageText, "\n")).join("\n"));
const program = ts.createProgram(files, parsed.options);
const selected = new Set(files);
const diagnostics = ts.getPreEmitDiagnostics(program).filter(d => d.file && selected.has(resolve(d.file.fileName)));
if (diagnostics.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics, { getCurrentDirectory: () => root, getCanonicalFileName: x => x, getNewLine: () => "\n" }));
  process.exitCode = 1;
} else console.log(JSON.stringify({ checked: files, loaded: program.getSourceFiles().length, errorsInSelectedFiles: 0, wholeProgramErrorsUnjudged: true }));
