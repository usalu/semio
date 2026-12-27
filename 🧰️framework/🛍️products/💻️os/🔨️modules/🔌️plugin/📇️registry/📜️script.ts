#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runVitest } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧪️vitest/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isMainModuleV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { runToolSyncV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { runtimeCommandNameV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";

/** 📦️ Verifies owner-supplied deployment inventory without compiled component prerequisites. */
class DeploymentContractTestScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await runVitest(this.root, ["./📦️deployment/🧪️tests/📇️inventory/🟦️.ts", ...args], "./🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 🗂️Verifies the owner-declared playground asset contract. */
class AssetContractTestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("test-asset-contract has no arguments");
    const { proveTileProxyAssetCorpusV1, proveTileProxyTransportV1, proveTileAssetMetadataV1 } = await import("./🎮️playground/🖼️assets/🧪️tests/🟦️.ts");
    console.log(`playground-asset-contract: cases=${proveTileProxyAssetCorpusV1()} passed`);
    const artifactRoot = process.env.SEMIO_TEST_ARTIFACT_DIR;
    if (!artifactRoot) throw new Error("test-asset-contract requires a ticket artifact directory");
    await proveTileAssetMetadataV1(artifactRoot);
    await proveTileProxyTransportV1(artifactRoot);
  }
}

/** ⭐️Verifies explicit default policy and removal of all concrete owners. */
class PlaygroundDefaultContractTestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("test-playground-default-contract accepts no arguments");
    const { provePlaygroundDefaultContractV1 } = await import("./🎮️playground/⭐️default/🧪️tests/🟦️.ts");
    console.log(`playground-default-contract: ${await provePlaygroundDefaultContractV1()} vectors passed`);
  }
}

/** 🧾️Verifies distinct source, compiled and deployed component admission. */
class ComponentOwnerContractTestScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("test-component-owners has no arguments");
    const { spawnSync } = await import("node:child_process");
    const result = runToolSyncV1(runtimeCommandNameV1(), ["test", "./🔎️discovery/🧪️tests/🟦️.ts"], { cwd: this.root, stdio: "inherit", env: process.env });
    if (result.error) throw result.error;
    if (result.status !== 0) throw new Error("Component owner contract failed");
  }
}

/** 🧬️ Admits committed semantic source pairs with an independent schema oracle. */
class SemanticSourcePairTestScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("test-semantic-source-pairs accepts no arguments");
    const { runOwnedCommand } = await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts"), { scriptInvocationBudget } = await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
    await runOwnedCommand(process.execPath, ["test", "./🧪️tests/🧬️semantic-source-pairs/🟦️.ts"], this.root, "registry:semantic-source-pairs", scriptInvocationBudget(this.invocation, 120_000), { signal: this.invocation.control.signal });
  }
}

/** 🔁️ Verifies rebuild contribution admission and deletion independence. */
class RebuildContractTestScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("test-rebuild-contract accepts no arguments");
    const { runOwnedCommand } = await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
    const { scriptInvocationBudget } = await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
    await runOwnedCommand(process.execPath, ["test", "./🧪️tests/🔁️rebuild/🟦️.ts"], this.root, "registry-rebuild-contract", scriptInvocationBudget(this.invocation, 120000), { signal: this.invocation.control.signal });
  }
}

/** 🌳️ Verifies artifact-root and subset diagnostics through the native registry loader. */
class TaxonomyContractTestScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("test-taxonomy-contract accepts no arguments");
    const { runOwnedCommand } = await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
    const { findWorkspaceRoot, scriptInvocationBudget } = await import("../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
    const { repoTestArtifactEnvironment } = await import("../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🌿️environment/🧪️test-output/🟦️.ts");
    const env = repoTestArtifactEnvironment(findWorkspaceRoot(), "plugin-registry-taxonomy");
    await runOwnedCommand(process.execPath, ["test", "./🧪️tests/🗿️artifact-root-ownership/🟦️.ts"], this.root, "registry:taxonomy-contract", scriptInvocationBudget(this.invocation, 120_000), { env, signal: this.invocation.control.signal });
  }
}

const router = new ScriptRouter(import.meta.dirname)
  .registerLazy("generate", async () => (await import("./📽️projection/🟦️.ts")).GenerateScript)
  .registerLazy("session", async () => (await import("./🎮️playground/🧭️session/🟦️.ts")).SessionScript)
  .registerLazy("local-site-session", async () => (await import("./🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts")).LocalSiteSessionScript)
  .registerLazy("preview-generated", async () => (await import("./📽️projection/🟦️.ts")).PreviewGeneratedScript)
  .registerLazy("check-generated", async () => (await import("./📽️projection/🟦️.ts")).CheckGeneratedScript)
  .registerLazy("rust-taxonomy-mounts-check", async () => (await import("./🗿️taxonomy-validation/🟦️.ts")).RustTaxonomyMountsCheckScript)
  .registerLazy("plugin-root-ownership-check", async () => (await import("./🗿️taxonomy-validation/🟦️.ts")).PluginRootOwnershipCheckScript)
  .registerLazy("native-catalog-selection-check", async () => (await import("./✅️catalog-verification/🎛️commands/🟦️.ts")).NativeCatalogSelectionCheckScript)
  .registerLazy("catalog-complete", async () => (await import("./✅️catalog-verification/🎛️commands/🟦️.ts")).CatalogCompleteScript)
  .registerLazy("check", async () => (await import("./📽️projection/🟦️.ts")).CheckScript)
  .registerLazy("plan-check", async () => (await import("./🔁️rebuild/🟦️.ts")).RebuildPlanCheckScript)
  .registerLazy("rebuild-all", async () => (await import("./🔁️rebuild/🟦️.ts")).RebuildAllScript)
  .registerLazy("guest-framework-check", async () => (await import("./🔁️rebuild/🟦️.ts")).GuestFrameworkCheckScript)
  .registerLazy("test", async () => (await import("./✅️catalog-verification/🎛️commands/🟦️.ts")).RegistryTestScript)
  .registerLazy("test-catalog-contract", async () => (await import("./✅️catalog-verification/🎛️commands/🟦️.ts")).CatalogContractTestScript)
  .register("test-asset-contract", AssetContractTestScript)
  .register("test-deployment-contract", DeploymentContractTestScript)
  .register("test-rebuild-contract", RebuildContractTestScript)
  .register("test-taxonomy-contract", TaxonomyContractTestScript)
  .register("test-component-owners", ComponentOwnerContractTestScript)
  .register("test-semantic-source-pairs", SemanticSourcePairTestScript)
  .register("test-playground-default-contract", PlaygroundDefaultContractTestScript)
  .registerLazy("new", async () => (await import("./🌳️surface-scaffold/🟦️.ts")).NewScript)
  .registerLazy("surface-schema", async () => (await import("./🧬️surface-schema/🟦️.ts")).SurfaceSchemaScript);
if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original, defaultCommand: "generate" }));
