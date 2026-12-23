/** 🧭️ Publishes the session of one playground variant when it is missing or old, without building components; `--serve-existing` needs it. The stage only runs inside a launch, so it takes the one of `dev hub`. Usage (cwd: the source copy, SEMIO_BUILD_MODE=release): bun <this file> <variant> */
import { join } from "node:path";

const root = process.cwd(), variant = process.argv[2]!;
const load = (path: string) => import(join(root, path));
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", framework = "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript";
const { ScriptRouter, BundleScript } = await load(`${framework}/🧭️routing/🟦️.ts`);
const { DevScript } = await load(`${library}/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🛠️dev/🟦️.ts`);
const { rootCommandFreshCapabilitiesV1 } = await load(`${library}/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts`);
const { runWorkspaceScriptMain } = await load(`${library}/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts`);
const { withRootCommandCapacityV1 } = await load(`${library}/🏗️build/🌡️host-capacity/🟦️.ts`);
const { runPlaygroundStageV1 } = await load(`${library}/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts`);
process.env.SEMIO_PLUGIN_CATALOG = join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");

class PublishSessionScript extends BundleScript {
  async run(): Promise<void> {
    console.log("[publish-session]", variant, JSON.stringify(await runPlaygroundStageV1(this.repoRoot, "session", { variant, profile: "release" }, { invocation: this.invocation })));
  }
}

const router = new ScriptRouter(root, root).register("dev", class extends DevScript {
  protected async loadDevHubOwnerV1() { return { Owner: PublishSessionScript, packageRoot: join(root, "🌎️hub/📦️packages/🦀️rust") }; }
});
const argv = ["dev", "hub"];
await withRootCommandCapacityV1("root:dev hub", async (capacityEnvironment: Record<string, string>, capacityPending: unknown) => runWorkspaceScriptMain(router, { argv: [...argv], capacityEnvironment, capacityPending, freshCapabilities: () => rootCommandFreshCapabilitiesV1(root, argv, { ...process.env, ...capacityEnvironment }) }), {});
