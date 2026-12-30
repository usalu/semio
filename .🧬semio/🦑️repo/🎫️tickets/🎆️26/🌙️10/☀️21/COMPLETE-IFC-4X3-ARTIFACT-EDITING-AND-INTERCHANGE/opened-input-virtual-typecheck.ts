import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
const root = resolve(import.meta.dirname, "../../../../../../..");
const base = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened");
const adapter = resolve(base, "🔒️adapter/🟦️.ts"), contract = resolve(base, "🟦️.ts"), mock = resolve(base, "🧪️tests/🟦️.ts");
const replace = (source: string, before: string, after: string, count = 1) => {
  if (source.split(before).length !== count + 1) throw Error("Virtual preimage differs");
  return source.replaceAll(before, after);
};
let owner = readFileSync(adapter, "utf8");
const anchor = '    async click(selector) { check(); await (await one(selector)).click({ timeout: policy.selectorTimeoutMs }); check(); },';
owner = replace(owner, anchor, `    async fill(selector, value) { check(); if (value.length > policy.maxValueChars) throw Error("Input exceeds its bound"); await (await one(selector)).fill(value, { timeout: policy.selectorTimeoutMs }); check(); },
    async inputValue(selector) { check(); const value = await (await one(selector)).inputValue({ timeout: policy.selectorTimeoutMs }); if (value.length > policy.maxValueChars) throw Error("Input exceeds its bound"); check(); return value; },
    async blur(selector) { check(); await (await one(selector)).blur({ timeout: policy.selectorTimeoutMs }); check(); },
` + anchor);
const registration = '    click: selector => track(() => operations.click(selector)),';
owner = replace(owner, registration, `    fill: (selector, value) => track(() => operations.fill(selector, value)),
    inputValue: selector => track(() => operations.inputValue(selector)),
    blur: selector => track(() => operations.blur(selector)),
` + registration);
const declaration = "  click(selector: string): Promise<void>;";
const api = replace(readFileSync(contract, "utf8"), declaration, `  fill(selector: string, value: string): Promise<void>;
  inputValue(selector: string): Promise<string>;
  blur(selector: string): Promise<void>;
` + declaration);
const stub = "click: async () => {}, press: async () => {}, chooseFiles: async () => {}";
const mocks = replace(readFileSync(mock, "utf8"), stub, "fill: async () => {}, inputValue: async () => '', blur: async () => {}, " + stub, 2);
const updates = new Map([[adapter, owner], [contract, api], [mock, mocks]]);
const config = ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile);
if (config.error) throw Error(ts.flattenDiagnosticMessageText(config.error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root, undefined, resolve(root, "tsconfig.json"));
if (parsed.errors.length) throw Error(parsed.errors.map(d => ts.flattenDiagnosticMessageText(d.messageText, "\n")).join("\n"));
const host = ts.createCompilerHost(parsed.options);
const load = host.getSourceFile.bind(host), read = host.readFile.bind(host), exists = host.fileExists.bind(host);
let loaded = 0;
host.fileExists = name => updates.has(resolve(name)) || exists(name);
host.readFile = name => updates.get(resolve(name)) ?? read(name);
host.getSourceFile = (name, language, onError, fresh) => {
  if (++loaded > 200) throw Error("Virtual typecheck stopped at 200 source files");
  const source = updates.get(resolve(name));
  return source === undefined ? load(name, language, onError, fresh) : ts.createSourceFile(name, source, language, true);
};
const program = ts.createProgram([...updates.keys()], parsed.options, host);
const diagnostics = ts.getPreEmitDiagnostics(program).filter(d => d.file && updates.has(resolve(d.file.fileName)));
if (diagnostics.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics, { getCurrentDirectory: () => root, getCanonicalFileName: x => x, getNewLine: () => "\n" }));
  process.exitCode = 1;
} else console.log(JSON.stringify({ checked: [...updates.keys()], loaded, errorsInPostimages: 0, wholeProgramErrorsUnjudged: true }));
