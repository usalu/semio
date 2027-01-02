import { resolve } from "node:path";
import type { LocalSiteBrowserCoreV1 } from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts";
import type { LocalSiteStartupRowV1 } from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🚀️startup/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { requireIssuedScriptInvocationV1, type ScriptInvocation } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { readNativeCallerAuthorityV1, sameCallerCheckoutV1 } from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { withFrozenReleaseSourceLaneV1, requireFrozenReleaseSourceLaneV1, type FrozenReleaseSourceLaneV1 } from "../../../../⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../🏃️process/🔌️providers/🟦️.ts";
import { nativeBrowserSiteSelectionV1 } from "../🧭️selection/🟦️.ts";
import { inspectNativeComponentSourceV1 } from "../📸️component-source/🟦️.ts";
import { runPinnedComponentStagesV1 } from "../📋️plan/🟦️.ts";
import { requireNativeSiteGenerationsV1, withNativeSiteGenerationsV1 } from "../🎫️generation/🟦️.ts";

/** 🏗️ Builds and stages one authored browser site under an issued release Original. */
export async function runNativeBrowserSiteV1(implementation: string, workspace: string, invocation: ScriptInvocation) {
  requireIssuedScriptInvocationV1(invocation);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  const args = "arguments" in authority.original ? authority.original.arguments : undefined;
  const selection = nativeBrowserSiteSelectionV1(args);
  if (!selection || authority.role !== "build-orchestration" || authority.original.buildMode !== "release" ||
      !sameCallerCheckoutV1(authority.original, workspace) || resolve(authority.sourceRoot) !== resolve(workspace) ||
      resolve(authority.codeRoot) !== resolve(workspace) || process.env.S_HUB_URL !== undefined) {
    throw Error("Exact live release Original required for the native browser site");
  }
  issueRepositoryScriptProvidersV1(process.env);
  const { variant } = selection;
  const phase = scriptCompilerAdmissionControlV1(invocation, "browser-site:source", 0);
  phase.signal.throwIfAborted();
  const { localSiteComponentSelectionV1, LocalSiteSessionScript } = await import("../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts");
  const { withRepositoryCompilerRuntimeEntriesV1 } = await import("../../../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
  return withRepositoryCompilerRuntimeEntriesV1(authority.codeRoot, invocation, phase, async () => {
    const { playground: { pluginId: selectedPluginId }, declared: selectedDeclared } = localSiteComponentSelectionV1(workspace, variant);
    const components = new Set<string>(selectedDeclared);
    if (!components.size) throw Error("Exact selected browser-site component closure required");
    const snapshot = await inspectNativeComponentSourceV1(workspace, invocation, phase)
      ?? await (await import("../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️capture/🟦️.ts")).captureComponentRunSourceV1(workspace, { invocation, control: phase, pluginIds: components });
    const captured = localSiteComponentSelectionV1(snapshot.root, variant);
    const { playground: { pluginId: capturedPluginId }, declared: capturedDeclared } = captured;
    if (capturedPluginId !== selectedPluginId || capturedDeclared.length !== components.size ||
        capturedDeclared.some(id => !components.has(id))) {
      throw Error("The authored browser-site component closure changed during capture");
    }
    const { localSiteBrowserSupportRequestsV1 } = await import("../../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts");
    const supportRequests = localSiteBrowserSupportRequestsV1(workspace);
    const describeArgs = [...components, "--snapshot-root", snapshot.root];
    if (selection.placement === "repository") describeArgs.push("--compiler-placement=repository");
    const supportOutputs = supportRequests.map(({ path, owner }) => ({ path, owner }));
    const build = (frontendLane?: FrozenReleaseSourceLaneV1) => withNativeSiteGenerationsV1(invocation, phase, { version: 1, mode: "release", outputs: supportOutputs }, async support => runPinnedComponentStagesV1({
      signal: phase.signal,
      describe: async () => {
        const { describeBrowserComponentsV1 } = await import("../../🌐️browser-describe/🟦️.ts");
        await support.produce(supportRequests, report => describeBrowserComponentsV1(implementation, workspace, invocation,
          describeArgs, async (_generation, proof) => report(proof)));
        requireNativeSiteGenerationsV1(support, invocation, supportRequests);
      },
      withLane: body => withFrozenReleaseSourceLaneV1(workspace, snapshot, invocation, phase, body),
      finish: async (lane: FrozenReleaseSourceLaneV1) => {
        const pinned = Object.freeze({ lane, control: phase, ...(frontendLane ? { frontendLane } : {}) });
        await new LocalSiteSessionScript(implementation, workspace, invocation).run([variant], pinned);
        const { LocalSiteBuildScript } = await import("../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts");
        const site = new LocalSiteBuildScript(implementation, workspace, invocation);
        const build = [variant, "react", "release"];
        const inputs = await site.readNativeInputsV1(build);
        const products = repositoryCachePartitionRootDataV1(workspace, "products");
        const { nativeBrowserSiteInputsV1 } = await import("../📋️inputs/🟦️.ts");
        const { engines, canvas } = nativeBrowserSiteInputsV1(products, inputs);
        const inputOutputs = inputs.map(({ path, owner }) => ({ path, owner }));
        return withNativeSiteGenerationsV1(invocation, phase, { version: 1, mode: "release", outputs: inputOutputs }, async generations => {
          const { BrowserToolsScript } = await import("../../🌐️browser-tools/🟦️.ts");
          await new BrowserToolsScript(implementation, workspace, invocation).run([...engines], generations);
          const { publishBrowserAssetsV1 } = await import("../../🌐️browser-assets/🟦️.ts");
          await generations.produce(canvas, report => publishBrowserAssetsV1(workspace, invocation, ["release"], async (_generation, proof) => report(proof)));
          requireNativeSiteGenerationsV1(generations, invocation, inputs);
          const owner = `os-dev:local-site:${variant}:react`;
          const { viteStorageLayoutV1 } = await import("@semio-tech/repo-lib/dev");
          const path = viteStorageLayoutV1(products, "release", owner).output;
          const output = [{ path, owner }];
          return withNativeSiteGenerationsV1(invocation, phase, { version: 1, mode: "release", outputs: output }, async built => {
            let nativeCores: readonly LocalSiteBrowserCoreV1[] | undefined, nativeStartup: readonly LocalSiteStartupRowV1[] | undefined;
            await built.produce(output, async report => {
              const actual = await site.runWithNativeGenerationsV1(build, generations, support, pinned, async proof => report(proof), (cores, startup) => {
                if (nativeCores) throw Error("Duplicate verified browser core observations");
                nativeCores = cores;
                nativeStartup = startup;
              });
              if (actual !== path) throw Error("Exact native Vite output required");
            });
            requireNativeSiteGenerationsV1(built, invocation, output);
            if (!nativeCores?.length || selection.pagesRelease && !nativeStartup?.length) throw Error("Verified native browser startup required");
            const { stageNativeLocalSiteCandidateV1 } = await import("../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️stage/🟦️.ts");
            const candidate = await stageNativeLocalSiteCandidateV1(
              workspace, variant, invocation, phase, path, built, pinned, selection.pagesRelease ? { cores: nativeCores, startup: nativeStartup! } : undefined,
            );
            return Object.freeze({ ...candidate, nativeCores, componentSource: snapshot.digest, frontendSource: selection.frontendSource ?? snapshot.digest });
          });
        });
      },
    }));
    if (!selection.frontendSource || selection.frontendSource === snapshot.digest) return build();
    const frontend = await inspectNativeComponentSourceV1(workspace, invocation, phase, "frontendSource");
    if (!frontend) throw Error("Exact frozen frontend source required");
    return withFrozenReleaseSourceLaneV1(workspace, frontend, invocation, phase, async frontendLane => {
      const frontendSource = requireFrozenReleaseSourceLaneV1(invocation, frontendLane, phase);
      const { assertFrozenBrowserWireV1 } = await import("../🌐️frontend/🤝️compatibility.ts");
      await withFrozenReleaseSourceLaneV1(workspace, snapshot, invocation, phase, async lane => {
        await assertFrozenBrowserWireV1(requireFrozenReleaseSourceLaneV1(invocation, lane, phase), frontendSource, phase.signal);
        const renderer = localSiteComponentSelectionV1(frontendSource.sourceRoot, variant);
        if (JSON.stringify([captured.playground, captured.declared]) !== JSON.stringify([renderer.playground, renderer.declared])) {
          throw Error("Frontend and component cuts select different playground contracts");
        }
      });
      return build(frontendLane);
    });
  });
}
