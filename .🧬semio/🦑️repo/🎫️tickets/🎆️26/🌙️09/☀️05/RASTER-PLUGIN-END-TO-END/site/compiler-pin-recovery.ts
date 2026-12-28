import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspaceArgument, operation, stamp, ...extra] = process.argv.slice(2);
if (!workspaceArgument || extra.length || (operation !== "preview" && operation !== "retire") || (operation === "retire" ? !stamp : stamp !== undefined)) {
  throw Error("Expected workspace and preview, or workspace and retire with an exact previously printed pin digest");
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
const { publishedCargoPinCandidatesV1, retireReproduciblePublishedCargoPinV1 } = await load(caching + "/📦️artifacts/🏗️native-build/📥️published/🟦️.ts");

const reservation = readLiveHostCapacityReservationV1(process.env, BUILD_HOST_CAPACITY_POLICY_V1);
if (!reservation || readLiveHostGrantV1(process.env, reservation.id, BUILD_HOST_CAPACITY_POLICY_V1)?.operation !== "maintenance") {
  throw Error("Run this pin maintenance inside an admitted repo capacity run --operation=maintenance");
}
issueRepositoryScriptProvidersV1(process.env);

class PinMaintenance extends BundleScript {
  async run(): Promise<void> {
    const invocation = this.invocation;
    const mode = "release";
    const control = scriptCompilerAdmissionControlV1(invocation, "cache:compiler-pin-recovery", 120_000);
    const leaseDirectory = machinePathV1(workspace, ".cache/b/l/m/data");
    const { maximumWorkspaceBytes, maximumArtifactBytes } = repositoryStrictStorageV1(workspace);
    const result = await withExistingMaintenanceCompilerImageV1(workspace, invocation, control, async (image, phase) => {
      const storage = await repositoryCompilerReservationV1(image, {
        version: 1, root: image.root, leaseDirectory, capacityBytes: image.maximumPhysicalBytes, maximumWorkspaceBytes, maximumArtifactBytes,
      }, mode, phase);
      if (operation === "preview") return { candidates: await publishedCargoPinCandidatesV1({ storage, workspace, invocation, control: phase }) };
      return withCompilerWriterCustodyV1(image, leaseDirectory, phase, { version: 1, wait: true, maximumWaitMilliseconds: 30_000 }, async writer => {
        const input = { storage, workspace, invocation, control: writer };
        const candidates = await publishedCargoPinCandidatesV1(input);
        const matches = candidates.filter(candidate => candidate.digest === stamp);
        if (matches.length !== 1) throw Error("Exact known compiler pin required");
        const retired = await retireReproduciblePublishedCargoPinV1({ ...matches[0]!, ...input });
        return { digest: stamp, retired };
      });
    });
    if (!result) throw Error("Compiler publication pin owner is busy");
    console.log(JSON.stringify({ operation, ...result }));
  }
}

await runWorkspaceScriptMain(new ScriptRouter(workspace).register("pins", PinMaintenance), {
  argv: ["pins"],
  freshCapabilities: async () => ({ ...createNativeBuildCallerCapabilitiesV1(workspace, ["cache", "gc"], parseBuildInvocationV1([], process.env).tool, process.env), codeRoot: workspace }),
});
