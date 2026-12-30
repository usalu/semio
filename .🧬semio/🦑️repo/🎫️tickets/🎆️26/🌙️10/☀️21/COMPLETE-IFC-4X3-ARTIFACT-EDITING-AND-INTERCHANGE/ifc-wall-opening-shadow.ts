/** 🛠️ Builds an unshipped opening candidate while the managed source cut remains frozen. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import patch from "./ifc-wall-opening-ui-patch.json";

const destination = resolve(process.argv[2]);
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const prototype = join(root, "🧪️prototype");
const app = join(prototype, "app.ts");
const core = join(root, "🧬️schema/🏗️authoring/wall.ts");
const html = join(prototype, "index.html");
const { missingPrototypeIds } = await import(pathToFileURL(join(prototype, "markup.ts")).href);
const baseline = new Map<string, string>();
const baselineOption = process.argv.indexOf("--baseline");
if (baselineOption >= 0) {
  const directory = resolve(process.argv[baselineOption + 1] ?? "");
  assert.equal(dirname(directory), join(import.meta.dirname, "🗑️generated"));
  const plan: { file: string; from: string }[] = JSON.parse(await readFile(join(directory, "plan.json"), "utf8"));
  for (const [index, item] of plan.entries()) {
    const file = resolve(item.file);
    assert.ok(file.startsWith(root + sep) && !baseline.has(file));
    const original = await readFile(join(directory, index + ".original"));
    assert.equal(createHash("sha256").update(original).digest("hex"), item.from, item.file);
    baseline.set(file, original.toString("utf8"));
  }
}
const readBaseline = (path: string) => baseline.get(path) ?? readFile(path, "utf8");

function replace(source: string, changes: readonly string[][]): string {
  for (const [before, after] of changes) {
    assert.equal(source.split(before!).length, 2, before);
    source = source.replace(before!, after!);
  }
  return source;
}

const multi = process.argv.includes("--multi");
const sharedOpening = process.argv.includes("--opening-shared");
const optimizedFillings = process.argv.includes("--opening-fillings-optimized");
const filledOpeningMotion = process.argv.includes("--filled-opening-motion");
const fillingDepth = process.argv.includes("--filling-depth");
const slabDetails = process.argv.includes("--slab-opening-details");
const slabUnitClosure = process.argv.includes("--slab-unit-closure");
const slabNavigation = process.argv.includes("--slab-opening-navigation");
const slabCut = process.argv.includes("--slab-cut-authoring");
const slabMulticut = process.argv.includes("--slab-multicut");
const draftHistory = process.argv.includes("--draft-history");
const slabRemoval = process.argv.includes("--slab-removal");
const slabRecess = process.argv.includes("--slab-recess");
assert.ok(!slabRecess || (slabRemoval && draftHistory), "--slab-recess requires confirmed slab removal and draft history");
assert.ok(!slabRemoval || slabMulticut, "--slab-removal requires slab multi-cut authoring");
assert.ok(!draftHistory || slabMulticut, "--draft-history requires slab multi-cut authoring");
assert.ok(!slabMulticut || slabCut, "--slab-multicut requires slab cut authoring");
assert.ok(!slabCut || slabNavigation, "--slab-cut-authoring requires slab opening navigation");
assert.ok(!slabNavigation || slabDetails, "--slab-opening-navigation requires slab opening details");
assert.ok(!slabUnitClosure || slabDetails, "--slab-unit-closure requires slab opening details");
const virtualSlab = join(prototype, "slab-opening.ts");
const virtualCut = join(prototype, "slab-cut.ts");
const virtualDraftHistory = join(prototype, "draft-history.ts");
const virtualModules = new Set([...(slabDetails ? [virtualSlab] : []), ...(slabCut ? [virtualCut] : []), ...(draftHistory ? [virtualDraftHistory] : [])]);
assert.ok(!slabDetails || fillingDepth, "--slab-opening-details requires the latest opening editor");
assert.ok(!fillingDepth || filledOpeningMotion, "--filling-depth requires filled opening mobility");
assert.ok(!filledOpeningMotion || (optimizedFillings && process.argv.includes("--radio-fillings")), "--filled-opening-motion requires the optimized filling controls");
assert.ok(!optimizedFillings || process.argv.includes("--opening-fillings"), "--opening-fillings-optimized requires --opening-fillings");
assert.ok(!sharedOpening || (multi && process.argv.includes("--opening-edit")), "--opening-shared requires --multi and --opening-edit");
const multiEdits = multi ? (await import("./ifc-wall-opening-multi-ui-patch.json")).default : [];
const adaptedApplication = replace(replace(await readBaseline(app), patch.app), multiEdits);
let htmlEdits = patch.html;
const declaration = 'import { ifcReal } from "../../🚪️io/step.ts";';
const adaptedCore = replace(await readBaseline(core), [[declaration, declaration.replace("ifcReal", "ifcReal, ifcNumber")]])
  + await readFile(new URL(fillingDepth ? "./ifc-filling-thickness-shared.txt" : filledOpeningMotion ? "./ifc-filled-move-shared.txt" : optimizedFillings ? "./ifc-filling-shared-optimized.txt" : sharedOpening ? "./ifc-wall-opening-shared-candidate.txt" : multi ? "./ifc-wall-multi-opening-candidate.txt" : "./ifc-wall-opening-candidate.txt", import.meta.url), "utf8");
const remove = process.argv.includes("--removal");
const edits = remove ? (await import("./ifc-wall-opening-removal-ui-patch.json")).default : [];
const sources = new Map([[app, replace(adaptedApplication, edits)], [core, adaptedCore]]);
if (process.argv.includes("--material-reassign")) {
  const ui = (await import("./ifc-material-reassign-ui-patch.json")).default;
  const panel = join(prototype, "material-panel.ts");
  sources.set(app, replace(sources.get(app)!, ui.app));
  sources.set(panel, replace(await readBaseline(panel), ui.panel));
  const prefix = relative(import.meta.dirname, root).split(sep).join("/") + "/";
  for (const name of ["material-inspector", "material-authoring"]) {
    const overlay = await readFile(new URL("./" + name + "-overlay.ts", import.meta.url), "utf8");
    assert.ok(overlay.includes(prefix));
    sources.set(join(prototype, name + ".ts"), overlay.replaceAll(prefix + "🧪️prototype/", "./").replaceAll(prefix, "../").replace("./material-inspector-overlay.ts", "./material-inspector.ts"));
  }
}
if (process.argv.includes("--material-remove")) {
  const ui = (await import("./ifc-material-remove-ui-patch.json")).default;
  const panel = join(prototype, "material-panel.ts");
  const authoring = join(prototype, "material-authoring.ts");
  assert.ok(sources.has(panel) && sources.has(authoring), "--material-remove requires --material-reassign");
  const fragment = await readFile(new URL("./material-removal.ts", import.meta.url), "utf8");
  const declaration = 'import { declaredField } from "./model-fields.ts";';
  const start = fragment.indexOf("export type IfcMaterialRemovalInput");
  assert.ok(start >= 0);
  sources.set(app, replace(sources.get(app)!, ui.app));
  sources.set(panel, replace(sources.get(panel)!, ui.panel));
  sources.set(authoring, replace(sources.get(authoring)!, [[declaration, declaration.replace("declaredField", "declaredField, entityValues")]]) + "\n" + fragment.slice(start));
  htmlEdits = [...htmlEdits, ...ui.html];
}
if (remove) {
  const occurrence = join(prototype, "delete-occurrence.ts");
  const fragment = await readFile(new URL("./ifc-wall-opening-remove-candidate.ts", import.meta.url), "utf8");
  const start = fragment.indexOf("/** ✂️ Remove one unfilled opening");
  assert.ok(start >= 0);
  sources.set(occurrence, await readBaseline(occurrence) + "\n" + fragment.slice(start));
}
if (process.argv.includes("--opening-edit")) {
  assert.ok(multi, "--opening-edit requires --multi");
  const ui = (await import("./ifc-wall-opening-edit-ui-patch.json")).default;
  if (!sharedOpening) {
    const addition = await readFile(new URL("./ifc-wall-opening-edit-candidate.txt", import.meta.url), "utf8");
    sources.set(core, sources.get(core)! + "\n" + addition);
  }
  const previous = patch.html[0]![1]!.split('              <details id="duplicate-wall" hidden>')[0]!;
  const end = '            <details id="delete-occurrence" hidden>';
  const updated = previous.split("\n").map(line => line.slice(2)).join("\n")
    .replace('              <form id="opening-form">', '              <p id="opening-note" role="status" hidden></p>\n              <form id="opening-form">');
  sources.set(app, replace(sources.get(app)!, ui));
  htmlEdits = [...htmlEdits, [previous, ""], [end, updated + end]];
}
const multipleFillings = process.argv.includes("--opening-fillings");
assert.ok(!multipleFillings || process.argv.includes("--door-fill"), "--opening-fillings requires --door-fill");
if (process.argv.includes("--door-fill")) {
  assert.ok(sharedOpening && remove, "--door-fill requires --opening-shared and --removal");
  const ui = (await import("./ifc-door-filling-ui-patch.json")).default;
  const deletion = (await import("./ifc-door-filling-delete-patch.json")).default;
  const occurrence = join(prototype, "delete-occurrence.ts");
  const addition = await readFile(new URL(optimizedFillings ? "./ifc-filling-optimized.txt" : multipleFillings ? "./ifc-window-fill-candidate.txt" : "./ifc-door-fill-candidate.txt", import.meta.url), "utf8");
  sources.set(core, sources.get(core)! + "\n" + addition);
  sources.set(app, replace(sources.get(app)!, ui.app));
  sources.set(occurrence, replace(sources.get(occurrence)!, deletion));
  htmlEdits = [...htmlEdits, ...ui.markup];
  if (multipleFillings) {
    const changes = (await import("./ifc-opening-fillings-ui-patch.json")).default;
    const rename = (source: string) => source.replaceAll("openingDoor", "openingFilling").replaceAll("opening-door", "opening-filling");
    sources.set(app, replace(rename(sources.get(app)!), changes.app));
    sources.set(occurrence, replace(sources.get(occurrence)!, changes.deletion));
    htmlEdits = [...htmlEdits.slice(0, -ui.markup.length), ...ui.markup.map(([before, after]) => [before!, rename(after!)]), ...changes.markup];
  }
}
if (process.argv.includes("--captured-revision")) {
  assert.ok(multipleFillings, "--captured-revision requires --opening-fillings");
  const changes = (await import("./ifc-opening-revision-ui-patch.json")).default;
  sources.set(app, replace(sources.get(app)!, changes));
}
if (process.argv.includes("--radio-fillings")) {
  assert.ok(multipleFillings, "--radio-fillings requires --opening-fillings");
  const changes = (await import("./ifc-filling-radio-ui-patch.json")).default;
  sources.set(app, replace(sources.get(app)!, changes.app));
  htmlEdits = [...htmlEdits, ...changes.html];
}
if (filledOpeningMotion) {
  const ui = (await import("./ifc-filled-opening-move-ui-patch.json")).default;
  sources.set(app, replace(sources.get(app)!, ui));
}
if (fillingDepth) {
  const patch = JSON.parse(await readFile(new URL("./ifc-filling-depth-ui-patch.json", import.meta.url), "utf8"));
  sources.set(app, replace(sources.get(app)!, patch.app));
  htmlEdits.push(...patch.html);
}
if (slabDetails) {
  const patch = JSON.parse(await readFile(new URL("./ifc-slab-opening-ui-patch.json", import.meta.url), "utf8"));
  sources.set(app, replace(sources.get(app)!, patch.app));
  htmlEdits.push(...patch.html);
  if (slabNavigation) {
    const navigation = JSON.parse(await readFile(new URL("./ifc-slab-opening-navigation-patch.json", import.meta.url), "utf8"));
    sources.set(app, replace(sources.get(app)!, navigation.app));
    htmlEdits.push(...navigation.html);
  }
  let module = await readFile(new URL("./ifc-slab-opening.ts", import.meta.url), "utf8");
  if (slabUnitClosure) {
    const { applySlabUnitClosure } = await import("./ifc-slab-unit-closure-overlay.ts");
    const fragment = await readFile(new URL("./ifc-slab-unit-closure-fragment.txt", import.meta.url), "utf8");
    module = applySlabUnitClosure(module, fragment);
  }
  const ifcRoot = resolve(root, "../../../..");
  const rebase = (source: string) => source.replace(/(from ")(\.\.\/[^"\n]+)(?=")/gu, (_, prefix, specifier) => {
    const target = resolve(import.meta.dirname, specifier);
    assert.ok(target.startsWith(ifcRoot + sep));
    const spec = relative(prototype, target).split(sep).join("/");
    return prefix + (spec.startsWith("../") ? spec : "./" + spec);
  });
  sources.set(virtualSlab, rebase(module));
  if (slabCut) {
    const cut = JSON.parse(await readFile(new URL("./ifc-slab-cut-ui-patch.json", import.meta.url), "utf8"));
    sources.set(app, replace(sources.get(app)!, cut.app));
    htmlEdits.push(...cut.html);
    let cutModule = await readFile(new URL("./ifc-slab-rectangular-cut.ts", import.meta.url), "utf8");
    if (slabMulticut) {
      const multicut = JSON.parse(await readFile(new URL("./ifc-slab-multicut-ui-patch.json", import.meta.url), "utf8"));
      sources.set(app, replace(sources.get(app)!, multicut));
      const { applySlabMulticut } = await import("./ifc-slab-multicut-overlay.ts");
      const fragment = await readFile(new URL("./ifc-slab-multicut-admission.txt", import.meta.url), "utf8");
      cutModule = applySlabMulticut(cutModule, fragment);
    }
    if (slabRemoval) {
      const ui = (await import("./ifc-slab-removal-ui-patch.json")).default;
      const retry = (await import("./ifc-slab-cut-retry-ui-patch.json")).default;
      const markup = (await import("./ifc-slab-removal-html-patch.json")).default;
      const { applySlabRemoval } = await import("./ifc-slab-removal-overlay.ts");
      sources.set(app, replace(sources.get(app)!, [...ui, ...retry]));
      htmlEdits.push(...markup);
      cutModule = applySlabRemoval(cutModule);
    }
    if (slabRecess) {
      const { applySlabRecess } = await import("./ifc-slab-recess-overlay.ts");
      const { applySlabRecessContinuity } = await import("./ifc-slab-recess-continuity.ts");
      const { appPatches, htmlPatches, applyRecessUi } = await import("./ifc-slab-recess-ui-patch.ts");
      sources.set(app, applyRecessUi(sources.get(app)!, appPatches));
      htmlEdits.push(...htmlPatches.map(([before, after]) => [before, after]));
      cutModule = applySlabRecessContinuity(applySlabRecess(cutModule));
    }
    sources.set(virtualCut, rebase(cutModule));
  }
}
if (draftHistory) {
  const ui = (await import("./ifc-draft-history-chooser-patches.json")).default;
  const uiChanges = (file: "app" | "html") => ui.changes.filter(change => change.file === file).map(change => [change.oldText, change.newText]);
  const storePatch = (await import("./ifc-draft-history-store-patch.json")).default;
  const draftStore = join(prototype, "draft-store.ts");
  sources.set(app, replace(sources.get(app)!, uiChanges("app")));
  sources.set(draftStore, replace(await readBaseline(draftStore), storePatch));
  sources.set(virtualDraftHistory, await readFile(new URL("./ifc-draft-history.ts", import.meta.url), "utf8"));
  htmlEdits.push(...uiChanges("html"));
}
if (process.argv.includes("--frame-continuations")) {
  const framePatch = (await import("./ifc-frame-continuations-ui-patch.json")).default;
  sources.set(app, replace(sources.get(app)!, framePatch));
}
if (process.argv.includes("--import-progress")) {
  const progressPatch = (await import("./ifc-import-progress-ui-patch.json")).default;
  sources.set(app, replace(sources.get(app)!, progressPatch));
}
if (process.argv.includes("--reuse-triangulation-validation")) {
  const triangulation = (await import("./ifc-reuse-triangulation-validation-patch.json")).default;
  const geometry = join(root, "🚪️io", "geometry.ts");
  const triangulated = join(root, "🚪️io", "geometry", "triangulated.ts");
  sources.set(geometry, replace(await readBaseline(geometry), triangulation.geometry));
  sources.set(triangulated, replace(await readBaseline(triangulated), triangulation.triangulated));
}
const adaptedHtml = replace(await readBaseline(html), htmlEdits);
assert.deepEqual(missingPrototypeIds(sources.get(app)!, adaptedHtml), []);

const planOnly = process.argv[2] === "--source-plan";
const exportSource = process.argv[2] === "--export-source";
if (planOnly || exportSource) {
  const sha256 = (data: Uint8Array | string) => createHash("sha256").update(data).digest("hex");
  const entries = [...sources, [html, adaptedHtml] as const];
  const assertNewSource = async (file: string) => {
    assert.ok(virtualModules.has(file));
    await lstat(file).then(() => assert.fail("An expected new slab source file already exists: " + file), (error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT") throw error;
    });
  };
  const plan = await Promise.all(entries.map(async ([file, proposed]) => {
    const path = relative(process.cwd(), file).split(sep).join("/");
    const to = sha256(proposed), bytes = Buffer.byteLength(proposed);
    if (virtualModules.has(file)) {
      await assertNewSource(file);
      return { file: path, op: "create", from: null, to, bytes } as const;
    }
    return { file: path, from: sha256(await readFile(file)), to, bytes };
  }));
  if (exportSource) {
    const generated = join(import.meta.dirname, "🗑️generated");
    const directory = resolve(process.argv[3] ?? "");
    assert.equal(dirname(directory), generated, "Source export belongs in the ticket generated folder");
    await mkdir(directory);
    for (const [index, [path, proposed]] of entries.entries()) {
      const entry = plan[index]!;
      if (entry.from === null) await assertNewSource(path);
      else {
        const current = await readFile(path);
        assert.equal(sha256(current), entry.from, path);
        await writeFile(join(directory, index + ".original"), current, { flag: "wx" });
      }
      await writeFile(join(directory, index + ".proposed"), proposed, { flag: "wx" });
    }
    await writeFile(join(directory, "plan.json"), JSON.stringify(plan, null, 2) + "\n", { flag: "wx" });
    console.log(JSON.stringify({ directory, files: plan.length }));
  } else console.log(JSON.stringify(plan, null, 2));
  process.exit(0);
}
if (process.argv[2] === "--typecheck") {
  const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
  const options = {
    target: ts.ScriptTarget.ES2024, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler,
    allowImportingTsExtensions: true, skipLibCheck: true, strict: true, noEmit: true,
  };
  const host = ts.createCompilerHost(options);
  if (slabDetails) {
    const exists = host.fileExists.bind(host), read = host.readFile.bind(host), canonical = host.realpath?.bind(host);
    host.fileExists = name => virtualModules.has(resolve(name)) || exists(name);
    host.readFile = name => virtualModules.has(resolve(name)) ? sources.get(resolve(name)) : read(name);
    if (canonical) host.realpath = name => virtualModules.has(resolve(name)) ? resolve(name) : canonical(name);
  }
  const getSourceFile = host.getSourceFile.bind(host);
  host.getSourceFile = (name, language, onError, createNew) => {
    const source = sources.get(resolve(name));
    return source === undefined ? getSourceFile(name, language, onError, createNew) : ts.createSourceFile(name, source, language, true);
  };
  const diagnostics = ts.getPreEmitDiagnostics(ts.createProgram([app], options, host));
  assert.equal(diagnostics.length, 0, ts.formatDiagnosticsWithColorAndContext(diagnostics, { getCurrentDirectory: process.cwd, getCanonicalFileName: file => file, getNewLine: () => "\n" }));
  console.log("The overlaid IFC opening application passed strict TypeScript.");
  process.exit(0);
}
const normalBuild = Bun.build.bind(Bun);
Bun.build = options => normalBuild({
  ...options,
  plugins: [...(options.plugins ?? []), {
    name: "opening-candidate-sources",
    setup(builder) {
      if (slabDetails) {
        builder.onResolve({ filter: /^\.\/(?:slab-opening|slab-cut|draft-history)\.ts$/u }, args => {
          const path = resolve(prototype, args.path);
          if (resolve(args.importer) === app && virtualModules.has(path)) return { path, namespace: "ifc-slab-opening" };
        });
        builder.onLoad({ filter: /./u, namespace: "ifc-slab-opening" }, args => ({
          contents: sources.get(args.path)!, loader: "ts", resolveDir: prototype,
        }));
      }
      builder.onLoad({ filter: /(?:app|wall|delete-occurrence|material-authoring|material-inspector|material-panel|draft-store|geometry|triangulated)\.ts$/u }, args => {
        const contents = sources.get(resolve(args.path));
        if (contents === undefined) return;
        return { contents, loader: "ts", resolveDir: dirname(args.path) };
      });
    },
  }],
});
try {
  await import(pathToFileURL(join(prototype, "build.ts")).href);
  const target = join(destination, "index.html");
  const emitted = await readFile(target, "utf8");
  const loader = emitted.match(/\.\/loader\.js\?v=[0-9a-f]{16}/u)?.[0];
  assert.ok(loader, "The ordinary build must version its loader");
  await writeFile(target, replace(adaptedHtml, [["./loader.js", loader]]));
} finally {
  Bun.build = normalBuild;
}
