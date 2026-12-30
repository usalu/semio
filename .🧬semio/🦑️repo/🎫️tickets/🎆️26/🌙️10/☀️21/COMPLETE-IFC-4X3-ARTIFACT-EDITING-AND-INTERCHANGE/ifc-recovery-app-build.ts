import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import patch from "./ifc-recovery-app-edits.json";

const digest = (text: string) => createHash("sha256").update(text).digest("hex");
const prototype = dirname(resolve(patch.file));
const path = join(prototype, "app.ts");
const input = readFileSync(path, "utf8");
assert.equal(digest(input), patch.from);
let app = input;
for (const [before, after] of patch.pairs) {
  assert.equal(app.split(before).length, 2, before);
  app = app.replace(before, () => after);
}
const replacements = new Map<string, string>([[path, app]]);
for (const name of ["recovery-recorder", "recovery-panel", "recovery-journal"]) {
  const data = readFileSync(join(import.meta.dirname, `ifc-${name}.ts`), "utf8");
  if (name === "recovery-journal" && process.env.IFC_RECOVERY_JOURNAL_SHA) assert.equal(digest(data), process.env.IFC_RECOVERY_JOURNAL_SHA);
  replacements.set(join(prototype, name + ".ts"), data.replace('./ifc-recovery-recorder.ts', './recovery-recorder.ts'));
}
console.log(JSON.stringify([...replacements].map(([name, text]) => ({ name: name.split(sep).at(-1), sha256: digest(text), bytes: Buffer.byteLength(text) }))));

const destination = process.argv[2];
if (destination === "--typecheck") {
  const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
  const opts = { target: ts.ScriptTarget.ES2024, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, allowImportingTsExtensions: true, skipLibCheck: true, strict: true, noEmit: true };
  const host = ts.createCompilerHost(opts);
  const oldExists = host.fileExists.bind(host), oldRead = host.readFile.bind(host), oldSource = host.getSourceFile.bind(host);
  host.fileExists = name => replacements.has(resolve(name)) || oldExists(name);
  host.readFile = name => replacements.get(resolve(name)) ?? oldRead(name);
  host.getSourceFile = (name, language, onError, createNew) => {
    const content = replacements.get(resolve(name));
    return content === undefined ? oldSource(name, language, onError, createNew) : ts.createSourceFile(name, content, language, true);
  };
  const errors = ts.getPreEmitDiagnostics(ts.createProgram([path, join(prototype, "edition-worker.ts")], opts, host));
  assert.equal(errors.length, 0, ts.formatDiagnosticsWithColorAndContext(errors, { getCurrentDirectory: process.cwd, getCanonicalFileName: value => value, getNewLine: () => "\n" }));
  console.log("strict recovery typecheck passed");
  process.exit(0);
}
assert.ok(destination && resolve(destination).startsWith(resolve(import.meta.dirname, "🗑️generated") + sep));
const build = Bun.build.bind(Bun);
Bun.build = options => build({
  ...options,
  plugins: [...(options.plugins ?? []), {
    name: "ifc-recovery-shadow",
    setup(builder) {
      builder.onResolve({ filter: /^\.\/recovery-(recorder|panel|journal)\.ts$/u }, ({ path, resolveDir }) => {
        const name = resolve(resolveDir, path);
        return replacements.has(name) ? { path: name, namespace: "file" } : undefined;
      });
      builder.onLoad({ filter: /\.ts$/u }, ({ path }) => {
        const contents = replacements.get(resolve(path));
        return contents === undefined ? undefined : { contents, loader: "ts", resolveDir: dirname(path) };
      });
    },
  }],
});
try {
  await import(pathToFileURL(join(prototype, "build.ts")).href);
} finally {
  Bun.build = build;
}
