/** 🔄️ Exercises two trusted publications against one running native Hub. */
import { createHash } from "node:crypto";
import { strict as assert } from "node:assert";
import { setTimeout as delay } from "node:timers/promises";
import { checkResourceLeaseControl } from "@semio-tech/process/leases";
import type { CompilerAdmissionControl } from "@semio-tech/process/compiler-capacity";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { BundleScript } from "@semio-tech/process/routing";
import { decodeTrustedPluginModuleBundleV1, validateTrustedPluginModuleIndexV1 } from "@semio-tech/plugin-registry/deployment/schema";
import { assertLiveStdioCatalogIndexV1, retiredCatalogModulesV1 } from "./📋️index/🟦️.ts";
import { startHub } from "../../🤝️integration-harness/🟦️.ts";
import { TRUSTED_CATALOG_READINESS_STALL_BOUND_MS, withBuiltLocalHubHostV1, withLocalHubHostTaskV1, type LocalHubHostV1 } from "../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { withRetainedMaterializedTrustedCatalogBundleV1 } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import { trustedBootstrapSelectPackages, type TrustedBootstrapPackageSpecV1 } from "../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";

import { selectMountedTrustedCatalogV1 } from "./📋️index/selection.ts";

type MountedCheck = (hubOrigin: string, index: ReturnType<typeof validateTrustedPluginModuleIndexV1>, signal: AbortSignal) => Promise<void>;

export const LIVE_STDIO_CATALOG_SELECTIONS = [
  "gis,stdio,stdio-binary,stdio-image,stdio-media,stdio-mesh,stdio-pdf,stdio-text",
  "cad,gis,stdio,stdio-bim,stdio-cad,stdio-documents,stdio-office,stdio-semio,stdio-video",
] as const;

/** 🧪️ Requires a retained-source Host and two distinct valid, verified selections. */
export async function proveLiveTrustedCatalogRotation(host: LocalHubHostV1, control: CompilerAdmissionControl, first: readonly TrustedBootstrapPackageSpecV1[], second: readonly TrustedBootstrapPackageSpecV1[], mountedCheck?: MountedCheck): Promise<string | undefined> {
  const mountedSelection = mountedCheck ? await selectMountedTrustedCatalogV1(host, control) : undefined;
  const initial = await withRetainedMaterializedTrustedCatalogBundleV1(host, control, first, async (_receipt, _phase, publishFirst) => publishFirst());
  return withLocalHubHostTaskV1(host, control, async context => {
      const hub = await startHub({ repoRoot: context.workspace, dataDir: context.dataRoot, binaryPath: context.binaryPath, adminToken: "", readyTimeoutMs: TRUSTED_CATALOG_READINESS_STALL_BOUND_MS, env: Object.fromEntries(Object.entries(context.environment).filter((entry): entry is [string, string] => typeof entry[1] === "string")) });
      try {
        const modulesRoute = hub.baseUrl + "/trusted-catalog/plugin-modules";
        const request = (url: string, phase: CompilerAdmissionControl) => {
          checkResourceLeaseControl(phase);
          return fetch(url, { signal: AbortSignal.any([phase.signal, AbortSignal.timeout(5_000)]) });
        };
        const index = async (phase: CompilerAdmissionControl) => {
          const response = await request(modulesRoute, phase);
          if (response.status === 503) return null;
          assert.equal(response.status, 200);
          assert.equal(response.headers.get("cache-control"), "no-store");
          return validateTrustedPluginModuleIndexV1(await response.json());
        };
        const awaitGeneration = async (expected: string, selection: readonly TrustedBootstrapPackageSpecV1[], phase: CompilerAdmissionControl) => {
          const deadline = Date.now() + TRUSTED_CATALOG_READINESS_STALL_BOUND_MS;
          while (Date.now() < deadline) {
            checkResourceLeaseControl(phase);
            const observed = await index(phase);
            if (observed?.generationId === expected) {
              assertLiveStdioCatalogIndexV1(observed, selection);
              return observed;
            }
            await delay(100, undefined, { signal: phase.signal });
          }
          throw new Error("running Hub did not admit the expected trusted catalog generation");
        };
        const original = await awaitGeneration(initial.generationId, first, control);
        const probeModule = async (entry: typeof original.modules[number], status: 200 | 404, phase: CompilerAdmissionControl) => {
          const manifestUrl = modulesRoute + "/" + entry.bundleSha256;
          const entryUrl = manifestUrl + "/" + entry.entry.split("/").map(encodeURIComponent).join("/");
          const manifest = await request(manifestUrl, phase);
          assert.equal(manifest.status, status, entry.pluginId + " manifest");
          const file = await request(entryUrl, phase);
          assert.equal(file.status, status, entry.pluginId + " entry");
          if (status === 404) {
            await manifest.body?.cancel();
            await file.body?.cancel();
            return;
          }
          const manifestBytes = new Uint8Array(await manifest.arrayBuffer());
          assert.equal(createHash("sha256").update(manifestBytes).digest("hex"), entry.bundleSha256);
          const bundle = decodeTrustedPluginModuleBundleV1(manifestBytes, entry);
          const entryFile = bundle.files.find(candidate => candidate.path === entry.entry);
          assert(entryFile, entry.pluginId + " entry file must be in its manifest");
          assert.equal(createHash("sha256").update(Buffer.from(await file.arrayBuffer())).digest("hex"), entryFile.sha256);
        };
        for (const entry of original.modules) await probeModule(entry, 200, control);
        const published = await withRetainedMaterializedTrustedCatalogBundleV1(host, control, second, async (_nextReceipt, nextPhase, publishSecond) => {
          const next = await publishSecond();
          assert.notEqual(next.generationId, initial.generationId, "two distinct catalog generations are required");
          const current = await awaitGeneration(next.generationId, second, nextPhase);
          const currentDigests = new Set(current.modules.map(entry => entry.bundleSha256));
          for (const entry of current.modules) await probeModule(entry, 200, nextPhase);
          for (const entry of retiredCatalogModulesV1(original.modules, currentDigests)) await probeModule(entry, 404, nextPhase);
          return current;
        });
        if (mountedCheck && mountedSelection) {
          const full = await withRetainedMaterializedTrustedCatalogBundleV1(host, control, mountedSelection, async (_receipt, phase, publishFull) => {
            const next = await publishFull();
            assert.notEqual(next.generationId, published.generationId, "full mounted catalog requires a distinct generation");
            const current = await awaitGeneration(next.generationId, mountedSelection, phase);
            for (const entry of current.modules) await probeModule(entry, 200, phase);
            return current;
          });
          await mountedCheck(hub.baseUrl, full, control.signal);
          return full.generationId;
        }
      } finally {
        await hub.stop();
      }
  });
}

/** 🧪️ Runs the live rotation against two repository-authored trusted selections. */
export class LiveTrustedCatalogCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments[0] === "--mounted-native") {
      const { runNativeMountedCatalogCheck } = await import("./🧊️native/🟦️.ts");
      return runNativeMountedCatalogCheck(this.invocation, segments.slice(1));
    }
    const combined = segments[0] === "--mounted-all";
    const mounted = combined || segments[0] === "--mounted-play";
    const mountedFailures: unknown[] = [];
    const browser = segments[1]?.startsWith("--browser-executable=") ? segments[1].slice("--browser-executable=".length) : undefined;
    if (segments.length && (!mounted || segments.length > 2 || segments.length === 2 && !browser)) throw new Error("usage: live-trusted-catalog-check [(--mounted-play | --mounted-all) [--browser-executable=<path>] | --mounted-native]");
    const control = scriptCompilerAdmissionControlV1(this.invocation, "hub:live-trusted-catalog", 0);
    const recordBrowserFailure = (error: unknown, signal: AbortSignal) => {
      if (!combined) throw error;
      signal.throwIfAborted();
      console.error("Mounted browser group checks failed", error);
      mountedFailures.push(error);
    };
    let play: typeof import("./🌐️play/🟦️.ts") | undefined;
    let executablePath: string | undefined;
    if (mounted) {
      try {
        play = await import("./🌐️play/🟦️.ts");
        const { prepareMountedChromiumV1 } = play;
        executablePath = await prepareMountedChromiumV1(this.repoRoot, control.signal, browser);
      } catch (error) {
        recordBrowserFailure(error, control.signal);
      }
    }
    const mountedCheck: MountedCheck | undefined = mounted ? async (origin, index, signal) => {
      if (!play || !executablePath) return;
      try {
        await play.proveMountedPluginGroupsV1(this.repoRoot, origin, index, signal, executablePath);
      } catch (error) {
        recordBrowserFailure(error, signal);
      }
    } : undefined;
    const [first, second] = LIVE_STDIO_CATALOG_SELECTIONS;
    await withBuiltLocalHubHostV1(this.invocation, control, async (host, context) => {
      const generationId = await proveLiveTrustedCatalogRotation(host, context.control, trustedBootstrapSelectPackages(first), trustedBootstrapSelectPackages(second), mountedCheck);
      if (!combined) return;
      assert(generationId, "The mounted catalog must be verified before protected native launch");
      context.control.signal.throwIfAborted();
      console.log("Starting the protected native group check on catalog generation " + generationId);
      try {
        const { provePublishedNativeMountedCatalogV1 } = await import("./🧊️native/🟦️.ts");
        await provePublishedNativeMountedCatalogV1(host, context.control, generationId);
      } catch (error) {
        mountedFailures.push(error);
      }
      if (mountedFailures.length) throw new AggregateError(mountedFailures, "Mounted plugin group checks failed");
    }, { snapshotSources: true, isolatedBackend: "sqlite" });
    console.log("live-trusted-catalog-check: one running Hub replaced the selected stdio families and withdrew their retired module URLs");
  }
}
