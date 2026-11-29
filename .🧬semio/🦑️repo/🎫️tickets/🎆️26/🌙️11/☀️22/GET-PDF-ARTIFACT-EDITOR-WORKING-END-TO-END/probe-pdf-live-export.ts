/** 🤖️ Exercises a declared PDF agent action and checks the separate browser chrome download. */
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join } from "node:path";
import type { Page } from "playwright";
import { clickUncovered, out, root, unfoldActionsRail } from "./journey-kit.ts";
import { python } from "./command-python.ts";
import { CONNECTED_FILE } from "./connected-pdf-evidence.mjs";
import { spawnRawMcp } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🟦️.ts";
import { requireMcpBinary } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️binary/🟦️.ts";
import { hubProbeCall, hubProbeSignIn } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️testkit/📡️client-probe/🟦️.ts";
import { protectOwnerOnly } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔐️owner-only/🟦️.ts";

type Author = Readonly<{ page: Page; human: Readonly<{ email: string; password: string }> }>;
type ToolResult = { isError?: boolean; structuredContent?: Record<string, unknown> };

export async function insertThroughLiveMcp(author: Author, hub: string, spaceId: string, artifactId: string, marker: string) {
  if (!process.env.S_AGENT_BRIDGE_DIR) throw new Error("The browser host and MCP child require the same isolated S_AGENT_BRIDGE_DIR");
  const bin = requireMcpBinary(root);
  const token = await hubProbeSignIn(hub, author.human.email, author.human.password, "pdf-agent-acceptance");
  const delegation = await hubProbeCall(hub, "POST", "/auth/agent-delegations", token, JSON.stringify({
    schema: "semio.hub.auth.agent-delegation-create/v1", spaceId, agentLabel: "PDF editing acceptance", audience: "edit", ttlSecs: 900,
  }));
  const delegationId = delegation.json?.delegationId;
  const agentToken = delegation.json?.token;
  if (typeof delegationId !== "string" || typeof agentToken !== "string") throw new Error(`The hub refused a scoped agent delegation with status ${delegation.status}`);

  let privateDir: string | undefined;
  try {
    privateDir = await mkdtemp(join(out, "agent-"));
    protectOwnerOnly(privateDir, "directory");
    const credential = join(privateDir, "credential.json");
    await writeFile(credential, JSON.stringify({ schema: "semio.hub.agent-credential/v1", hubOrigin: hub, spaceId, audience: "edit", token: agentToken }), { mode: 0o600 });
    protectOwnerOnly(credential, "file");
    const agent = spawnRawMcp(bin, ["stdio", "--hub", hub, "--space", spaceId, "--credential-file", credential, "--scopes", "workspace.read,artifact.read,artifact.write,ui.observe,ui.control"]);
    try {
      await agent.request("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "pdf-agent-acceptance", version: "1" } }, 60_000);
      agent.writeRaw(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }));
      await author.page.locator('[data-semio-agent-bridge-status="open"]').first().waitFor({ state: "attached", timeout: 45_000 });
      const call = async (name: string, args: Record<string, unknown>) => {
        const answer = await agent.request("tools/call", { name, arguments: args }, 60_000);
        const result = answer.result as ToolResult | undefined;
        if (!result || result.isError || !result.structuredContent) throw new Error(`The authenticated MCP refused ${name}`);
        return result.structuredContent;
      };
      const context = await call("context_resolve", { locale: "en" });
      if (context.channel !== "shell" || context.principal !== `agent:${delegationId}`) throw new Error("MCP must resolve the delegated principal on the live shell");
      const opened = await call("artifact_open", { artifactId });
      if (opened.artifactId !== artifactId) throw new Error("MCP must open the same shared PDF");
      const appId = "s.stdio.pdf@1.7/*#editor";
      const capabilityId = `stdio-pdf.${appId}.cmd.insert-text`;
      const described = await call("capabilities_describe", { capabilityId });
      const audience = described.audience;
      if (described.id !== capabilityId || audience !== "agent") throw new Error("The exact Insert Text command must be available in the agent capability audience");
      const prepared = await call("action_prepare", { capabilityId, input: { page: 1, x: 72, y: 666, text: marker, height: 12 }, target: { pluginId: "stdio-pdf", appId, artifactRef: artifactId } });
      if (typeof prepared.preparedHandle !== "string") throw new Error("Insert Text must return a prepared handle");
      const baseline = prepared.expectedRevision as Record<string, unknown> | undefined;
      if (baseline?.artifactId !== artifactId || typeof baseline.headEditId !== "string") throw new Error("Insert Text must prepare against the current shared PDF revision");
      const invoked = await call("action_invoke", { preparedActionHandle: prepared.preparedHandle });
      if (invoked.status !== "SUCCEEDED") throw new Error(`The prepared PDF insert returned ${invoked.status}`);
      const before = invoked.revisionBefore as Record<string, unknown> | undefined;
      const after = invoked.revisionAfter as Record<string, unknown> | undefined;
      if (before?.artifactId !== artifactId || before.headEditId !== baseline.headEditId || after?.artifactId !== artifactId
        || typeof after.headEditId !== "string" || after.headEditId === before.headEditId) {
        throw new Error("The prepared PDF insert must advance exactly the observed artifact head");
      }
      return { pass: true, channel: context.channel, status: invoked.status, capabilityId, audience, baseline, before, after };
    } finally {
      await agent.close();
    }
  } finally {
    if (privateDir !== undefined) await rm(privateDir, { recursive: true, force: true });
    const revoked = await hubProbeCall(hub, "DELETE", `/auth/agent-delegations/${encodeURIComponent(delegationId)}`, token);
    if (revoked.status !== 204) throw new Error(`The Hub did not revoke the test delegation, status ${revoked.status}`);
  }
}

/** 📥️ Downloads through the browser Save action using the PDF editor's declared native export. */
export async function saveThroughChrome(page: Page, ...markers: string[]) {
  await unfoldActionsRail(page);
  const action = '[data-slot="window-action-pane"] [id="action.saveArtifactFile"]';
  const [download, pressed] = await Promise.all([
    page.waitForEvent("download", { timeout: 90_000 }),
    clickUncovered(page, action),
  ]);
  const path = join(out, CONNECTED_FILE);
  await download.saveAs(path);
  const checked = Bun.spawnSync([...python, join(import.meta.dir, "oracle-content.py"), "live-export", path, ...markers], { stdout: "pipe", stderr: "pipe" });
  const oracle = [checked.stdout, checked.stderr].map(bytes => new TextDecoder().decode(bytes)).join("").trim();
  const sha256 = createHash("sha256").update(await readFile(path)).digest("hex");
  return { pass: pressed === "ok" && checked.exitCode === 0, audience: "chrome", action: "saveArtifactFile", declaration: "exportMediaFile", suggested: download.suggestedFilename(), sha256, markers, oracle };
}
