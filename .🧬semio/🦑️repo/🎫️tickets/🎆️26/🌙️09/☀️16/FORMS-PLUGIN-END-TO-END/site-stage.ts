/** 🪜️ Runs a declared stage under the repo owner invocation. Use `APP` to select an explicit checkout. */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const APP = resolve(process.env.APP ?? process.cwd());
const configuration = process.env.SEMIO_BUILD_MODE ?? "release";
if (configuration !== "release" && configuration !== "prototype") throw Error("Expected a release or prototype stage");
const check = process.argv[2] === "--native-check";
const [folder, script, ...args] = process.argv.slice(check ? 3 : 2);
if (!folder || !script) throw Error("site-stage.ts <folder> <script> [arguments…]");
const load = <T>(path: string): Promise<T> => import(join(APP, path)) as Promise<T>;
const framework = "🧰️framework/", library = framework + "🛍️products/🦑️repo/🔨️modules/📚️library/";
const inference = library + "🏗️build/🕸️graph/📥️inference/";
const { withHostPlatformOutputsV1 } = await load<any>(library + "🏗️build/🎯️host-platform/🟦️.ts");
if (check) {
  await load(inference + "🟨️.mjs");
  const scripts = await load<any>(inference + "🧭️script-inputs/🟨️.mjs"), { reachesNativeCommandDriverV1 } = await load<any>(inference + "🧱️project-assembly/🟨️.mjs");
  const closures = scripts.closureApiV1(scripts.createScriptInputCache({ workspaceRoot: APP }), APP);
  const sources = await closures.nativeTargetCommandInputs({ executor: "repo:script", options: { cwd: folder!, command: script! } }, undefined, folder!);
  process.exit(await closures.some(sources, ["/🏃️process/🧪️testing/🦀️cargo/", "/🏃️process/📦️artifacts/🏗️native-build/", "/🏃️process/📦️artifacts/🕸️wasm-build/"]) || reachesNativeCommandDriverV1(sources) ? 10 : 11);
}

const words = (command: string): string[] => [...command.replaceAll("{hostPlatform}", process.platform).matchAll(/"([^"]*)"|'([^']*)'|(\S+)/gu)].map(match => match[1] ?? match[2] ?? match[3]!);
function* manifests(directory: string): Generator<string> {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    if (entry.isDirectory() && !entry.name.startsWith(".") && !["node_modules", "target", "dist"].includes(entry.name)) yield* manifests(join(directory, entry.name));
    else if (entry.name === "📋️project.json") yield join(directory, entry.name);
  }
}
function plannedTasks() {
  const path = resolve(APP, folder!, script!), found = [];
  for (const top of ["🧰️framework", "🏢️semio-tech", "✏️s", "🌎️hub"]) for (const file of manifests(join(APP, top))) {
    const project = JSON.parse(readFileSync(file, "utf8")), root = relative(APP, resolve(file, ".."));
    for (const [target, authored] of Object.entries<any>(project.targets ?? {})) {
      const declared = authored.metadata?.semio?.hostPlatformOutputsV1 ? withHostPlatformOutputsV1(authored, process.platform) : authored;
      if (declared.executor !== "repo:script" || typeof declared.options?.command !== "string") continue;
      const [program, source, ...fixed] = words(declared.options.command), cwd = resolve(APP, (declared.options.cwd ?? root).replaceAll("{projectRoot}", root).replaceAll("{workspaceRoot}", "."));
      if (program !== "repo" || resolve(cwd, source ?? "") !== path || fixed.some((word, index) => args[index] !== word)) continue;
      if (args.length !== fixed.length && declared.options.forwardAllArgs === false) continue;
      found.push({ project: project.name as string, target, root, cwd, declared, nativeRoot: (project.metadata?.nativeRoot ?? root) as string, fixed: fixed.length });
    }
  }
  const best = Math.max(...found.map(task => task.fixed));
  return found.filter(task => task.fixed === best);
}

const routing = await load<typeof import("../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")>(framework + "🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { withRootCommandCapacityV1 } = await load<any>(library + "🏗️build/🌡️host-capacity/🟦️.ts");
const { createBuildBootstrapCapabilitiesV1 } = await load<any>(library + "🏗️build/📥️caller/📤️child/🟦️.ts");
const { readDefaultBuildCliPolicyV1 } = await load<any>(library + "🏗️build/📜️script.ts");
const { issueRepositoryScriptProvidersV1 } = await load<any>(library + "🏃️process/🔌️providers/🟦️.ts");
const { workspaceCallerV1 } = await load<any>(library + "⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟦️.ts");
const { canonicalArchitectureEnvironment } = await load<any>(library + "⚡️caching/🦀️cargo/🌿️environment/🟦️.ts");
const receipts = await load<any>(library + "🏗️build/🧾️store-receipt/🟨️.mjs");
const { issueBuildTaskEnvironmentV1 } = await load<any>(library + "🏗️build/📥️caller/🟦️.ts");
const { bindBuildCommandV1, declaredNativeOwnerCommandV1 } = await load<any>(library + "🏗️build/📤️arguments/🟨️.mjs");

async function execution(task: ReturnType<typeof plannedTasks>[number]) {
  const { command, forwardAllArgs = true } = task.declared.options, cwd = relative(APP, task.cwd) || ".", kind = task.declared.metadata?.semio?.execution?.kind;
  const plain = { kind: "command", command, cwd, forwardAllArgs };
  if (kind === "source" || kind === "orchestration" || task.declared.metadata?.semio?.orchestrator === true || !existsSync(join(APP, task.nativeRoot, "Cargo.toml"))) return plain;
  if (kind !== "native") {
    const code = await Bun.spawn(["repo", import.meta.path, "--native-check", cwd, command], { cwd: APP, stdio: ["ignore", "inherit", "inherit"] }).exited;
    if (code !== 10 && code !== 11) throw Error(`Native driver check failed with ${code}`);
    if (code === 11) return plain;
  }
  const manifest = task.nativeRoot === "." ? "Cargo.toml" : `${task.nativeRoot}/Cargo.toml`, bound = bindBuildCommandV1(command, APP, cwd, task.root, []).command;
  const driver = library + "⚡️caching/🦀️cargo/📜️script.ts";
  return { kind: "command", cwd: ".", forwardAllArgs, ownerArguments: true, nativeOwnerCommand: declaredNativeOwnerCommandV1(manifest, cwd, bound),
    command: `repo ${JSON.stringify(driver)} native owner-command --manifest ${JSON.stringify(manifest)} --cwd ${JSON.stringify(cwd)} -- ${bound}` };
}

const tasks = plannedTasks();
if (tasks.length > 1) throw Error("Ambiguous planned task: " + tasks.map(task => task.project + ":" + task.target).join(", "));
const task = tasks[0], configured = task?.declared.configurations?.[configuration];
process.env.SEMIO_BUILD_TOOL = "nx";
issueRepositoryScriptProvidersV1(process.env);
console.log(`STAGE ${task ? `task ${task.project}:${task.target}` : "no planned task: plain workspace caller"} at ${new Date().toTimeString().slice(0, 8)}`);

process.exitCode = await withRootCommandCapacityV1(`root:stage ${task ? task.project + ":" + task.target : script}`, async (capacity: Record<string, string>) => {
  const capabilities = task ? await createBuildBootstrapCapabilitiesV1(APP, ["repo", "run", `${task.project}:${task.target}`, `--configuration=${configuration}`], process.env) : workspaceCallerV1(APP, process.env);
  const envelope = routing.createScriptProcessEnvelope(readDefaultBuildCliPolicyV1(process.env), capabilities, Date.now());
  return routing.withScriptProcessEnvelope(envelope, invocation => routing.withScriptInvocationCapacityV1(invocation, capacity, async () => {
    const declaration = task && { workspaceRoot: APP, projectRoot: task.root, target: task.target, outputs: task.declared.outputs };
    const issued = declaration ? receipts.issueStoreReceiptV1(declaration) : {}, startedAtMs = Date.now();
    const environment = {
      ...canonicalArchitectureEnvironment(APP, process.env), ...task?.declared.options.env, ...configured?.env, ...capacity, ...issued,
      ...task && { SEMIO_TASK_PROJECT: task.project, SEMIO_TASK_TARGET: task.target, SEMIO_TASK_CONFIGURATION: configuration },
    };
    const planned = task && await execution(task);
    if (planned) console.log(`STAGE ${"nativeOwnerCommand" in planned ? "native owner command" : "build caller"}`);
    const extra = args.slice(task?.fixed ?? 0);
    const argv = !planned ? ["repo", script!, ...args] : [...words(planned.command), ..."nativeOwnerCommand" in planned ? [] : extra];
    const child = Bun.spawn(argv, {
      cwd: planned ? resolve(APP, planned.cwd) : resolve(APP, folder!),
      env: planned ? issueBuildTaskEnvironmentV1(APP, invocation, planned, extra, { ...process.env, ...environment }) : routing.scriptInvocationEnvironment(invocation, environment), stdio: ["ignore", "inherit", "inherit"] });
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const) process.on(signal, () => child.kill(signal));
    const code = await child.exited;
    if (declaration) await receipts.settleStoreReceiptV1(declaration, issued, { succeeded: code === 0, startedAtMs });
    return code;
  }));
});
