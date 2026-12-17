/** 🔬 Checks the staged TypeScript sources through the actual compiler and live package resolver. */
import assert from "node:assert/strict";
import { dirname, join, resolve } from "node:path";
import ts from "typescript";

const ticket = import.meta.dir;
const stage = Bun.spawnSync(["repo", "tools", "exec", "--light", "python3", "--", join(ticket, "guard-draw-raster-composition.py"), "typescript", ...Bun.argv.slice(2)], { stderr: "inherit" });
assert.equal(stage.exitCode, 0, stage.stdout.toString().slice(-3000));
const prefix = "DRAW_STAGE_TYPESCRIPT=";
const data = stage.stdout.toString().split("\n").find(line => line.startsWith(prefix));
assert(data, "The staged compiler inputs were not returned");
const source = new Map(Object.entries(JSON.parse(data.slice(prefix.length)) as Record<string, string>).map(([file, text]) => [resolve(file), text]));
const files = [...source.keys()].filter(file => /\.tsx?$/u.test(file));
assert(files.length > 0);
const renderer = files.find(file => file.includes("Canvas2dHost")) ?? files[0];
assert(renderer);
const project = ts.findConfigFile(dirname(renderer), ts.sys.fileExists);
const declared = project === undefined ? undefined : ts.readConfigFile(project, ts.sys.readFile).config;
const inherited = declared === undefined ? {} : ts.parseJsonConfigFileContent(declared, ts.sys, dirname(project!)).options;
const options: ts.CompilerOptions = {
  ...inherited,
  target: ts.ScriptTarget.ESNext,
  module: ts.ModuleKind.ESNext,
  moduleResolution: ts.ModuleResolutionKind.Bundler,
  jsx: ts.JsxEmit.ReactJSX,
  allowImportingTsExtensions: true,
  resolveJsonModule: true,
  noEmit: true,
  strict: true,
  skipLibCheck: true,
};
const host = ts.createCompilerHost(options);
const read = host.readFile.bind(host);
const exists = host.fileExists.bind(host);
host.readFile = file => source.get(resolve(file)) ?? read(file);
host.fileExists = file => source.has(resolve(file)) || exists(file);
const program = ts.createProgram(files, options, host);
const diagnostics = ts.getPreEmitDiagnostics(program).filter(row => row.file && source.has(resolve(row.file.fileName)));
if (diagnostics.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics, host));
  process.exitCode = 1;
} else {
  console.log(`Checked ${files.length} staged TypeScript files with ${program.getSourceFiles().length} compiler inputs`);
}
