import{projectSourcePathV1}from"../../../📥️inputs/💾️storage/🟨️.mjs";
import{isOpaqueSourcePathV1}from"../../../📥️inputs/👻️opaque-source/🟨️.mjs";
/** 🧩️ Projects Cargo, component, release-pipeline, print and root-command targets. */
import managersV1 from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs";
const javascriptManagerV1 = managersV1.selectedManagerV1("javascript");
import { parserTypescriptV1 } from "../../../🚀️bootstrap/📦️parsers/🟨️.mjs";
import { dirname, join, relative } from "node:path";
import { observedFs } from "../../../../🏗️build/👁️observation/🟨️.mjs";
import { printArtifactNxOutputV1 } from "../../../../../../../📓️print/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { storeReceiptOutputV1 } from "../../../🧾️store-receipt/🟨️.mjs";
import {generatedCargoComponentTargetV1,generatedCargoComponentModelTargetV1,generatedCargoComponentDescribeTargetV1,generatedCargoComponentModelArgumentsV1,hasGeneratedCargoComponentV1} from "../../../📸️snapshot/🎯️source/🧬️generated/🟨️.mjs";
const { existsSync, readFileSync, statSync } = observedFs;

/** 🏷️ Names this component as its roster entry does. */
export const component = "component-targets";
let SCRIPT_BASENAME, relativeScriptInputs, executionTargetV1, withCacheDecision, DEFAULT_EXECUTOR, buildPath, readToml, LIBRARY_ROOT, loaded, componentModelOutputV1, PLUGIN_MODULES_ROOT, POLICY, nativePreparation;

/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry) {
  ({ SCRIPT_BASENAME, DEFAULT_EXECUTOR, buildPath, LIBRARY_ROOT, componentModelOutputV1, PLUGIN_MODULES_ROOT, POLICY } = registry.coordinates);
  ({ relativeScriptInputs } = registry.scriptInputs);
  ({ executionTargetV1, withCacheDecision } = registry.targetPolicy);
  ({ readToml, nativePreparation } = registry.nativeManifests);
  ({ loaded } = registry.bootstrap);
}

/** 🏷️ The names of the tasks {@link printDocumentTargets} synthesizes from a Print catalogue, read without resolving any command closure. */
export function printDocumentTargetNamesV1(project, workspaceRoot) {
  const path = project.metadata?.printCatalog;
  if (!path) return new Set();
  return new Set(["build", "build-viz", ...JSON.parse(readFileSync(join(workspaceRoot, path), "utf8")).documents.flatMap(document => [`build-${document.id}`, `watch-${document.id}`])]);
}

/** 📄️ Projects a document catalog into separately owned PDF tasks without executing a compiler. */
export async function printDocumentTargets(project, root, workspaceRoot, scripts, intern = (inputs) => inputs) {
  const path = project.metadata?.printCatalog;
  if (!path) return {};
  const catalog = JSON.parse(readFileSync(join(workspaceRoot, path), "utf8")), compiler = dirname(dirname(path));
  if (catalog.version !== 1 || !Array.isArray(catalog.librarySources) || !catalog.librarySources.length || !Array.isArray(catalog.documents) || !catalog.documents.length) throw new Error(`Invalid Print catalog: ${path}`);
  const product = dirname(dirname(compiler)), script = `${compiler}/${SCRIPT_BASENAME}`, targets = {}, ids = new Set(), sources = new Set();
  const commandInputs = await relativeScriptInputs([join(workspaceRoot, script)], workspaceRoot, scripts);
  const libraryInputs = catalog.librarySources.map(source => {
    if (!source || source.includes("\\") || source.startsWith("/") || source.split("/").some(part => [".", "..", ""].includes(part))) throw new Error(`Invalid Print library source: ${source}`);
    const absolute = `${product}/${source}`;
    return `{workspaceRoot}/${absolute}${statSync(join(workspaceRoot, absolute)).isDirectory() ? "/**/*" : ""}`;
  });
  const inputs = [...commandInputs, ...project.targets.fonts.inputs, `{workspaceRoot}/${path}`, `{workspaceRoot}/${compiler}/🔧️toolchain/**/*`, `{workspaceRoot}/${compiler}/📚️bundle/🔒️dependencies.json`, ...libraryInputs, `{workspaceRoot}/🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔣️.json`, `{workspaceRoot}/${javascriptManagerV1.scopeConfigName}`, { externalDependencies: ["pdfjs-dist", "sharp"] }, { runtime: "bun --version" }, { runtime: 'node -p "process.platform.concat(process.arch)"' }];
  const shared = intern(inputs);
  for (const document of catalog.documents) {
    if (!/^[a-z]+(?:-[a-z0-9]+)*$/.test(document.id) || ids.has(document.id) || sources.has(document.texPath) || !["templates", "visualizations"].includes(document.collection)) throw new Error(`Invalid Print document owner: ${document.id}`);
    ids.add(document.id); sources.add(document.texPath);
    const paths = [...new Set([document.texPath, ...document.sources])].map(path => {
      if (!path || path.includes("\\") || path.startsWith("/") || path.split("/").some(part => [".", "..", ""].includes(part))) throw new Error(`Invalid Print source: ${path}`);
      const source = `${product}/${path}`;
      return `{workspaceRoot}/${source}${statSync(join(workspaceRoot, source)).isDirectory() ? "/**/*" : ""}`;
    });
    targets[`build-${document.id}`] = executionTargetV1("source", { executor: DEFAULT_EXECUTOR, cache: true, outputs: [printArtifactNxOutputV1(workspaceRoot,{version:1,kind:"document",mode:"prototype",namespace:"print",id:document.id})], inputs: [...shared, ...paths], dependsOn: ["fonts", "deps-tectonic", "deps-tex", "generate"], options: { cwd: root, command: `repo ${buildPath(relative(root, script))} build ${document.id}`, forwardAllArgs: false } });
    targets[`watch-${document.id}`] = executionTargetV1("source", { executor: DEFAULT_EXECUTOR, cache: false, continuous: true, outputs: [], dependsOn: [`build-${document.id}`], options: { cwd: root, command: `repo ${buildPath(relative(root, script))} watch`, forwardAllArgs: false } });
  }
  for (const [name, collection] of [["build", "templates"], ["build-viz", "visualizations"]]) targets[name] = executionTargetV1("source", { ...project.targets[name], cache: false, outputs: [], dependsOn: catalog.documents.filter(document => document.collection === collection).map(document => `build-${document.id}`) });
  return targets;
}

/** 🔨️ Every concrete Cargo package exposes native leaves even when its authored metadata only defines generators. `build` publishes its deliverables into the compiler store (`native cargo build` never writes `dist/build`), so no leaf declares a workspace output; it queues on the Cargo build lease and may overlap other work; `check` and `test` run Cargo directly and stay `parallelism: false`. */
export async function cargoTargets(root, workspaceRoot, commandInputs,scripts) {
  const manifest = join(workspaceRoot, root, "Cargo.toml");
  if (!existsSync(manifest) || !readToml(manifest).package) return {};
  const script = buildPath(relative(workspaceRoot, projectSourcePathV1(join(LIBRARY_ROOT, "⚡️caching/🦀️cargo/📜️script.ts"))));
  commandInputs ??= [];
  return Object.fromEntries(["build", "check", "test"].map((target) => [target, loaded.targetBuildModes(target, executionTargetV1("native", {
    executor: DEFAULT_EXECUTOR,
    cache: true,
    ...(target === "build" ? {} : { parallelism: false }),
    outputs: [],
    inputs: [target === "test" ? "nativeTestSources" : "nativeSources", target === "test" ? "^nativeTestSources" : "^nativeSources", ...commandInputs],
    options: { cwd: ".", command: `repo ${JSON.stringify(script)} native cargo ${target} --manifest ${JSON.stringify(buildPath(relative(workspaceRoot, manifest)))}` },
  }, target === "test" ? "test" : "production"))]));
}

/** 🧩️ The one target of every plugin and extension crate that builds it: `component` runs exactly that component through the build driver (its Cargo pass
 * restricted to the one package, then describe, receipt, transpile, `wasm-opt`, probe and module) for the playground lanes, tests and tools that load it.
 * It replays from the task cache: the crate's exact Cargo closure, the committed descriptor pair, the Rust toolchain, the pinned Binaryen manifest, the jco
 * and preview2 shim packages and the driver's own import closure are its inputs, and the receipt of the module and model directories it published into the
 * products store is its one restorable output (a hit is verified against the store). Cargo compiles one component at a time, so the target is serial.
 * It is never part of a release graph either: a release realises its Cargo passes as the pass tasks of its own project (`metadata.semio.release.passes[].task`), one per component workspace, with the same driver and the same store receipts.
 * @see ../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
 * @see ../../../🧾️store-receipt/🧬️schema/🔣️.json */
export function componentBuildTargets(root, workspaceRoot) {
  const path = join(workspaceRoot, root, "Cargo.toml");
  if (!existsSync(path)) return {};
  const manifest = readToml(path);
  const modelArguments = generatedCargoComponentModelArgumentsV1(manifest, buildPath(relative(workspaceRoot, path)));
  if (!modelArguments) return {};
  const script = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts", owner = buildPath(join(root, "..", "..")), toolchain = POLICY.toolchains.cargo;
  const binaryen = buildPath(relative(workspaceRoot, projectSourcePathV1(join(LIBRARY_ROOT, "⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🧬️schema/🔣️.json"))));
  return { [generatedCargoComponentTargetV1.name]: withCacheDecision(executionTargetV1("orchestration", {
    executor: DEFAULT_EXECUTOR,
    cache: true,
    parallelism: false,
    metadata: { semio: { orchestrator: true, componentStoreV1: { version: 1 } } },
    dependsOn: ["@semio-tech/os-plugin-describe-rs:build", "@semio-tech/os-plugin-native-transpile-rs:build", "@semio-tech/framework-plugin-web:support", "workspace:deps-wasm-opt"],
    inputs: ["nativeSources", "^nativeSources", { dependentTasksOutputFiles: "**/*" }, `{workspaceRoot}/${owner}/🛂️.descriptor.semio`, `{workspaceRoot}/${owner}/🔣️.json`, `{workspaceRoot}/${binaryen}`, ...toolchain.files.map((file) => `{workspaceRoot}/${file}`), ...toolchain.environment.map((env) => ({ env })), ...toolchain.commands.map((runtime) => ({ runtime })), { externalDependencies: ["@bytecodealliance/jco", "@bytecodealliance/preview2-shim"] }, { runtime: 'node -p "process.platform.concat(process.arch)"' }],
    outputs: [generatedCargoComponentTargetV1.output],
    options: { cwd: ".", command: `repo ${JSON.stringify(script)} component --manifest ${JSON.stringify(buildPath(relative(workspaceRoot, path)))}`, forwardAllArgs: false },
  }), "deterministic", "pure-function-of-inputs"),
  [generatedCargoComponentDescribeTargetV1.name]: withCacheDecision(executionTargetV1("orchestration", {
    executor: DEFAULT_EXECUTOR, cache:false, parallelism:false, outputs:[],
    metadata:{semio:{orchestrator:true,componentStoreV1:{version:1}}},
    dependsOn:["@semio-tech/os-plugin-describe-rs:build","@semio-tech/os-plugin-native-transpile-rs:build","@semio-tech/framework-plugin-web:support","workspace:deps-wasm-opt"],
    inputs:["nativeSources","^nativeSources",{dependentTasksOutputFiles:"**/*",transitive:true}],
    options:{cwd:".",command:`repo ${JSON.stringify(generatedCargoComponentDescribeTargetV1.driver)} ${generatedCargoComponentDescribeTargetV1.command} --manifest ${JSON.stringify(buildPath(relative(workspaceRoot,path)))}`,forwardAllArgs:false},
  }),"side-effecting","mutates-workspace"),
  [generatedCargoComponentModelTargetV1.name]: withCacheDecision(executionTargetV1("orchestration", {
    executor: DEFAULT_EXECUTOR, cache: true, parallelism: false,
    metadata: { semio: { orchestrator: true, componentStoreV1: { version: 1 } } },
    dependsOn: ["@semio-tech/os-plugin-describe-rs:build"],
    inputs: ["nativeSources", "^nativeSources", { dependentTasksOutputFiles: "**/*" }, `{workspaceRoot}/${owner}/🛂️.descriptor.semio`, `{workspaceRoot}/${owner}/🔣️.json`, ...toolchain.files.map((file) => `{workspaceRoot}/${file}`), ...toolchain.environment.map((env) => ({ env })), ...toolchain.commands.map((runtime) => ({ runtime })), { runtime: 'node -p "process.platform.concat(process.arch)"' }],
    outputs: [generatedCargoComponentModelTargetV1.output],
    options: { cwd: ".", command: `repo ${JSON.stringify(modelArguments[0])} ${modelArguments[1]} ${modelArguments[2]} ${JSON.stringify(modelArguments[3])} ${modelArguments[4]} ${modelArguments[5]}`, forwardAllArgs: false },
  }), "deterministic", "pure-function-of-inputs") };
}

/** 🧩️ The crate roots of every plugin and extension component, the crates a release orchestrator's driver compiles. */
export function componentCrateRoots(configFiles, workspaceRoot) {
  return configFiles.filter((path) => !isOpaqueSourcePathV1(path) && path.endsWith("Cargo.toml") && !path.includes("\uFFFD") && !path.includes(".🧬semio") && !path.startsWith("compose/") && !path.startsWith("temp/compose/") && !POLICY.generatedDirectories.some((directory) => path.split("/").includes(directory))).flatMap((path) => {
    return hasGeneratedCargoComponentV1(readToml(join(workspaceRoot, path))) ? [buildPath(dirname(path))] : [];
  }).sort();
}

/** 🚀️ Gives every release orchestrator target (`metadata.semio.release`, a `PipelineV1` declaration) the Nx prerequisites its driver consumes and nothing else:
 * the declared prerequisites (toolchains, catalog generation) and the native generators of every component crate and every job root, all cached at t = 0. The
 * driver compiles only what no graph task realises; every release job and Cargo pass that names its task (`jobs[].task`, `passes[].task`) is its own graph
 * task, and a pass target (`metadata.semio.componentPassV1`, its Cargo workspace manifest) gets the native generators of exactly the component crates below that workspace.
 * @see ../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json */
export function withReleasePipelinePreparation(project, workspaceRoot, contracts, componentRoots, cache = new Map(), closures = new Map()) {
  for (const target of Object.values(project.targets ?? {})) {
    const pipeline = target.metadata?.semio?.release;
    if (!pipeline) continue;
    if (target.metadata.semio.orchestrator !== true || target.cache !== false || !Array.isArray(pipeline.prerequisites) || !Array.isArray(pipeline.jobs)) throw new Error(`Release pipeline must be an uncached orchestrator with prerequisites and jobs: ${project.name}`);
    const roots = [...new Set([...componentRoots, ...pipeline.jobs.map((job) => buildPath(job.root)).filter((root) => existsSync(join(workspaceRoot, root, "Cargo.toml")) && readToml(join(workspaceRoot, root, "Cargo.toml")).package)])];
    const generators = roots.flatMap((root) => nativePreparation(root, workspaceRoot, contracts, false, cache, closures).map((contract) => contract.target));
    target.dependsOn = [...new Set([...(target.dependsOn ?? []), ...pipeline.prerequisites, ...generators])].sort();
  }
  for (const target of Object.values(project.targets ?? {})) {
    const pass = target.metadata?.semio?.componentPassV1;
    if (!pass) continue;
    if (pass.version !== 1 || typeof pass.workspace !== "string" || !pass.workspace.endsWith("Cargo.toml")) throw new Error(`Release component pass must name its Cargo workspace manifest: ${project.name}`);
    const directory = dirname(buildPath(pass.workspace)), roots = componentRoots.filter((root) => directory === "." || root === directory || root.startsWith(`${directory}/`));
    const generators = roots.flatMap((root) => nativePreparation(root, workspaceRoot, contracts, false, cache, closures).map((contract) => contract.target));
    target.dependsOn = [...new Set([...(target.dependsOn ?? []), ...generators])].sort();
  }
  return project;
}

const nativeNamespaces = JSON.parse(readFileSync(new URL("../../../🔌️backends/📋️registry/🔣️.json", import.meta.url), "utf8")).backends.flatMap((row) => (row.nativeCaller ? [row.nativeCaller.namespace] : []));

/** 🚪️ Exposes registered workspace command coordinators without inferring forwarding package scripts.
 * @returns {import("../🟨️.d.mts").GeneratedProjectV1["targets"]} */
export function rootCommandTargets(script) {
  const ts = parserTypescriptV1();
  const source = ts.createSourceFile(script, readFileSync(script, "utf8"), ts.ScriptTarget.Latest, true);
  const targets = {};
  const inspect = (node) => {
    if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression) && node.expression.name.text === "register" && ts.isStringLiteral(node.arguments[0])) {
      const name = node.arguments[0].text;
      if (!["repo", ...nativeNamespaces].includes(name)) targets[name] = executionTargetV1("orchestration", { executor: DEFAULT_EXECUTOR, outputs: [], options: { command: `repo ./📜️script.ts ${name}`, forwardAllArgs: true } });
      inspect(node.expression.expression);
    }
  };
  for (const statement of source.statements) {
    if (!ts.isVariableStatement(statement)) continue;
    for (const declaration of statement.declarationList.declarations) if (declaration.name.getText(source) === "router" && declaration.initializer) inspect(declaration.initializer);
  }
  return targets;
}
