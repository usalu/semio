// 🧪 Captures actual baseline diagnostics from the custody fixture's TypeScript unit.
import ts from "typescript";
import { resolve } from "node:path";
import { path, fix } from "./SELECTED-MEDIA-CUSTODY-TYPE.mjs";
const root = process.cwd(), file = resolve(path);
const config = ts.readConfigFile(resolve("tsconfig.json"), ts.sys.readFile);
if (config.error) throw Error(ts.flattenDiagnosticMessageText(config.error.messageText, " "));
const options = ts.convertCompilerOptionsFromJson(config.config.compilerOptions, root);
if (options.errors.length) throw Error("invalid compiler options");
const host = ts.createCompilerHost(options.options);
if (process.argv.includes("--fixed")) {
  const original = host.getSourceFile.bind(host);
  host.getSourceFile = (name, version, onError, force) => {
    const source = original(name, version, onError, force);
    return source && resolve(name) === file ? ts.createSourceFile(name, fix(source.text, 26), version, true) : source;
  };
}
const program = ts.createProgram([file], options.options, host);
const faults = ts.getPreEmitDiagnostics(program).filter(d => d.file && resolve(d.file.fileName) === file).map(d => ({ code: d.code, line: d.file.getLineAndCharacterOfPosition(d.start ?? 0).line + 1, message: ts.flattenDiagnosticMessageText(d.messageText, " ") }));
console.log(JSON.stringify(faults, null, 2));
