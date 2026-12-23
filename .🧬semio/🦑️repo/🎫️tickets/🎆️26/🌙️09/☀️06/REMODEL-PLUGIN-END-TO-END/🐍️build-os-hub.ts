/** 🛰️ Builds the release `os-hub` exactly as `dev hub` does and stops before the catalogue: the real `dev hub` command with an owner that only holds the built Host. Usage (cwd: the source copy, SEMIO_BUILD_MODE=release): bun <this file> */
import { join } from "node:path";

const root = process.cwd();
const load = (path: string) => import(join(root, path));
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const { ScriptRouter } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { DevScript } = await load(`${library}/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🛠️dev/🟦️.ts`);
const { rootCommandFreshCapabilitiesV1 } = await load(`${library}/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts`);
const { runWorkspaceScriptMain } = await load(`${library}/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts`);
const { withRootCommandCapacityV1, BUILD_HOST_CAPACITY_POLICY_V1 } = await load(`${library}/🏗️build/🌡️host-capacity/🟦️.ts`);
const { residentRootReservationV1 } = await load(`${library}/🏗️build/🌡️host-capacity/🛰️resident-servers/🟦️.ts`);
const { hostCapacityDirectoryV1, readHostEstimateStoreV1 } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts");
const { BundleScript } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { ensureInfiniteFontPublicationV1 } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/🛠️preparation/🟦️.ts");
const { scriptCompilerAdmissionControlV1 } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts");
const { withBuiltLocalHubHostV1 } = await load("🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts");

class BuildHubScript extends BundleScript {
  async run(): Promise<void> {
    await ensureInfiniteFontPublicationV1(this.repoRoot, this.invocation, "release");
    const phase = scriptCompilerAdmissionControlV1(this.invocation, "hub:development", 0);
    await withBuiltLocalHubHostV1(this.invocation, phase, async (_host: unknown, context: { binaryPath: string }) => console.log(`[build-os-hub] built ${context.binaryPath}`), { snapshotSources: true });
  }
}

const router = new ScriptRouter(root, root).register("dev", class extends DevScript {
  protected async loadDevHubOwnerV1() { return { Owner: BuildHubScript, packageRoot: join(root, "🌎️hub/📦️packages/🦀️rust") }; }
});
const argv = ["dev", "hub"], label = "root:dev hub";
const megabytes = residentRootReservationV1(argv, BUILD_HOST_CAPACITY_POLICY_V1, readHostEstimateStoreV1(hostCapacityDirectoryV1(process.env)), Date.now());
await withRootCommandCapacityV1(label, async (capacityEnvironment: Record<string, string>, capacityPending: unknown) => runWorkspaceScriptMain(router, { argv: [...argv], capacityEnvironment, capacityPending, freshCapabilities: () => rootCommandFreshCapabilitiesV1(root, argv, { ...process.env, ...capacityEnvironment }) }), megabytes === undefined ? {} : { megabytes });
