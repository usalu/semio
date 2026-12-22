import { join } from "node:path";
import { createIssuedResourceControlV1, receiveScriptProcessInvocation } from "@semio-tech/process/routing";
import { requireCheckoutSnapshotRootV1 } from "../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readOwnedBuildInvocationV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import { ensureRepositoryBrowserPathV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { withOwnedSignedLayoutFixtureChildV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🤝️layout-browser/📨️fixture/📥️child.ts";
import { signedLayoutFixtureChildArgumentsV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";
import { SIGNED_ORIGINAL_COMPLETION_MARKER_V1 } from "../../../🧪️testing/🎛️run/🧾️completion/🟦️.ts";
import { runSignedLayoutOriginalScenarioV1 } from "./🏃️scenario.ts";
import { publishSignedLayoutEvidenceV1 } from "./🌐️browser/evidence.mjs";

const workspace = process.cwd();
await receiveScriptProcessInvocation(process.env, async invocation => {
  const request = signedLayoutFixtureChildArgumentsV1();
  const original = readOwnedBuildInvocationV1(workspace, invocation, request);
  if (original.buildMode !== "release" || JSON.stringify(original.arguments) !== JSON.stringify(["repo", ...request])) {
    throw Error("The issued signed Layout fixture child is required");
  }
  const root = process.env.SEMIO_SIGNED_LAYOUT_EVIDENCE_ROOT;
  if (!root) throw Error("The signed Layout parent evidence destination is required");
  const control = createIssuedResourceControlV1(invocation, "hub:signed-layout-fixture", 0);
  ensureRepositoryBrowserPathV1(workspace, process.env);
  await withOwnedSignedLayoutFixtureChildV1(invocation, control, async child => {
    const source = await requireCheckoutSnapshotRootV1(child.sourceRoot, workspace);
    if (source.digest !== child.sourceDigest) throw Error("Signed Layout Hub source cut changed");
    let ready: Promise<void> | undefined;
    let runtime: { appOrigin: string; activationSha256: string } | undefined;
    await runSignedLayoutOriginalScenarioV1(invocation, child.control, async scope => {
      if (!ready) throw Error("Signed Layout fixture Hub readiness was not published");
      await ready;
      const listener = await child.readLayout();
      if (listener.profile !== "release") throw Error("Signed Layout fixture requires its release listener");
      const { signedLayoutBrowserContinuationV1 } = await import("./🌐️browser/🟦️.ts");
      runtime = { appOrigin: "http://127.0.0.1:" + listener.port, activationSha256: listener.activationSha256 };
      const scratch = join(scope.diagnosticsRoot, "signed-layout-browser");
      await signedLayoutBrowserContinuationV1({ appOrigin: runtime.appOrigin, outDir: scratch })(scope);
      publishSignedLayoutEvidenceV1({ root, scratch, kind: "original", sourceDigest: child.sourceDigest, activationSha256: runtime.activationSha256, spaceId: scope.spaceId, documentId: scope.documentId });
    }, undefined, {
      snapshotSourceRoot: child.sourceRoot,
      onDisposable: async scope => {
        if (!runtime) throw Error("The verified Layout listener is required for the pointer journey");
        const { signedLayoutPointerContinuationV1 } = await import("./🌐️browser/🖍️pointer/🟦️.ts");
        const { appOrigin, activationSha256 } = runtime, scratch = join(scope.diagnosticsRoot, "signed-layout-pointer");
        await signedLayoutPointerContinuationV1({ appOrigin, outDir: scratch })(scope);
        publishSignedLayoutEvidenceV1({ root, scratch, kind: "pointer", sourceDigest: child.sourceDigest, activationSha256, spaceId: scope.spaceId, documentId: scope.documentId });
      },
      onReady: ({ origin }) => {
        ready = child.publishHub(origin);
        void ready.catch(() => {});
        return undefined;
      },
    });
  });
  process.stdout.write(SIGNED_ORIGINAL_COMPLETION_MARKER_V1 + "\n");
});
