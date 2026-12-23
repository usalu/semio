/** 🔁️ Builds the Hub with a catalogue exactly as `dev hub --test-people` does, then keeps it running and restarts it on the same data. Usage (cwd: the source copy, SEMIO_BUILD_MODE=release): bun <this file> <control folder> <plugin,…> [port]
 * Files written into the control folder: `restart` with `graceful` or `crash`, `stop`. The Hub reports `[hold-hub] ready <n>` after every start. */
import { existsSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";

const root = process.cwd(), folder = resolve(process.argv[2]!), names = process.argv[3]!, port = Number(process.argv[4] ?? 8787);
const load = (path: string) => import(join(root, path));
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", process_ = "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript", hub = "🌎️hub/🚀️local-bootstrap", provenance = "🌎️hub/🏗️bootstrap/🧾️provenance";
const { ScriptRouter, BundleScript } = await load(`${process_}/🧭️routing/🟦️.ts`);
const { DevScript } = await load(`${library}/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🛠️dev/🟦️.ts`);
const { rootCommandFreshCapabilitiesV1 } = await load(`${library}/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts`);
const { runWorkspaceScriptMain } = await load(`${library}/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts`);
const { withRootCommandCapacityV1, BUILD_HOST_CAPACITY_POLICY_V1 } = await load(`${library}/🏗️build/🌡️host-capacity/🟦️.ts`);
const { residentRootReservationV1 } = await load(`${library}/🏗️build/🌡️host-capacity/🛰️resident-servers/🟦️.ts`);
const { hostCapacityDirectoryV1, readHostEstimateStoreV1 } = await load(`${process_}/🏗️build/🌡️host-capacity/🟦️.ts`);
const { ensureInfiniteFontPublicationV1 } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/🛠️preparation/🟦️.ts");
const { scriptCompilerAdmissionControlV1 } = await load(`${process_}/🏗️build/🎟️capacity/🟦️.ts`);
const run = await load(`${hub}/🏃️execution/🟦️.ts`);
const { withLocalSessionBrokerV1, LOCAL_ADMIN_CAPABILITY_FILE } = await load(`${hub}/🔐️credential-issuance/🟦️.ts`);
const { seedDevHubTestPeopleV1 } = await load(`${hub}/👷️dev-owner/🧑️test-people/🟦️.ts`);
const { trustedBootstrapPreflightDescriptorsV1, trustedBootstrapSelectPackages } = await load(`${provenance}/🧭️bootstrap-selection/🟦️.ts`);
const { validateAndPublishTrustedCandidate } = await load(`${provenance}/🚚️bootstrap-publication/🟦️.ts`);
const { withMaterializedTrustedCatalogBundleV1 } = await load(`${provenance}/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts`);

const take = (name: string): string | null => {
  const file = join(folder, name);
  if (!existsSync(file)) return null;
  const text = readFileSync(file, "utf8").trim();
  rmSync(file);
  return text;
};

/** 🏃️ One Hub process until the control folder asks for its end; answers whether another one follows. */
async function serve(host: unknown, context: any, count: number): Promise<boolean> {
  seedDevHubTestPeopleV1({ origin: `http://127.0.0.1:${port}`, binaryPath: context.binaryPath, dataRoot: context.dataRoot, environment: context.environment }, (line: string) => console.log(line));
  const profiles = [...run.LOCAL_HUB_DEVELOPMENT_PROFILES, run.LOCAL_HUB_ADMINISTRATOR_PROFILE];
  const live = await run.startLocalHub(host, profiles, { port, credentialSignIn: true, adminToken: "dev-local-hub-admin", adminSubjects: [run.LOCAL_HUB_ADMINISTRATOR_SUBJECT], capture: false });
  let ended = false, again = false;
  void run.waitForLocalHubExitV1(live).then(() => { ended = true; });
  try {
    await run.waitForReadiness(live, false, run.TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);
    await withLocalSessionBrokerV1(live, profiles, 2, run.LOCAL_HUB_ADMINISTRATOR_PROFILE.profileId, async () => {
      console.log(`[hold-hub] ready ${count} at http://127.0.0.1:${port}; admin capability in ${join(context.dataRoot, LOCAL_ADMIN_CAPABILITY_FILE)}`);
      while (!ended) {
        const intent = take("restart");
        if (intent !== null || take("stop") !== null) {
          again = intent !== null;
          await run.stopLocalHubV1(live, intent === "crash" ? "crash" : "graceful");
          return;
        }
        await new Promise(done => setTimeout(done, 500));
      }
      throw Error("The Hub ended by itself");
    });
  } finally {
    if (!ended) await run.stopLocalHubV1(live, "graceful").catch(() => {});
    await run.finishLocalHub(live);
  }
  return again;
}

class HoldHubScript extends BundleScript {
  async run(): Promise<void> {
    const selection = trustedBootstrapSelectPackages(names);
    trustedBootstrapPreflightDescriptorsV1(this.repoRoot, selection);
    await ensureInfiniteFontPublicationV1(this.repoRoot, this.invocation, "release");
    const phase = scriptCompilerAdmissionControlV1(this.invocation, "hub:development", 0);
    await run.withBuiltLocalHubHostV1(this.invocation, phase, (host: unknown, context: any) => withMaterializedTrustedCatalogBundleV1(host, context.control, selection, async (receipt: unknown, actual: unknown) => {
      await validateAndPublishTrustedCandidate(host, actual, receipt);
      for (let count = 1; await serve(host, context, count); count++) console.log("[hold-hub] restarting on the same data");
    }), { snapshotSources: true });
  }
}

mkdirSync(folder, { recursive: true });
for (const name of ["restart", "stop"]) rmSync(join(folder, name), { force: true });
const router = new ScriptRouter(root, root).register("dev", class extends DevScript {
  protected async loadDevHubOwnerV1() { return { Owner: HoldHubScript, packageRoot: join(root, "🌎️hub/📦️packages/🦀️rust") }; }
});
const argv = ["dev", "hub"], megabytes = residentRootReservationV1(argv, BUILD_HOST_CAPACITY_POLICY_V1, readHostEstimateStoreV1(hostCapacityDirectoryV1(process.env)), Date.now());
await withRootCommandCapacityV1("root:dev hub", async (capacityEnvironment: Record<string, string>, capacityPending: unknown) => runWorkspaceScriptMain(router, { argv: [...argv], capacityEnvironment, capacityPending, freshCapabilities: () => rootCommandFreshCapabilitiesV1(root, argv, { ...process.env, ...capacityEnvironment }) }), megabytes === undefined ? {} : { megabytes });
