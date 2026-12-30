/** 🏗️ Builds and typechecks beam features on authenticated prototype source. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { applyColumnAxisPair } from "./ifc-column-axis-pair-overlay.ts";
import { applyColumnYaw } from "./ifc-column-yaw-overlay.ts";
import { applyColumnSection, applyColumnSectionUi } from "./ifc-column-section-overlay.ts";
import { globalIdInspectorApp, globalIdInspectorHtml } from "./ifc-global-id-inspector-overlay.ts";
import { globalIdApp, globalIdEdition, globalIdWorker } from "./ifc-global-id-search-overlay.ts";
import { applyBeamAuthoring } from "./ifc-beam-authoring-overlay.ts";
import { applyBeamDuplicate } from "./ifc-beam-duplicate-overlay.ts";
import { applyBeamDuplicateUi } from "./ifc-beam-duplicate-ui-patch.ts";
import { applyBeamSectionEditing } from "./ifc-beam-section-overlay.ts";
import { applyBeamSectionUi, beamSectionAppPatches, beamSectionHtmlPatches } from "./ifc-beam-section-ui-patch.ts";
import { applyBeamUi, beamAppPatches, beamHtmlPatches } from "./ifc-beam-authoring-ui-patch.ts";

const output = process.argv[2];
assert.ok(output, "Pass a fresh output directory, --typecheck or --export-source");
const subset = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const prototype = join(subset, "🧪️prototype");
const app = join(prototype, "app.ts");
const html = join(prototype, "index.html");
const wall = join(subset, "🧬️schema", "🏗️authoring", "wall.ts");
const duplicate = process.argv.includes("--duplicate");
const section = process.argv.includes("--section");
const globalId = process.argv.includes("--global-id");
const globalIdInspector = process.argv.includes("--global-id-inspector");
const columnSection = process.argv.includes("--column-section");
const columnYaw = process.argv.includes("--column-yaw");
const columnAxisPair = process.argv.includes("--column-axis-pair");
assert.ok(!columnAxisPair || columnYaw, "Axis-pair candidate requires yaw");
assert.ok(!columnYaw || columnSection, "Yaw candidate requires column section");
assert.ok(!columnSection || globalIdInspector, "Column candidate requires R116");
assert.ok(!globalIdInspector || globalId, "Inspector requires GlobalId metadata");
assert.ok(!globalId || (duplicate && section), "GlobalId candidate requires R114");
const edition = join(prototype, "edition.ts");
const worker = join(prototype, "edition-worker.ts");
const followup = duplicate || section;
const duplicateWall = join(prototype, "duplicate-wall.ts");
const extrusion = join(prototype, "extrusion.ts");
const [planDirectory, planPin] = followup
  ? ["ifc-beam-source-application", "9e7df42501ff7e0a1498af819b7424e3874f97fb1975f381e4ed9283c4bfdbd0"]
  : ["ifc-reused-triangulation-source", "afc855a189ce46a8233286dd2c9c6cfa05c3e0a8ccaf088446b1db29a086badd"];
const planFile = join(import.meta.dirname, "🗑️generated", planDirectory, "plan.json");
const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const planBytes = await readFile(planFile);
assert.equal(hash(planBytes), planPin);
const plan: { file: string; to: string }[] = JSON.parse(planBytes.toString("utf8"));
const pins = new Map(plan.map(row => [resolve(row.file), row.to]));
pins.set(duplicateWall, "a217802a4063bd3080f7e41fe9a78a8d37b6ac6835bf53211a0ee6b0d26bd666");
pins.set(edition, "41293509af3f9e8befb0b6a004eb75809f7265cb630eb4ec7264371b17ae6e6d");
pins.set(worker, "d62d181362402072f09efbc545e33924b11025c88170d9c1be93be8de8b83c92");
pins.set(extrusion, "4cf18b00479590d144831355b9c9d6ecc8720f4c7f4c648f85d0db3c980b47d6");
const files = [app, html, ...(!followup ? [wall] : []), ...(duplicate ? [duplicateWall] : []), ...(section ? [extrusion] : []), ...(globalId ? [edition, worker] : [])];
const inputs = new Map(await Promise.all(files.map(async file => {
  const contents = await readFile(file, "utf8");
  assert.equal(hash(contents), pins.get(file), file);
  return [file, contents] as const;
})));
const sources = new Map<string, string>();
let adaptedApp = inputs.get(app)!;
let adaptedHtml = inputs.get(html)!;
if (!followup) {
  adaptedApp = applyBeamUi(adaptedApp, beamAppPatches);
  adaptedHtml = applyBeamUi(adaptedHtml, beamHtmlPatches);
  sources.set(wall, applyBeamAuthoring(inputs.get(wall)!));
}
if (duplicate) {
  adaptedApp = applyBeamDuplicateUi(adaptedApp);
  sources.set(duplicateWall, applyBeamDuplicate(inputs.get(duplicateWall)!));
}
if (section) {
  adaptedApp = applyBeamSectionUi(adaptedApp, beamSectionAppPatches);
  adaptedHtml = applyBeamSectionUi(adaptedHtml, beamSectionHtmlPatches);
  sources.set(extrusion, applyBeamSectionEditing(inputs.get(extrusion)!));
}
if (globalId) {
  adaptedApp = globalIdApp(adaptedApp);
  sources.set(edition, globalIdEdition(inputs.get(edition)!));
  sources.set(worker, globalIdWorker(inputs.get(worker)!));
}
if (columnSection) {
  const column = applyColumnSection(sources.get(extrusion)!);
  const yaw = columnYaw ? applyColumnYaw(column) : column;
  sources.set(extrusion, columnAxisPair ? applyColumnAxisPair(yaw) : yaw);
  adaptedApp = applyColumnSectionUi(adaptedApp);
}
if (globalIdInspector) {
  adaptedApp = globalIdInspectorApp(adaptedApp);
  adaptedHtml = globalIdInspectorHtml(adaptedHtml);
}
sources.set(app, adaptedApp);
const { missingPrototypeIds } = await import(pathToFileURL(join(prototype, "markup.ts")).href);
assert.deepEqual(missingPrototypeIds(sources.get(app)!, adaptedHtml), []);

if (output === "--export-source") {
  const directory = resolve(process.argv[3] ?? "");
  assert.equal(dirname(directory), join(import.meta.dirname, "🗑️generated"));
  const entries = [...sources, [html, adaptedHtml] as const].filter(([path, text]) => text !== inputs.get(path));
  await mkdir(directory);
  const changes = [];
  for (const [index, [path, proposed]] of entries.entries()) {
    const original = inputs.get(path)!;
    changes.push({ file: relative(process.cwd(), path).split(sep).join("/"), from: hash(original), to: hash(proposed), bytes: Buffer.byteLength(proposed) });
    await writeFile(join(directory, index + ".original"), original, { flag: "wx" });
    await writeFile(join(directory, index + ".proposed"), proposed, { flag: "wx" });
  }
  await writeFile(join(directory, "plan.json"), JSON.stringify(changes, null, 2) + "\n", { flag: "wx" });
  console.log(JSON.stringify({ directory, files: changes.length }));
  process.exit(0);
}

if (output === "--typecheck") {
  const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
  const options = {
    target: ts.ScriptTarget.ES2024, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler,
    allowImportingTsExtensions: true, skipLibCheck: true, strict: true, noEmit: true,
  };
  const host = ts.createCompilerHost(options);
  const getSourceFile = host.getSourceFile.bind(host);
  host.getSourceFile = (name, language, onError, createNew) => {
    const source = sources.get(resolve(name));
    return source === undefined ? getSourceFile(name, language, onError, createNew) : ts.createSourceFile(name, source, language, true);
  };
  const errors = ts.getPreEmitDiagnostics(ts.createProgram(globalId ? [app, worker] : [app], options, host));
  assert.equal(errors.length, 0, ts.formatDiagnosticsWithColorAndContext(errors, {
    getCurrentDirectory: process.cwd, getCanonicalFileName: file => file, getNewLine: () => "\n",
  }));
  console.log("The IFC beam authoring candidate passed strict TypeScript.");
  process.exit(0);
}

const build = Bun.build.bind(Bun);
Bun.build = options => build({
  ...options,
  plugins: [...(options.plugins ?? []), {
    name: "ifc-beam-authoring",
    setup(builder) {
      builder.onLoad({ filter: /(?:app|wall|duplicate-wall|extrusion|edition|edition-worker)\.ts$/u }, ({ path }) => {
        const contents = sources.get(resolve(path));
        if (contents !== undefined) return { contents, loader: "ts", resolveDir: dirname(path) };
      });
    },
  }],
});
try {
  await import(pathToFileURL(join(prototype, "build.ts")).href);
  const target = join(resolve(output), "index.html");
  const emitted = await readFile(target, "utf8");
  const loader = emitted.match(/\.\/loader\.js\?v=[0-9a-f]{16}/u)?.[0];
  assert.ok(loader);
  await writeFile(target, adaptedHtml.replace("./loader.js", loader));
} finally {
  Bun.build = build;
}
