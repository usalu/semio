import { dirname, join } from "node:path";
import { captureOwnedCommandV1, writeOwnedCommandOutputV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import { scriptInvocationEnvironment, type ScriptInvocation } from "@semio-tech/process/routing";
import { readNativeCallerAuthorityV1 } from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { withFrozenReleaseSourceLaneV1, requireFrozenReleaseSourceLaneV1 } from "../../../../⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import { withRepositoryCompilerStoreV1 } from "../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import { repositoryCargoConsumptionV1, repositoryCargoNetworkV1, withRepositoryCargoResolutionV1 } from "../../../../🏃️process/🦀️cargo/📥️dependencies/🟦️.ts";
import type { BrowserSiteMetadataV1 } from "../🧭️selection/🟦️.ts";

const selections = {
  hub: ["🌎️hub", "wasm32-wasip2"],
  framework: ["🧰️framework", "wasm32-unknown-unknown"],
  workspace: [".", "wasm32-unknown-unknown"],
} as const;

/** 📋️ Reads the selected release dependency graph under the site's registered compiler and source custody. */
export async function publishSiteDependencyMetadataV1(
  workspace: string,
  selection: BrowserSiteMetadataV1,
  cut: Readonly<{ root: string; digest: string }> | undefined,
  invocation: ScriptInvocation,
  control: ResourceLeaseControl,
): Promise<void> {
  const network = repositoryCargoNetworkV1(invocation, workspace);
  if (!network.offline || (selection === "hub") !== (cut !== undefined)) throw new Error("Offline release metadata requires its exact source selection");
  const [folder, target] = selections[selection];
  const output = readNativeCallerAuthorityV1(invocation.capabilities).transport;
  const environment = scriptInvocationEnvironment(invocation, { ...process.env, SEMIO_BUILD_MODE: "release" });
  const consume = (sourceRoot?: string) => {
    const manifest = join(sourceRoot ?? workspace, folder, "Cargo.toml"), cwd = dirname(manifest);
    const args = ["metadata", "--locked", "--offline", "--format-version", "1", "--filter-platform", target, "--manifest-path", manifest];
    const consumption = repositoryCargoConsumptionV1(args, "artifact");
    return withRepositoryCompilerStoreV1(workspace, "release", control, environment, (store, actual) =>
      withRepositoryCargoResolutionV1({ invocation, consumption, workspace, ...(sourceRoot === undefined ? {} : { sourceRoot }), cwd, manifest, args, network, control: actual, storage: store.storage, environment: store.environment }, async view => {
        const captured = await captureOwnedCommandV1("cargo", view.selections[0]!.arguments, cwd, { control: view.control, env: view.environment, output });
        const metadata = captured.split("\n").findLast(line => line.startsWith('{"packages":'));
        if (!metadata) throw new Error("The selected Cargo dependency graph is missing or exceeded its output bound");
        await view.recheck();
        await writeOwnedCommandOutputV1(process.stdout, metadata + "\n", view.control);
      }),
    );
  };
  if (!cut) return consume();
  return withFrozenReleaseSourceLaneV1(workspace, cut, invocation, control, lane =>
    consume(requireFrozenReleaseSourceLaneV1(invocation, lane, control).sourceRoot),
  );
}
