#!/usr/bin/env repo
/** 🔌️ Runs the Layout reconnect candidate under one authentic isolated Hub owner. */
import { randomBytes } from "node:crypto";
import { join } from "node:path";
import { BundleScript, ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { captureOwnedCommandResultV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
import { withBuiltLocalHubHostV1, withLocalHubHostTaskV1, startLocalHub, waitForReadiness } from "../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts";

const root = findWorkspaceRoot(import.meta.dirname);
const candidate = join(import.meta.dirname, "layout-reconnect-candidate.mjs");
class Reconnect extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw Error("Reconnect accepts no arguments");
    const value = process.env.SEMIO_PROBE_URL;
    if (!value) throw Error("SEMIO_PROBE_URL is required");
    let url: URL;
    try { url = new URL(value); } catch { throw Error("A local Layout WGPU endpoint is required"); }
    if (url.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(url.hostname) || url.username || url.password || url.searchParams.get("plugin") !== "layout") throw Error("A local Layout WGPU endpoint is required");
    const phase = scriptCompilerAdmissionControlV1(this.invocation, "layout:reconnect-hub", 0);
    await withBuiltLocalHubHostV1(this.invocation, phase, (host, context) => withLocalHubHostTaskV1(host, context.control, async actual => {
      const password = randomBytes(24).toString("base64url");
      const users = [{ email: "layout-a@example.org", name: "Layout A" }, { email: "layout-b@example.org", name: "Layout B" }];
      for (const user of users) {
        const result = await captureOwnedCommandResultV1(actual.binaryPath, ["credential", "set", "--email", user.email, "--display-name", user.name], actual.workspace, { control: actual.control, env: { ...actual.environment, OS_HUB_DATA: actual.dataRoot }, input: { version: 1, text: password }, output: { maximumBytes: 65536, maximumLines: 512 } });
        if (result.status !== 0 || result.signal !== null) throw Error("Isolated Hub credential bootstrap failed");
      }
      const hub = await startLocalHub(host, [{ profileId: "developer", subject: "local-developer-01", displayName: "Local Developer", allowedClientClasses: ["native", "mcp"] }], { capture: true, credentialSignIn: true });
      await waitForReadiness(hub, true);
      const env = { ...process.env, SEMIO_LAYOUT_HUB: "http://127.0.0.1:" + hub.port, SEMIO_PROBE_URL: value, SEMIO_TWO_HUMAN_USER1_EMAIL: users[0]!.email, SEMIO_TWO_HUMAN_USER1_PASSWORD: password, SEMIO_TWO_HUMAN_USER2_EMAIL: users[1]!.email, SEMIO_TWO_HUMAN_USER2_PASSWORD: password };
      const result = await captureOwnedCommandResultV1("bun", [candidate], root, { control: actual.control, env, output: { maximumBytes: 65536, maximumLines: 512 } });
      if (result.status !== 0 || result.signal !== null) throw Error("Reconnect candidate failed; see its sanitized report");
    }));
  }
}
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(new ScriptRouter(root, root).register("reconnect", Reconnect), {
  argv: ["reconnect"],
  freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "@semio-tech/hub-renderer-wgpu:collaboration-check"], process.env),
});
