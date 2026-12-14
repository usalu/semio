import { join } from "node:path";
import { createIssuedResourceControlV1, receiveScriptProcessInvocation } from "@semio-tech/process/routing";
import { requireCheckoutSnapshotRootV1 } from "../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readOwnedBuildInvocationV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import { ensureRepositoryBrowserPathV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { withOwnedSignedLayoutFixtureChildV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🤝️layout-browser/📨️fixture/📥️child.ts";
import { signedLayoutFixtureChildArgumentsV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";
import { SIGNED_ORIGINAL_COMPLETION_MARKER_V1 } from "../../../🧪️testing/🎛️run/🧾️completion/🟦️.ts";
import { runSignedLayoutOriginalScenarioV1 } from "./🏃️scenario.ts";

const workspace = process.cwd();
await receiveScriptProcessInvocation(process.env, async invocation => {
  const request = signedLayoutFixtureChildArgumentsV1();
  const original = readOwnedBuildInvocationV1(workspace, invocation, request);
  if (original.buildMode !== "release" || JSON.stringify(original.arguments) !== JSON.stringify(["repo", ...request])) {
    throw Error("The issued signed Layout fixture child is required");
  }
  const control = createIssuedResourceControlV1(invocation, "hub:signed-layout-fixture", 0);
  ensureRepositoryBrowserPathV1(workspace, process.env);
  await withOwnedSignedLayoutFixtureChildV1(invocation, control, async child => {
    const source = await requireCheckoutSnapshotRootV1(child.sourceRoot, workspace);
    if (source.digest !== child.sourceDigest) throw Error("Signed Layout Hub source cut changed");
    let ready: Promise<void> | undefined;
    let appOrigin: string | undefined;
    await runSignedLayoutOriginalScenarioV1(invocation, child.control, async scope => {
      if (!ready) throw Error("Signed Layout fixture Hub readiness was not published");
      await ready;
      const listener = await child.readLayout();
      if (listener.profile !== "release") throw Error("Signed Layout fixture requires its release listener");
      const { signedLayoutBrowserContinuationV1 } = await import("./🌐️browser/🟦️.ts");
      appOrigin = "http://127.0.0.1:" + listener.port;
      const render = signedLayoutBrowserContinuationV1({
        appOrigin,
        outDir: join(scope.diagnosticsRoot, "signed-layout-browser"),
      });
      await render(scope);
    }, undefined, {
      snapshotSourceRoot: child.sourceRoot,
      onDisposable: async scope => {
        if (!appOrigin) throw Error("The verified Layout listener is required for the pointer journey");
        const { signedLayoutPointerContinuationV1 } = await import("./🌐️browser/🖍️pointer/🟦️.ts");
        await signedLayoutPointerContinuationV1({
          appOrigin,
          outDir: join(scope.diagnosticsRoot, "signed-layout-pointer"),
        })(scope);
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
