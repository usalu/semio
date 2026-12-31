import { resolve } from "node:path";
import type { LocalSiteBrowserCoreV1 } from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { requireIssuedScriptInvocationV1, type ScriptInvocation } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { readNativeCallerAuthorityV1, sameCallerCheckoutV1 } from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { withFrozenReleaseSourceLaneV1, type FrozenReleaseSourceLaneV1 } from "../../../../⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../🏃️process/🔌️providers/🟦️.ts";
import { viteStorageLayoutV1 } from "@semio-tech/repo-lib/dev";
import { nativeBrowserSiteSelectionV1 } from "../🧭️selection/🟦️.ts";
import { inspectNativeComponentSourceV1 } from "../📸️component-source/🟦️.ts";
import { runPinnedComponentStagesV1 } from "../📋️plan/🟦️.ts";
import { requireNativeSiteGenerationsV1, withNativeSiteGenerationsV1 } from "../🎫️generation/🟦️.ts";
import { nativeBrowserSiteInputsV1 } from "../📋️inputs/🟦️.ts";
import { BrowserToolsScript } from "../../🌐️browser-tools/🟦️.ts";
import { describeBrowserComponentsV1 } from "../../🌐️browser-describe/🟦️.ts";
import { publishBrowserAssetsV1 } from "../../🌐️browser-assets/🟦️.ts";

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
  const [{ captureComponentRunSourceV1 }, { localSiteComponentSelectionV1, LocalSiteSessionScript },
    { LocalSiteBuildScript }, { localSiteBrowserSupportRequestsV1 }, { stageNativeLocalSiteCandidateV1 }] = await Promise.all([
    import("../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts"),
    import("../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts"),
    import("../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts"),
    import("../../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts"),
    import("../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️stage/🟦️.ts"),
  ]);
  const { withRepositoryCompilerRuntimeEntriesV1 } = await import("../../../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
  return withRepositoryCompilerRuntimeEntriesV1(authority.codeRoot, invocation, phase, async () => {
    const selected = localSiteComponentSelectionV1(workspace, variant);
    const components = new Set<string>(selected.declared);
    if (!components.size) throw Error("Exact selected browser-site component closure required");
    const snapshot = await inspectNativeComponentSourceV1(workspace, invocation, phase)
      ?? await captureComponentRunSourceV1(workspace, { invocation, control: phase, pluginIds: components });
    const captured = localSiteComponentSelectionV1(snapshot.root, variant);
    if (captured.playground.pluginId !== selected.playground.pluginId || captured.declared.length !== components.size ||
        captured.declared.some(id => !components.has(id))) {
      throw Error("The authored browser-site component closure changed during capture");
    }
    const supportRequests = localSiteBrowserSupportRequestsV1(workspace);
    const describeArgs = [...components, "--snapshot-root", snapshot.root];
    if (selection.placement === "repository") describeArgs.push("--compiler-placement=repository");
    const supportOutputs = supportRequests.map(({ path, owner }) => ({ path, owner }));
    return withNativeSiteGenerationsV1(invocation, phase, { version: 1, mode: "release", outputs: supportOutputs }, async support => runPinnedComponentStagesV1({
      signal: phase.signal,
      describe: async () => {
        await support.produce(supportRequests, report => describeBrowserComponentsV1(implementation, workspace, invocation,
          describeArgs, async (_generation, proof) => report(proof)));
        requireNativeSiteGenerationsV1(support, invocation, supportRequests);
      },
      withLane: body => withFrozenReleaseSourceLaneV1(workspace, snapshot, invocation, phase, body),
      finish: async (lane: FrozenReleaseSourceLaneV1) => {
        const pinned = Object.freeze({ lane, control: phase });
        await new LocalSiteSessionScript(implementation, workspace, invocation).run([variant], pinned);
        const site = new LocalSiteBuildScript(implementation, workspace, invocation);
        const build = [variant, "react", "release"];
        const inputs = await site.readNativeInputsV1(build);
        const products = repositoryCachePartitionRootDataV1(workspace, "products");
        const { engines, canvas } = nativeBrowserSiteInputsV1(products, inputs);
        const inputOutputs = inputs.map(({ path, owner }) => ({ path, owner }));
        return withNativeSiteGenerationsV1(invocation, phase, { version: 1, mode: "release", outputs: inputOutputs }, async generations => {
          await new BrowserToolsScript(implementation, workspace, invocation).run([...engines], generations);
          await generations.produce(canvas, report => publishBrowserAssetsV1(workspace, invocation, ["release"], async (_generation, proof) => report(proof)));
          requireNativeSiteGenerationsV1(generations, invocation, inputs);
          const owner = `os-dev:local-site:${variant}:react`;
          const path = viteStorageLayoutV1(products, "release", owner).output;
          const output = [{ path, owner }];
          return withNativeSiteGenerationsV1(invocation, phase, { version: 1, mode: "release", outputs: output }, async built => {
            let nativeCores: readonly LocalSiteBrowserCoreV1[] | undefined;
            await built.produce(output, async report => {
              const actual = await site.runWithNativeGenerationsV1(build, generations, support, pinned, async proof => report(proof), cores => {
                if (nativeCores) throw Error("Duplicate verified browser core observations");
                nativeCores = cores;
              });
              if (actual !== path) throw Error("Exact native Vite output required");
            });
            requireNativeSiteGenerationsV1(built, invocation, output);
            if (!nativeCores?.length) throw Error("Verified native browser cores required");
            const candidate = await stageNativeLocalSiteCandidateV1(workspace, variant, invocation, phase, path, built, pinned);
            return Object.freeze({ ...candidate, nativeCores });
          });
        });
      },
    }));
  });
}
