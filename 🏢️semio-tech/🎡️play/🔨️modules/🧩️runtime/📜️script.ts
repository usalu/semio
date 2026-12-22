#!/usr/bin/env repo
import {scriptCompilerAdmissionControlV1} from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {frameworkOsViteArtifactInputsV1} from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { repositoryCachePartitionRootV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {readBuildMode} from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { receiveScriptProcessInvocation } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { spawn, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { BundleScript, ScriptRouter } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { serveVite, closeServiceSession, openServiceSession, publishServiceReady, readServiceSession } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts";
import { PLAY_RUNTIME_TARGETS, playRuntimeComponentIds, playRuntimeModuleLayout, playScopeTargets } from "./🟦️.ts";
import {playFlowSelectionV1} from "./🌊️flow/🟦️.ts";
import { PLAY_SELECTION_RULES, selectPlayScopeV1, type PlaySelectionV1 } from "../🎯️selection/🟦️.ts";
import { activationTargetV1, parseChangedPathsV1, playSelectionGraphOfV1, runActivationsV1 } from "../🎯️selection/🔌️adapters/🟦️.ts";
import { EXTENSION_TARGETS, PLUGIN_BUILD_TARGETS } from "@semio-tech/s-dev-catalog-ts/generated/plugins";
import { componentOwnerRootV1 } from "@semio-tech/plugin-registry/deployment";
import { PLAY_RUNTIME_PANES } from "./📇️catalog/🟦️.ts";
import { playActivationLanes, readPlayActivation } from "./♻️activation/🟦️.ts";
import { playE2eInvocationPid, playE2eServiceV1 } from "./🧪️e2e/🟦️.ts";
import { builtPluginModulesRootIn } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/♻️activation/🟦️.ts";

/** 🎡️ Verifies every runtime component the outer preparation graph staged into the one plugin-modules root. */
class PreparationScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("prepare accepts no arguments");
    const moduleRoot = builtPluginModulesRootIn(this.repoRoot,readBuildMode(process.env.SEMIO_BUILD_MODE));
    const { pluginModuleDirNames, extensionModuleDirNames } = playRuntimeModuleLayout();
    for (const name of [...pluginModuleDirNames.slice(2), ...extensionModuleDirNames]) {
      const directory = join(moduleRoot, name), marker = JSON.parse(readFileSync(join(directory, ".semio-artifact.json"), "utf8"));
      if (!Array.isArray(marker.files) || !marker.files.includes("🌉️bridge.js") || !marker.files.includes("🔣️.json") || marker.files.some((file: string) => !existsSync(join(directory, file)))) throw new Error(`Incomplete play runtime component: ${name}`);
    }
    console.log(`Prepared play: ${PLAY_RUNTIME_PANES.length} panes, ${pluginModuleDirNames.length - 2 + extensionModuleDirNames.length} components`);
  }
}

/** 📡️ Validates the host-lane activation after its prerequisites have completed. */
class ActivationScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Play activation accepts no arguments");
    const { receipt } = readPlayActivation(this.repoRoot);
    console.log(`Activated play dev: ${receipt.plugins.length} completed components for ${PLAY_RUNTIME_PANES.length} panes`);
  }
}

/** 🖥️ Serves completed runtime artifacts for the lifetime owned by the build tool. */
class ServeScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Play serving accepts no arguments");
    const scope = process.env.SEMIO_TECH_PLAY_SCOPE;
    readPlayActivation(this.repoRoot, scope);
    const root = resolve(this.root, "../.."), controller = new AbortController();
    const interrupt = (): void => { process.exitCode = 130; controller.abort(); }, terminate = (): void => { process.exitCode = 143; controller.abort(); };
    process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
    try {
      await serveVite({control:scriptCompilerAdmissionControlV1(this.invocation,"vite:entry",0), invocation: this.invocation, mode: readBuildMode(process.env.SEMIO_BUILD_MODE), artifactInputs: frameworkOsViteArtifactInputsV1(repositoryCachePartitionRootV1(this.repoRoot, "products"), {version:1,mode:readBuildMode(process.env.SEMIO_BUILD_MODE),renderer:"react",command:"serve",engines:scope === undefined ? "play" : "renderer",...playFlowSelectionV1(playScopeTargets(scope))}), root, config: join(root, "🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", host: process.env.DEVCONTAINER === "true" ? "0.0.0.0" : "127.0.0.1", port: Number(process.env.SEMIO_TECH_PLAY_PORT ?? 6033), signal: this.invocation.control.signal, ready: url => console.log(`Play ready: ${url}`) });
    } finally { process.removeListener("SIGINT", interrupt); process.removeListener("SIGTERM", terminate); }
  }
}

/** 🎯️ The changed paths named by `--changed <path...>`, `--journal <file>` or, with neither, the working tree as `git status` lists it (read only). */
function changedPathsOf(repoRoot: string, args: readonly string[]): readonly string[] {
  const journal = args.indexOf("--journal"), changed = args.indexOf("--changed");
  if (journal >= 0) return parseChangedPathsV1(readFileSync(resolve(repoRoot, args[journal + 1] ?? ""), "utf8"), false);
  if (changed >= 0) return args.slice(changed + 1).filter(value => !value.startsWith("--"));
  const status = spawnSync("git", ["status", "--porcelain=v1", "-z"], { cwd: repoRoot, encoding: "utf8", maxBuffer: 1 << 28 });
  if (status.status !== 0) throw new Error("git status failed; pass --changed <path...> or --journal <file>");
  return parseChangedPathsV1(status.stdout, true);
}

/** 🎯️ The selection of the real play graph and the activation targets it needs: the union target for every pane, otherwise one lane target per merged lane. */
function planOf(repoRoot: string, args: readonly string[]): { readonly selection: PlaySelectionV1; readonly targets: readonly string[] } {
  const graph = playSelectionGraphOfV1(PLAY_RUNTIME_TARGETS.map(row => ({ variant: row.variant, components: playRuntimeComponentIds([row]) })), [...PLUGIN_BUILD_TARGETS, ...EXTENSION_TARGETS].map(row => ({ id: row.pluginId, ownerRoot: componentOwnerRootV1(row.cratePath) })));
  const selection = selectPlayScopeV1(changedPathsOf(repoRoot, args), graph);
  const scope = selection.scope ?? (selection.kind === "none" ? PLAY_SELECTION_RULES.shellVariant : null);
  return { selection, targets: scope === null ? ["@semio-tech/semio-tech-play:activate-prototype"] : playActivationLanes(playScopeTargets(scope)).map(activationTargetV1) };
}

/** 🎯️ Prints the selection and its activation targets as JSON. */
class SelectScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    console.log(JSON.stringify(planOf(this.repoRoot, args), null, 2));
  }
}

/** 🚀️ Activates only the lanes the changed files need (two at a time), then serves the grid scoped to them. */
class ServeChangedScript extends ServeScript {
  async run(args: string[]): Promise<void> {
    const { selection, targets } = planOf(this.repoRoot, args), signal = this.invocation.control.signal;
    console.log(`Play selection: ${selection.kind} ${selection.variants.join(", ")} through ${targets.length} activation target(s)`);
    const result = await runActivationsV1(targets, target => new Promise<number>(done => spawn("repo", ["run", target], { cwd: this.repoRoot, stdio: "inherit", signal }).on("error", () => done(1)).on("close", code => done(code ?? 1))), 2, () => signal.aborted);
    if (result.failed !== null) throw new Error(`Play activation failed: ${result.failed}`);
    if (result.cancelled) return;
    const scope = selection.scope ?? (selection.kind === "none" ? PLAY_SELECTION_RULES.shellVariant : undefined);
    if (scope === undefined) delete process.env.SEMIO_TECH_PLAY_SCOPE; else process.env.SEMIO_TECH_PLAY_SCOPE = scope;
    await super.run([]);
  }
}

/** 🆕️ Prepares an invocation-specific E2E generation after its runtime and browser prerequisites. */
class PrepareTestScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Play E2E preparation accepts no arguments");
    const scope = process.env.SEMIO_TECH_PLAY_SCOPE;
    readPlayActivation(this.repoRoot, scope);
    const service = playE2eServiceV1(this.repoRoot, scope);
    const session = await openServiceSession(service.root, service.owner, playE2eInvocationPid(process.env));
    console.log(`Prepared play E2E service ${session.id}`);
  }
}

/** 🧪️ Owns the isolated E2E listener and announces its prepared generation over HTTP; frozen (no file watching) so concurrent edits never restart it mid-suite. */
class ServeTestScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Play E2E serving accepts no arguments");
    const scope = process.env.SEMIO_TECH_PLAY_SCOPE, service = playE2eServiceV1(this.repoRoot, scope), sessionRoot = service.root, session = readServiceSession(sessionRoot, service.owner, playE2eInvocationPid(process.env));
    const root = resolve(this.root, "../.."), controller = new AbortController();
    const interrupt = (): void => { process.exitCode = 130; controller.abort(); }, terminate = (): void => { process.exitCode = 143; controller.abort(); };
    process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
    try {
      readPlayActivation(this.repoRoot, scope);
      process.env.SEMIO_TECH_PLAY_FROZEN = "true";
      await serveVite({control:scriptCompilerAdmissionControlV1(this.invocation,"vite:entry",0), invocation: this.invocation, mode: readBuildMode(process.env.SEMIO_BUILD_MODE), artifactInputs: frameworkOsViteArtifactInputsV1(repositoryCachePartitionRootV1(this.repoRoot, "products"), {version:1,mode:readBuildMode(process.env.SEMIO_BUILD_MODE),renderer:"react",command:"serve",engines:scope === undefined ? "play" : "renderer",...playFlowSelectionV1(playScopeTargets(scope))}), root, config: join(root, "🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", host: "127.0.0.1", port: 0, signal: this.invocation.control.signal, session, ready: async url => { await publishServiceReady(sessionRoot, session, url, controller.signal); console.log(`Play E2E ready: ${url}`); } });
    } finally { process.removeListener("SIGINT", interrupt); process.removeListener("SIGTERM", terminate); await closeServiceSession(sessionRoot, session); }
  }
}

const router = new ScriptRouter(import.meta.dir).register("prepare", PreparationScript).register("activate", ActivationScript).register("serve", ServeScript).register("select", SelectScript).register("serve-changed", ServeChangedScript).register("prepare-test", PrepareTestScript).register("serve-test", ServeTestScript);
if (import.meta.main) await receiveScriptProcessInvocation(process.env, original => (router).run(process.argv.slice(2), original));
