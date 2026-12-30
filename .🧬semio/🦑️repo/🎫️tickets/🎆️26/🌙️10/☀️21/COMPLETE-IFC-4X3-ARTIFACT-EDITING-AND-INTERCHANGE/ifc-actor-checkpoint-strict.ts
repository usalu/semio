import { createRequire } from "node:module";
import { resolve } from "node:path";
const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
const root = resolve(import.meta.dirname, "../../../../../../..");
const config = ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile);
if (config.error) throw Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root, undefined, resolve(root, "tsconfig.json"));
if (parsed.errors.length) throw Error(parsed.errors.map(row => ts.flattenDiagnosticMessageText(row.messageText, "\n")).join("\n"));
const entries = ["ifc-actor-checkpoint-observation.ts", "ifc-checkpoint-binding.ts"].map(name => resolve(import.meta.dirname, name));
const host = ts.createCompilerHost(parsed.options), load = host.getSourceFile.bind(host);
let loaded = 0;
host.getSourceFile = (name, language, onError, fresh) => {
  if (++loaded > 160) throw Error("Checkpoint strict check stopped at 160 source files");
  return load(name, language, onError, fresh);
};
const program = ts.createProgram(entries, parsed.options, host);
const diagnostics = ts.getPreEmitDiagnostics(program);
if (diagnostics.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics, { getCurrentDirectory: () => root, getCanonicalFileName: x => x, getNewLine: () => "\n" }));
  process.exitCode = 1;
} else console.log(JSON.stringify({ strict: true, entries, loaded, diagnostics: 0 }));
