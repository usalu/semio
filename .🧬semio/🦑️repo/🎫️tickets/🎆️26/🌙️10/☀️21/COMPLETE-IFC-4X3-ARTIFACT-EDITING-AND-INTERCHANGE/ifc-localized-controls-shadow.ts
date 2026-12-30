/** ⚙️ Builds the localized file and geometry reveal candidate from exact R130 source. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, realpath, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { applyGeometryReveal } from "./ifc-geometry-reveal-overlay.ts";
import { applyLocalizedIfcFileTrigger } from "./ifc-localized-file-trigger-overlay.ts";

const [destination, exportDirectory] = process.argv.slice(2);
const ordinarySource = process.argv.includes("--ordinary-source");
assert.ok(destination);
const scratch = join(import.meta.dirname, "🗑️generated");
const prototype = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const app = join(prototype, "app.ts"), html = join(prototype, "index.html");
const hash = (bytes: string | Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const inputs = [
  { path: app, pin: "50e78b3dfcc2590cbe66722b11f2307a4c18c1df835716a3d9f7529e90e33917", apply: applyGeometryReveal },
  { path: html, pin: "f86ea61f133021c094883664e106ce41bf434b29661e64b502a96190ad8210e0", apply: applyLocalizedIfcFileTrigger },
];
const installedPins = [
  "f2ddd3043cf5a692243dfa78ab2472759dc182492de268d7f207c063d2c479a0",
  "d352dd1e7d52ddeb168e01dcefc000ffe6425a82f29a12e3724bd01f60c2cf72",
];
const raw = await Promise.all(inputs.map(async (input, index) => {
  const before = await readFile(input.path, "utf8");
  return { ...input, before, actual: hash(before), installed: installedPins[index] };
}));
const installed = raw.every(entry => entry.actual === entry.installed);
assert.ok(ordinarySource || installed || raw.every(entry => entry.actual === entry.pin), "IFC controls source differs from both exact source generations");
const prepared = raw.map(entry => ({ path: entry.path, before: entry.before, after: ordinarySource || installed ? entry.before : entry.apply(entry.before) }));
const [appChange, htmlChange] = prepared;
assert.ok(appChange && htmlChange);
const { missingPrototypeIds } = await import(pathToFileURL(join(prototype, "markup.ts")).href);
assert.deepEqual(missingPrototypeIds(appChange.after, htmlChange.after), []);

if (destination === "--verify-only") {
  console.log(JSON.stringify({ generation: ordinarySource ? "ordinary" : installed ? "R131" : "R130", files: prepared.map(file => relative(prototype, file.path)) }));
} else if (destination === "--export-source") {
  assert.ok(!ordinarySource && !installed, "Use the authenticated R130 to R131 archive for installed sources");
  const output = resolve(exportDirectory ?? "");
  assert.equal(dirname(output), scratch);
  await mkdir(output);
  const records = [];
  for (const [index, item] of prepared.entries()) {
    await writeFile(join(output, index + ".original"), item.before, { flag: "wx" });
    await writeFile(join(output, index + ".proposed"), item.after, { flag: "wx" });
    records.push({ file: relative(process.cwd(), item.path).split(sep).join("/"), from: hash(item.before), to: hash(item.after), bytes: Buffer.byteLength(item.after) });
  }
  const plan = JSON.stringify(records, null, 2) + "\n";
  await writeFile(join(output, "plan.json"), plan, { flag: "wx" });
  console.log(JSON.stringify({ directory: output, files: records.length, plan: hash(plan) }));
} else if (destination === "--typecheck") {
  const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
  const options = { target: ts.ScriptTarget.ES2024, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler,
    allowImportingTsExtensions: true, skipLibCheck: true, strict: true, noEmit: true };
  const host = ts.createCompilerHost(options);
  const original = host.getSourceFile.bind(host);
  host.getSourceFile = (name, language, onError, createNew) => resolve(name) === app ? ts.createSourceFile(name, appChange.after, language, true) : original(name, language, onError, createNew);
  const failures = ts.getPreEmitDiagnostics(ts.createProgram([app], options, host));
  assert.equal(failures.length, 0, ts.formatDiagnosticsWithColorAndContext(failures, { getCurrentDirectory: process.cwd, getCanonicalFileName: path => path, getNewLine: () => "\n" }));
  console.log("The IFC controls passed strict TypeScript.");
} else {
  const output = resolve(destination);
  assert.ok(output.startsWith(scratch + sep) && join(output, "edition-worker.js").length <= 256);
  assert.equal(await realpath(dirname(output)), dirname(output));
  const sourceBuild = pathToFileURL(join(prototype, "build.ts")).href;
  if (ordinarySource) {
    await import(sourceBuild);
  } else {
    const original = Bun.build.bind(Bun);
    Bun.build = options => original({ ...options, plugins: [...(options.plugins ?? []), {
      name: "ifc-geometry-reveal",
      setup(builder) {
        builder.onLoad({filter: /app\.ts$/u}, ({path}) => {
          if (resolve(path) === app) return { contents: appChange.after, loader: "ts", resolveDir: prototype };
        });
      },
    }] });
    try {
      await import(sourceBuild);
      const target = join(destination, "index.html");
      const emitted = await readFile(target, "utf8");
      const loader = emitted.match(/\.\/loader\.js\?v=[0-9a-f]{16}/u)?.[0];
      assert.ok(loader);
      assert.equal(emitted, htmlChange.before.replace("./loader.js", loader));
      await writeFile(target, htmlChange.after.replace("./loader.js", loader));
    } finally { Bun.build = original; }
  }
}
