import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspaceArgument, operation, stamp, ...extra] = process.argv.slice(2);
if (!workspaceArgument || extra.length || (operation !== "preview" && operation !== "retire") || (operation === "retire" ? !stamp : stamp !== undefined)) {
  throw Error("Expected workspace and preview, or workspace and retire with an exact previously printed stamp");
}
const workspace = resolve(workspaceArgument);
const load = (path: string) => import(pathToFileURL(join(workspace, path)).href);
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const processModule = "🧰️framework/🔨️modules/🏃️process";
const caching = repo + "/⚡️caching";
const compiler = caching + "/💾️storage/🔒️enforcement/🏗️compiler";
const { BundleScript, ScriptRouter } = await load(processModule + "/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { runWorkspaceScriptMain } = await load(repo + "/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts");
const { issueRepositoryScriptProvidersV1 } = await load(repo + "/🏃️process/🔌️providers/🟦️.ts");
const { createNativeBuildCallerCapabilitiesV1 } = await load(repo + "/🏗️build/📥️caller/🟦️.ts");
const { parseBuildInvocationV1 } = await load(repo + "/🏗️build/🧭️invocation/🟦️.ts");
const { BUILD_HOST_CAPACITY_POLICY_V1 } = await load(repo + "/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts");
const { readLiveHostCapacityReservationV1, readLiveHostGrantV1 } = await load(processModule + "/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts");
const { scriptCompilerAdmissionControlV1 } = await load(processModule + "/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts");
const { machinePathV1 } = await load(processModule + "/🏗️build/🏠️machine-state/🟦️.ts");
const { withExistingMaintenanceCompilerImageV1 } = await load(caching + "/🧹️pruning/🏪️budget/📍️compiler.ts");
const { repositoryStrictStorageV1 } = await load(caching + "/💾️storage/🔒️enforcement/🟦️.ts");
const { repositoryCompilerReservationV1 } = await load(compiler + "/🟦️.ts");
const { withCompilerWriterCustodyV1 } = await load(compiler + "/📏️capacity/🟦️.ts");
const { previewInstallScratchV1, retireInstallScratchV1 } = await load(compiler + "/📏️capacity/♻️recovery/📦️install-scratch/🟦️.ts");

const reservation = readLiveHostCapacityReservationV1(process.env, BUILD_HOST_CAPACITY_POLICY_V1);
if (!reservation || readLiveHostGrantV1(process.env, reservation.id, BUILD_HOST_CAPACITY_POLICY_V1)?.operation !== "maintenance") {
  throw Error("Run this scratch maintenance inside an admitted repo capacity run --operation=maintenance");
}
issueRepositoryScriptProvidersV1(process.env);

class ScratchMaintenance extends BundleScript {
  async run(): Promise<void> {
    const invocation = this.invocation;
    const mode = "prototype";
    const control = scriptCompilerAdmissionControlV1(invocation, "cache:prototype-install-scratch", 120_000);
    const leaseDirectory = machinePathV1(workspace, ".cache/b/l/m/data");
    const { maximumWorkspaceBytes, maximumArtifactBytes } = repositoryStrictStorageV1(workspace);
    const result = await withExistingMaintenanceCompilerImageV1(workspace, invocation, control, async (image, phase) => {
      const storage = await repositoryCompilerReservationV1(image, {
        version: 1, root: image.root, leaseDirectory, capacityBytes: image.maximumPhysicalBytes, maximumWorkspaceBytes, maximumArtifactBytes,
      }, mode, phase);
      return withCompilerWriterCustodyV1(image, leaseDirectory, phase, { version: 1, wait: false }, writer => {
        const input = { storage, mode, workspace, invocation, control: writer };
        return operation === "preview" ? previewInstallScratchV1(input) : retireInstallScratchV1(input, stamp);
      });
    });
    if (!result) throw Error("Compiler install scratch owner is busy");
    console.log(JSON.stringify({ operation, ...result }));
  }
}

await runWorkspaceScriptMain(new ScriptRouter(workspace).register("scratch", ScratchMaintenance), {
  argv: ["scratch"],
  freshCapabilities: async () => ({ ...createNativeBuildCallerCapabilitiesV1(workspace, ["cache", "gc"], parseBuildInvocationV1([], process.env).tool, process.env), codeRoot: workspace }),
});
