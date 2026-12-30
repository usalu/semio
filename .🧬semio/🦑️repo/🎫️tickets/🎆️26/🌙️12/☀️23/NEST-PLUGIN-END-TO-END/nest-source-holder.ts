/** 📸️ Holds one component-aware Nest release source until its caller releases stdin. */
import { join } from "node:path";
const root = "/Users/ueli/Documents/semio";
const implementation = process.env.NEST_CAPTURE_IMPL || root;
const load = (path: string) => import(join(implementation, path));
const processRoot = "🧰️framework/🔨️modules/🏃️process";
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const [{ ScriptRouter, BundleScript }, { captureComponentRunSourceV1 }, { scriptCompilerAdmissionControlV1 }, { runWorkspaceScriptMain }, { rootCommandFreshCapabilitiesV1 }, { withRootCommandCapacityV1 }, { withExistingCheckoutSnapshotV1 }] = await Promise.all([
  load(`${processRoot}/📦️packages/🟦️typescript/🧭️routing/🟦️.ts`),
  load(`${plugin}/🏗️build/🧩️driver-stages/🟦️.ts`),
  load(`${processRoot}/🏗️build/🎟️capacity/🎫️lease/🟦️.ts`),
  load(`${repo}/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts`),
  load(`${repo}/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts`),
  load(`${repo}/🏗️build/🌡️host-capacity/🟦️.ts`),
  load(`${processRoot}/🏗️build/📸️checkout-snapshot/🟦️.ts`),
]);
const argv = ["components", "describe", "nest", "--profile", "release", "--facet", "browser", "--snapshot-sources"];
class HoldNestSource extends BundleScript {
  async run(segments: string[]) {
    if (JSON.stringify(segments) !== JSON.stringify(argv.slice(1))) throw Error("Exact Nest release source request required");
    const control = scriptCompilerAdmissionControlV1(this.invocation, "native:driver", 0);
    const capture = () => captureComponentRunSourceV1(root, { invocation: this.invocation, control, pluginIds: new Set(["nest"]) });
    const source = implementation === root ? await capture() : await withExistingCheckoutSnapshotV1(root, implementation, control.signal, capture);
    console.log("NEST_HELD_SOURCE " + JSON.stringify(source));
    process.stdin.resume();
    await new Promise<void>(resolve => process.stdin.once("data", () => resolve()));
  }
}
const router = new ScriptRouter(implementation, implementation).register("components", HoldNestSource);
await withRootCommandCapacityV1("root:components describe nest", async (capacityEnvironment: Record<string, string>, capacityPending: unknown) => runWorkspaceScriptMain(router, { argv, capacityEnvironment, capacityPending, freshCapabilities: async () => ({ ...await rootCommandFreshCapabilitiesV1(root, argv, { ...process.env, ...capacityEnvironment }), codeRoot: implementation }) }), {});
