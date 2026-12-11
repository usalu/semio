import type { ScriptInvocation } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🧰️ Prepares the locked browser compiler tools and the release optimizer in owner order. */
export async function prepareWgpuBrowserRendererToolsV1(mode: "prototype" | "release", prepareBinding: () => Promise<void>, prepareOptimizer: () => Promise<void>): Promise<void> {
  await prepareBinding();
  if (mode === "release") await prepareOptimizer();
}

/** 🔧️ Runs WGPU tooling prerequisites under the admitted original before retaining compiler lanes. */
export async function ensureWgpuBrowserRendererToolsV1(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", control: ResourceLeaseControl): Promise<void> {
  await prepareWgpuBrowserRendererToolsV1(mode, async () => {
    const { NativeDependenciesScript } = await import("../../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts");
    await new NativeDependenciesScript(workspace, workspace, invocation).runWithControl(["browser-wasm"], control);
  }, async () => {
    const [{ withRepositoryToolingStoreV1 }, { prepareBinaryen }] = await Promise.all([
      import("../../../../../⚡️caching/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts"),
      import("../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🟦️.ts"),
    ]);
    await withRepositoryToolingStoreV1(workspace, invocation, control, async store => { await prepareBinaryen(workspace, store); });
  });
}
