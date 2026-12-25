/** 🧱️ Runs one preparation stage of the playground for the static site in the build copy: `session <variant>` publishes its session, `renderer-engine <variant> <engine>` builds one browser engine. A stage only runs inside a launch, so it takes the one of `dev hub`. Usage (cwd: the copy, SEMIO_BUILD_MODE set): bun <this file> <stage> <variant> [engine] */
import { join } from "node:path";

const root = process.cwd(), [stage, variant, engine] = process.argv.slice(2) as ["session" | "renderer-engine", string, string];
const load = (path: string) => import(join(root, path));
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", framework = "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript";
const { ScriptRouter, BundleScript } = await load(`${framework}/🧭️routing/🟦️.ts`);
const { DevScript } = await load(`${library}/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🛠️dev/🟦️.ts`);
const { rootCommandFreshCapabilitiesV1 } = await load(`${library}/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts`);
const { runWorkspaceScriptMain } = await load(`${library}/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts`);
const { withRootCommandCapacityV1 } = await load(`${library}/🏗️build/🌡️host-capacity/🟦️.ts`);
const { runPlaygroundStageV1 } = await load(`${library}/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts`);
process.env.SEMIO_PLUGIN_CATALOG = join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");

class SiteStageScript extends BundleScript {
  async run(): Promise<void> {
    const request = { variant, profile: process.env.SEMIO_BUILD_MODE, ...(stage === "renderer-engine" ? { deferPuzzle: true, engine } : {}) };
    console.log("[site-stage]", stage, variant, engine ?? "", JSON.stringify(await runPlaygroundStageV1(this.repoRoot, stage, request, { invocation: this.invocation })));
  }
}

const router = new ScriptRouter(root, root).register("dev", class extends DevScript {
  protected async loadDevHubOwnerV1() { return { Owner: SiteStageScript, packageRoot: join(root, "🌎️hub/📦️packages/🦀️rust") }; }
});
const argv = ["dev", "hub"];
await withRootCommandCapacityV1("root:dev hub", async (capacityEnvironment: Record<string, string>, capacityPending: unknown) => runWorkspaceScriptMain(router, { argv: [...argv], capacityEnvironment, capacityPending, freshCapabilities: () => rootCommandFreshCapabilitiesV1(root, argv, { ...process.env, ...capacityEnvironment }) }), {});
