import {frameworkOsEngineFacetV1} from "../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { repositoryCachePartitionRootDataV1, withRepositoryDevelopmentStateV1, withRepositoryDevelopmentStateTaskV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";

import {frameworkOsViteArtifactInputsV1} from "../../🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";



import {loadDevContribution, resolveDevContributionFile} from "../../🧩️contribution/📥️loading/🟦️.ts";

/** 🧩️ Semantic activation serve owner. */

import {ACTIVATION_RECEIPT_FILE, developmentRuntimeRoot, readActivationReceipt} from "../🟦️.ts";


import {existsSync, mkdirSync} from "node:fs";


import {join} from "node:path";


import { runViteBunxDev, frameworkOsLockedPrefsEnv } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts";
import {BundleScript} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";



import {playgroundCatalog, resolvePlaygroundFilter} from "../../../🔌️plugin/📦️packages/🦀️rust/🏗️build/📋️plan/🟦️.ts";


import {ActivationScript} from "../🏃️execution/🟦️.ts";

import {reportServeStagedModuleFreshness} from "../🔍️freshness/🟦️.ts";

import {withDevLocalHubSessionV1} from "../../🚀️local-hub/🎫️session/🟦️.ts";
import {currentAgentSessionV1} from "../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import {moduleDirectoryName} from "../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import {runtimeCatalogBuildInventoryV1} from "../../../🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import {builtPluginModulesRootIn} from "../🟦️.ts";
import {awaitTcpReady} from "../🩺️readiness/🟦️.ts";
import {allocateServeInstancePortV1,claimServeInstanceV1,publishServeInstanceLeaseV1,releaseServeInstanceV1,seedServeInstanceV1,serveInstanceDataDirectoryV1,serveInstanceNeedsLocalDataV1,serveInstanceEnvironmentV1,serveInstanceLayoutV1,type ServeInstanceLeaseV1} from "../🪪️instance/🟦️.ts";






class ServeScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    return this.serve(args);
  }

  async runWithLazyPuzzle(args: string[], channel: Readonly<{name:string;endpoint:string;secret:string}>): Promise<void> {
    const {requireLazyPuzzleChannelV1} = await import("../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🕸️lazy/🏭️puzzle/🟦️.ts");
    requireLazyPuzzleChannelV1(channel, this.invocation);
    return this.serve(args, channel);
  }

  private async serve(args: string[], lazyPuzzle?: Readonly<{name:string;endpoint:string;secret:string}>): Promise<void> {
    const [variant, renderer, selectedProfile, ...serverArgs] = args;
    if (!variant || renderer !== "react" || (selectedProfile !== "prototype" && selectedProfile !== "release")) throw new Error("serve <variant> react <prototype|release> [server options]");
    const profile = selectedProfile as "prototype" | "release", runtime = developmentRuntimeRoot(this.repoRoot, variant, profile, "react");
    const receiptRoot = join(runtime, "activation");
    if (!existsSync(join(receiptRoot, ACTIVATION_RECEIPT_FILE))) {
      await new ActivationScript(this.root, this.repoRoot, this.invocation).run([variant, "react", profile]);
    }
    let receipt = readActivationReceipt(receiptRoot);
    if (receipt.variant !== variant || receipt.profile !== profile) throw new Error("Server activation identity mismatch");
    const selected = playgroundCatalog().find(row => row.variant === variant);
    if(!selected)throw Error("Declared playground variant required");
    const hostId = selected.pluginId;
    if (!receipt.plugins.some((row) => row.pluginId === hostId)) {
      await new ActivationScript(this.root, this.repoRoot, this.invocation).run([variant, "react", profile]);
      receipt = readActivationReceipt(receiptRoot);
    }
    void reportServeStagedModuleFreshness(variant, "react", profile, runtime, receipt);
    const resolved = resolvePlaygroundFilter(variant);
    const contribution = loadDevContribution(this.repoRoot, resolved);
    const facet = frameworkOsEngineFacetV1(contribution?.browserSessionFactories ?? []);
    if (lazyPuzzle && (variant !== "s" || facet !== "play")) throw Error("Declared s Puzzle browser factory required");
    const owner = currentAgentSessionV1().id, layout = serveInstanceLayoutV1(this.repoRoot, owner, variant, profile), port = /^[1-9][0-9]{3,4}$/u.test(process.env.S_OS_PORT ?? "") ? Number(process.env.S_OS_PORT) : await allocateServeInstancePortV1(), host = process.env.DEVCONTAINER === "true" ? "0.0.0.0" : "127.0.0.1";
    const lease: ServeInstanceLeaseV1 = { version: 1, owner, variant, profile, pid: process.pid, port, origin: `http://${host}:${port}`, state: "starting", startedAtMs: Date.now() };
    const claim = claimServeInstanceV1(layout, lease);
    if (claim.role === "running") { console.log(`[dev] ${variant} ${profile} is already served for agent ${owner} at ${claim.lease.origin} (pid ${claim.lease.pid})`); return; }
    const release = (): void => releaseServeInstanceV1(layout, process.pid);
    process.once("exit", release);
    try {
    const modules = runtimeCatalogBuildInventoryV1().moduleDirectories;
    console.log(`[dev] checking ${receipt.plugins.length} component packages for this instance`);
    const staged = await seedServeInstanceV1(layout, { sourceModuleRoot: builtPluginModulesRootIn(this.repoRoot, profile), sourceExtensionsRoot: join(runtime, "extensions"), sourceReceipt: receipt, directoryName: pluginId => moduleDirectoryName(pluginId, modules), signal: this.invocation.control.signal });
    console.log(`[dev] instance ${layout.root}: ${staged.filter(row => row.changed).length} of ${staged.length} components staged`);
    void awaitTcpReady(host, port, { deadlineMs: 600_000, intervalMs: 250 }).then(outcome => { if (outcome === "ready") { publishServeInstanceLeaseV1(layout, { ...lease, state: "serving" }); console.log(`[dev] serving ${variant} for agent ${owner} at ${lease.origin}`); } });
    const phase=scriptCompilerAdmissionControlV1(this.invocation,`vite:serve:${variant}:${layout.ownerKey}`,0);
    const localOnly=process.env.S_LOCAL_ONLY==="1"||process.env.S_LOCAL_ONLY==="true";
    await withDevLocalHubSessionV1(this.invocation,phase,{localOnly,...(process.env.S_HUB_URL?{hubUrl:process.env.S_HUB_URL}:{}),...(contribution?.localHub?{provider:contribution.localHub}:{})},async(hub,actualPhase,persistentDirectory)=>{
    const localHubEnv={S_HUB_URL:"",...hub?.environment};
    const serve = async (control: typeof actualPhase, dataDir?: string) => {
      await runViteBunxDev(this.invocation,control, this.root, serverArgs, {runtimeChannels:[...(hub?.runtimeChannels??[]),...(lazyPuzzle?[lazyPuzzle]:[])], artifactInputs: frameworkOsViteArtifactInputsV1(repositoryCachePartitionRootDataV1(this.repoRoot, "products"), {version:1,mode:profile,renderer:"react",command:"serve",engines:lazyPuzzle?"renderer":facet}), configLoader: "native", config: contribution ? resolveDevContributionFile(this.repoRoot, contribution.viteConfig, contribution.ownerRoot) : "../../🏗️builder/🌐️vite/🟦️.ts", defaultPort: String(port), fixedPort: true, env: { SEMIO_PLUGIN: variant, SEMIO_RENDERER: renderer, SEMIO_BUILD_MODE: profile === "release" ? "release" : "prototype", SEMIO_BRAND: resolved.brand ?? "", VITE_SEMIO_PLUGIN: variant, VITE_SEMIO_RENDERER: renderer, VITE_SEMIO_APP_ID: resolved.appId ?? "", ...frameworkOsLockedPrefsEnv(), ...localHubEnv, ...serveInstanceEnvironmentV1(layout), ...(dataDir === undefined ? {} : { S_DATA_DIR: dataDir }) } });
    };
    if (!serveInstanceNeedsLocalDataV1({ profile, connected: hub !== null, dataDir: process.env.S_DATA_DIR, localOnly, hubUrl: process.env.S_HUB_URL })) return serve(actualPhase);
    const serveLocal = async (directory: string, control: typeof actualPhase) => { const dataDir = serveInstanceDataDirectoryV1(directory, layout); mkdirSync(dataDir, { recursive: true }); await serve(control, dataDir); };
    if (persistentDirectory !== undefined) return serveLocal(persistentDirectory, actualPhase);
    return withRepositoryDevelopmentStateV1(this.invocation,actualPhase,(state,stateControl)=>withRepositoryDevelopmentStateTaskV1(state,this.invocation,stateControl,facts=>serveLocal(facts.directory,facts.control)));
    });
    } finally { release(); }
  }
}

export { ServeScript };
