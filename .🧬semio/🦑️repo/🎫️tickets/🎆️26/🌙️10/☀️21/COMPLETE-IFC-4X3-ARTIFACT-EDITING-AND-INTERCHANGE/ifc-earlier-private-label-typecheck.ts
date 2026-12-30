import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { core, proto, updates } from "./ifc-earlier-private-label-shadow.ts";

const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
const options = { target: ts.ScriptTarget.ES2024, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true, skipLibCheck: true, strict: true, noEmit: true };
const host = ts.createCompilerHost(options), read = host.getSourceFile.bind(host), exists = host.fileExists.bind(host);
host.fileExists = name => resolve(name) === core || exists(name);
host.getSourceFile = (name, language, onError, createNew) => { const contents = updates.get(resolve(name)); return contents === undefined ? read(name, language, onError, createNew) : ts.createSourceFile(name, contents, language, true); };
const entries = [resolve(proto, "edition-worker.ts"), resolve(proto, "draft-replay.ts"), core];
const errors = ts.getPreEmitDiagnostics(ts.createProgram(entries, options, host));
assert.equal(errors.length, 0, ts.formatDiagnosticsWithColorAndContext(errors, { getCurrentDirectory: process.cwd, getCanonicalFileName: name => name, getNewLine: () => "\n" }));
console.log("strict worker shadow typecheck passed");
