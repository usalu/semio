/** 🤖️ Exercises a declared PDF agent action and checks the separate browser chrome download. */
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join } from "node:path";
import type { Page } from "playwright";
import { out, pdfPaneControls, root } from "./journey-kit.ts";
import { python } from "./command-python.ts";
import { CONNECTED_FILE, CONNECTED_AGENT_FILE } from "./connected-pdf-evidence.mjs";
import { spawnRawMcp } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🟦️.ts";
import { requireMcpBinary } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️binary/🟦️.ts";
import { hubProbeCall, hubProbeSignIn } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️testkit/📡️client-probe/🟦️.ts";
import { protectOwnerOnly } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔐️owner-only/🟦️.ts";

type Author = Readonly<{ page: Page; human: Readonly<{ email: string; password: string }> }>;
type ToolResult = { isError?: boolean; structuredContent?: Record<string, unknown> };
type GatewayCall = (name: string, args: Record<string, unknown>) => Promise<Record<string, unknown>>;

async function withReadGateway<T>(peer: Author, hub: string, spaceId: string, artifactId: string, run: (call: GatewayCall, principal: string) => Promise<T>): Promise<T> {
  const token = await hubProbeSignIn(hub, peer.human.email, peer.human.password, "pdf-peer-observer");
  const delegation = await hubProbeCall(hub, "POST", "/auth/agent-delegations", token, JSON.stringify({ schema: "semio.hub.auth.agent-delegation-create/v1", spaceId, agentLabel: "PDF peer observation", audience: "edit", ttlSecs: 900 }));
  const id = delegation.json?.delegationId, credentialToken = delegation.json?.token;
  if (typeof id !== "string" || typeof credentialToken !== "string") throw new Error(`The Hub refused the second human's delegation: ${delegation.status}`);
  let directory: string | undefined;
  try {
    directory = await mkdtemp(join(out, "peer-agent-"));
    protectOwnerOnly(directory, "directory");
    const credential = join(directory, "credential.json");
    await writeFile(credential, JSON.stringify({ schema: "semio.hub.agent-credential/v1", hubOrigin: hub, spaceId, audience: "edit", token: credentialToken }), { mode: 0o600 });
    protectOwnerOnly(credential, "file");
    const gateway = spawnRawMcp(requireMcpBinary(root), ["stdio", "--hub", hub, "--space", spaceId, "--credential-file", credential, "--scopes", "workspace.read,artifact.read,ui.observe"]);
    try {
      await gateway.request("initialize", { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "pdf-peer-observer", version: "1" } }, 60_000);
      gateway.writeRaw(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }));
      await peer.page.locator('[data-semio-agent-bridge-status="open"]').first().waitFor({ state: "attached", timeout: 45_000 });
      const call: GatewayCall = async (name, args) => {
        const answer = await gateway.request("tools/call", { name, arguments: args }, 60_000);
        const result = answer.result as ToolResult | undefined;
        if (!result || result.isError || !result.structuredContent) throw new Error(`The second human's MCP refused ${name}`);
        return result.structuredContent;
      };
      const context = await call("context_resolve", { locale: "en" });
      if (context.channel !== "shell" || context.principal !== `agent:${id}`) throw new Error("Second MCP did not bind its own delegated principal to its shell");
      if ((await call("artifact_open", { artifactId })).artifactId !== artifactId) throw new Error("Second MCP did not open the shared PDF");
      return await run(call, `agent:${id}`);
    } finally { await gateway.close(); }
  } finally {
    if (directory) await rm(directory, { recursive: true, force: true });
    const revoked = await hubProbeCall(hub, "DELETE", `/auth/agent-delegations/${encodeURIComponent(id)}`, token);
    if (revoked.status !== 204) throw new Error(`The Hub did not revoke the second delegation: ${revoked.status}`);
  }
}

export async function insertThroughLiveMcp(author: Author, peer: Author, hub: string, spaceId: string, artifactId: string, marker: string, observe: (present: boolean) => Promise<boolean[]>) {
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
      return await withReadGateway(peer, hub, spaceId, artifactId, async (peerCall, peerPrincipal) => {
      if (context.principal === peerPrincipal) throw new Error("Human delegations must be distinct");
      const opened = await call("artifact_open", { artifactId });
      if (opened.artifactId !== artifactId) throw new Error("MCP must open the same shared PDF");
      const appId = "s.stdio.pdf@1.7/*#editor";
      const capabilityId = `stdio-pdf.${appId}.cmd.insert-text`;
      const input = { page: 1, x: 72, y: 666, text: marker, height: 12 };
      const target = { pluginId: "stdio-pdf", appId, artifactRef: artifactId };
      const prepare = () => call("action_prepare", { capabilityId, input, target });
      const head = async () => {
        const probe = await prepare();
        if (typeof probe.preparedHandle !== "string") throw new Error("Head probe did not return a handle");
        await call("action_cancel", { preparedActionHandle: probe.preparedHandle });
        const revision = probe.expectedRevision as Record<string, unknown> | undefined;
        if (revision?.artifactId !== artifactId || typeof revision.headEditId !== "string") throw new Error("Head probe did not name the shared artifact");
        return revision.headEditId;
      };
      const snapshot = async (gateway: GatewayCall) => {
        const result = await gateway("artifact_snapshot", { artifactId });
        const envelope = result.untrusted as { schema?: string; content?: { packBase64?: unknown; sprBase64?: unknown } } | undefined;
        const body = envelope?.content;
        if (result.artifactId !== artifactId || envelope?.schema !== "semio.mcp.untrusted-content/v1" || typeof body?.packBase64 !== "string" || !body.packBase64 || typeof body.sprBase64 !== "string" || !body.sprBase64) throw new Error("Snapshot did not return the full shared document");
        return createHash("sha256").update(body.packBase64).update(".").update(body.sprBase64).digest("hex");
      };
      const described = await call("capabilities_describe", { capabilityId });
      const audience = described.audience;
      if (described.id !== capabilityId || audience !== "agent") throw new Error("The exact Insert Text command must be available in the agent capability audience");
      const phase = async (present: boolean) => {
        const peers = await observe(present);
        if (peers.length !== 2 || peers.some(value => !value)) throw new Error("Both human views must converge before reading their documents");
        for (const deadline = Date.now() + 30_000; Date.now() < deadline;) {
          const firstHead = await head();
          const first = await snapshot(call), second = await snapshot(peerCall), stable = await snapshot(call), peerStable = await snapshot(peerCall);
          const lastHead = await head();
          if (firstHead === lastHead && first === second && first === stable && first === peerStable) return { head: lastHead, digest: first, peerDigests: [stable, peerStable], peers };
          await new Promise(resolve => setTimeout(resolve, 250));
        }
        throw new Error("The two delegated local documents did not converge to a stable digest");
      };
      const initial = await phase(false);
      const initialDigest = initial.digest;
      const prepared = await prepare();
      if (typeof prepared.preparedHandle !== "string") throw new Error("Insert Text must return a prepared handle");
      const baseline = prepared.expectedRevision as Record<string, unknown> | undefined;
      if (baseline?.artifactId !== artifactId || typeof baseline.headEditId !== "string" || baseline.headEditId !== initial.head) throw new Error("Insert Text must prepare against the current shared PDF revision");
      const invoked = await call("action_invoke", { preparedActionHandle: prepared.preparedHandle });
      if (invoked.status !== "SUCCEEDED") throw new Error(`The prepared PDF insert returned ${invoked.status}`);
      const before = invoked.revisionBefore as Record<string, unknown> | undefined;
      const after = invoked.revisionAfter as Record<string, unknown> | undefined;
      if (before?.artifactId !== artifactId || before.headEditId !== baseline.headEditId || after?.artifactId !== artifactId
        || typeof after.headEditId !== "string" || after.headEditId === before.headEditId) {
        throw new Error("The prepared PDF insert must advance exactly the observed artifact head");
      }
      const undoToken = invoked.undoToken;
      if (typeof undoToken !== "string" || !undoToken) throw new Error("The committed edit returned no undo token");
      const inserted = await phase(true);
      if (inserted.head !== after.headEditId || inserted.digest === initialDigest || inserted.peers.some(value => !value)) throw new Error("Insert was not observed on both peers at the committed head");
      const undo = await call("history_undo", { undoToken });
      if (!(Number(undo.members) > 0) || !Array.isArray(undo.warnings) || undo.warnings.length) throw new Error("MCP undo did not settle every member");
      const undone = await phase(false);
      if (undone.head !== baseline.headEditId || undone.digest === inserted.digest || undone.peers.some(value => !value)) throw new Error("Undo was not observed on both peers at the baseline head");
      const redo = await call("history_redo", { undoToken });
      if (!(Number(redo.members) > 0) || !Array.isArray(redo.warnings) || redo.warnings.length) throw new Error("MCP redo did not settle every member");
      const redone = await phase(true);
      if (redone.head === undone.head || redone.digest === undone.digest || redone.peers.some(value => !value)) throw new Error("Redo was not observed on both peers at the new head");
      const exported = await call("artifact_export", { artifactId, format: "artifact:native" });
      const envelope = exported.untrusted as { schema?: string; content?: { contentBase64?: unknown } } | undefined;
      const encoded = envelope?.content?.contentBase64;
      if (exported.artifactId !== artifactId || exported.format !== "artifact:native" || envelope?.schema !== "semio.mcp.untrusted-content/v1" || typeof encoded !== "string" || !encoded) throw new Error("MCP did not export the PDF native port");
      const bytes = Buffer.from(encoded, "base64");
      if (bytes.toString("base64") !== encoded || bytes.length !== exported.contentBytes) throw new Error("MCP export bytes did not match their receipt");
      const path = join(out, CONNECTED_AGENT_FILE);
      await writeFile(path, bytes);
      const checked = Bun.spawnSync([...python, join(import.meta.dir, "oracle-content.py"), "live-export", path, "Shared PDF caret probe", marker], { stdout: "pipe", stderr: "pipe" });
      const saved = { ...await phase(true), pass: checked.exitCode === 0, format: exported.format, sha256: createHash("sha256").update(bytes).digest("hex") };
      if (!saved.pass || saved.head !== redone.head || saved.digest !== redone.digest || saved.peers.some(value => !value)) throw new Error("MCP export failed reader, custody, or peer verification");
      return { pass: true, channel: context.channel, peerChannel: "shell", principals: [context.principal, peerPrincipal], status: invoked.status, capabilityId, audience, baseline, before, after, initial, initialDigest, inserted, undone, redone, undo: { members: undo.members, warnings: undo.warnings }, redo: { members: redo.members, warnings: redo.warnings }, saved };
      });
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
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 90_000 }),
    pdfPaneControls(page).press("saveArtifactFile").then(pressed => {
      if (pressed !== "ok") throw new Error(`Save File did not execute: ${pressed}`);
    }),
  ]);
  const path = join(out, CONNECTED_FILE);
  await download.saveAs(path);
  const checked = Bun.spawnSync([...python, join(import.meta.dir, "oracle-content.py"), "live-export", path, ...markers], { stdout: "pipe", stderr: "pipe" });
  const oracle = [checked.stdout, checked.stderr].map(bytes => new TextDecoder().decode(bytes)).join("").trim();
  const sha256 = createHash("sha256").update(await readFile(path)).digest("hex");
  return { pass: checked.exitCode === 0, audience: "chrome", action: "saveArtifactFile", declaration: "exportMediaFile", suggested: download.suggestedFilename(), sha256, markers, oracle };
}
