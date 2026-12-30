import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { dirname, join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { updates } from "./ifc-earlier-measurement-shadow.ts";
const proto = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const output = process.argv[2];
assert.ok(output);
if (output === "--typecheck") {
  const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
  const options = { target: ts.ScriptTarget.ES2024, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true, skipLibCheck: true, strict: true, noEmit: true };
  const host = ts.createCompilerHost(options), read = host.getSourceFile.bind(host);
  host.getSourceFile = (name, language, onError, createNew) => { const contents = updates.get(resolve(name)); return contents === undefined ? read(name, language, onError, createNew) : ts.createSourceFile(name, contents, language, true); };
  const errors = ts.getPreEmitDiagnostics(ts.createProgram([join(proto, "app.ts"), join(proto, "edition-worker.ts")], options, host));
  assert.equal(errors.length, 0, ts.formatDiagnosticsWithColorAndContext(errors, { getCurrentDirectory: process.cwd, getCanonicalFileName: name => name, getNewLine: () => "\n" }));
  console.log("strict shadow typecheck passed"); process.exit(0);
}
assert.ok(resolve(output).startsWith(resolve(import.meta.dirname, "🗑️generated") + sep));
const build = Bun.build.bind(Bun);
Bun.build = options => build({ ...options, plugins: [...(options.plugins ?? []), { name: "earlier-measurement-shadow", setup(builder) { builder.onLoad({ filter: /\.ts$/u }, ({ path }) => { const contents = updates.get(resolve(path)); return contents === undefined ? undefined : { contents, loader: "ts", resolveDir: dirname(path) }; }); } }] });
try { await import(pathToFileURL(join(proto, "build.ts")).href); } finally { Bun.build = build; }
