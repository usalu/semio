import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { describe, expect, test } from "vitest";
import { hubConnectionSummaryV1 } from "../../🧱️elements/🔄️ShellSync/🟦️.tsx";
import { hubConnectionOperationOwnerCurrentV1 } from "../../🧱️elements/🔗️HubConnection/🔌️connection-contract/🟦️.ts";
import { SHELL_HUB_ROUTE } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";

const engineRoot = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const fixture = JSON.parse(readFileSync(join(engineRoot, "🧪️tests/🧫️fixtures", "🔗️hub-projection", "🔣️.json"), "utf8"));

type Remote = { kind: "detached" | "connecting" } | { kind: "live"; peerCount: number } | { kind: "backoff"; retryInMs: number };
type Projection = { session: "none" | "signedOut" | "signedIn"; link: "verifying" | "reachable" | "unreachable"; documents: Array<{ documentKey: string; remote: Remote }> };
type Summary = { state: string; peerCount: number; documentCount: number };

const independentSummary = (projection: Projection): Summary => {
  const documentCount = projection.documents.length;
  const kinds = new Set(projection.documents.map((document) => document.remote.kind));
  const liveCounts = projection.documents.flatMap((document) => (document.remote.kind === "live" ? [document.remote.peerCount] : []));
  const ladder: Array<[boolean, string]> = [
    [projection.session === "none", "local"],
    [projection.session === "signedOut", "signedOut"],
    [liveCounts.length > 0, "live"],
    [projection.link === "unreachable", "reconnecting"],
    [projection.link === "verifying" || kinds.has("connecting"), "connecting"],
    [kinds.has("backoff"), "reconnecting"],
  ];
  const state = ladder.find(([holds]) => holds)?.[1] ?? "online";
  return { state, peerCount: state === "live" ? Math.max(...liveCounts) : 0, documentCount };
};

describe("🔗️ target-neutral Hub projection", () => {
  

  test("the independent fold matches every session, link and multi-document vector", () => {
    for (const row of fixture.cases as Array<{ projection: Projection; expected: Summary }>) expect(independentSummary(row.projection)).toEqual(row.expected);
  });

  test("the neutral owner and latest-publication laws reject a retired connection generation", () => {
    const ownership = fixture.operationOwnership as { selectedGeneration: number; completions: Array<{ ownerGeneration: number; accepted: boolean }> };
    for (const completion of ownership.completions) {
      expect(completion.ownerGeneration === ownership.selectedGeneration).toBe(completion.accepted);
      expect(hubConnectionOperationOwnerCurrentV1({ generation: completion.ownerGeneration, connectionId: "hub-b", origin: "https://b.invalid" }, ownership.selectedGeneration, "hub-b")).toBe(completion.accepted);
    }
    const transport = fixture.transport as { publications: Array<"connecting" | "live" | "close">; expected: string; capacity: number };
    expect(transport.publications.reduce((_current, publication) => publication)).toBe(transport.expected);
    expect(transport.capacity).toBe(64);
  });

  test("React is the third-party renderer oracle for the same fold", () => {
    for (const row of fixture.cases as Array<{ projection: Projection; expected: Summary }>) {
      const statuses = row.projection.documents.map((document) => ({ persisted: true, pendingMutations: 0, remote: document.remote }));
      expect(hubConnectionSummaryV1(statuses, row.projection.session, row.projection.link)).toEqual(row.expected);
    }
  });

  test("the React workspace and host publish the neutral opener and sections", () => {
    const workspace = readFileSync(join(engineRoot, "🧱️elements", "🔗️HubConnection", "🏛️workspace", "🟦️.tsx"), "utf8");
    const hostRoot = join(engineRoot, "🧱️elements", "🏛️ShellHost");
    const host = readFileSync(join(hostRoot, "🔎️command-bar", "🔸️command", "🟦️.tsx"), "utf8");
    const commandBar = readFileSync(join(hostRoot, "🔎️command-bar", "🟦️.tsx"), "utf8");
    expect(commandBar).toContain("useCommandState(state)");
    const shellSync = readFileSync(join(engineRoot, "🧱️elements", "🔄️ShellSync", "🟦️.tsx"), "utf8");
    const signIn = readFileSync(join(engineRoot, "🧱️elements", "🔐️HubSignIn", "🟦️.tsx"), "utf8");
    const spaces = readFileSync(join(engineRoot, "🧱️elements", "🏘️SpaceBrowser", "🟦️.tsx"), "utf8");
    const labels = readFileSync(join(engineRoot, "🧱️elements", "🔗️HubConnection", "🌐️ui-labels", "🟦️.ts"), "utf8");
    expect(shellSync).toContain("framework.hub.signIn");
    expect(SHELL_HUB_ROUTE).toBe("/hub");
    expect(host).toContain("navigateHistory(SHELL_HUB_ROUTE)");
    expect(workspace).toContain("HubSignInPane");
    expect(workspace).toContain("SpaceBrowser");
    for (const id of ["os.hub.signIn.addHub", "os.hub.signIn.hubAddress", "os.hub.signIn.email", "os.hub.signIn.password"]) expect(signIn).toContain(id);
    for (const id of ["os.hub.spaces.refresh", "os.hub.spaces.search", "os.hub.spaces.members", "os.hub.invite.redeemField", "os.hub.invite.redeem"]) expect(spaces).toContain(id);
    for (const text of ["Add another hub", "Refresh spaces", "Find a space", "Members", "Invitation link or code", "Join space"]) expect(labels).toContain(text);
  });

  test("the browser host publishes every document status into the bounded wgpu projection", () => {
    const shell = readModuleTreeSource(join(engineRoot, "🧱️elements", "🐚️Shell", "🎯️targets", "🧊️wgpu", "🦀️.rs"));
    const hostRoot = join(engineRoot, "🧱️elements", "🏛️ShellHost");
    const eventHandler = readFileSync(join(hostRoot, "🧵️backbone-worker", "📬️document-event-messages", "🟦️.ts"), "utf8");
    const worker = readFileSync(join(hostRoot, "🧵️backbone-worker", "🟦️.ts"), "utf8");
    const close = readFileSync(join(hostRoot, "🗄️shell-uri-documents", "🟠️close-document", "🟦️.ts"), "utf8");
    const documents = readFileSync(join(hostRoot, "🗄️shell-uri-documents", "🟦️.ts"), "utf8");
    expect(worker).toContain("handleDocumentEventMessage({");
    expect(documents).toContain("useCloseDocumentState({");
    const transport = readFileSync(join(engineRoot, "🎯️targets", "🧊️wgpu", "🚚️browser-frame-transport", "🟦️.ts"), "utf8");
    const boot = (readFileSync(join(engineRoot, "🎯️targets", "🧊️wgpu", "🚀️browser-boot", "🟦️.ts"), "utf8") + "\n" + readFileSync(join(engineRoot, "🎯️targets", "🧊️wgpu", "🌐️browser-host", "🟦️.ts"), "utf8"));
    expect(shell).toContain("pub hub_documents: BTreeMap<String, ShellHubRemoteV1>");
    expect(shell).toContain("verified_session_authority: Option<DirectorySessionAuthorityV1>");
    expect(eventHandler).toContain("semioWgpuHubProjection?.publishDocumentStatus(runtimeKey, status.remote)");
    expect(close).toContain("semioWgpuHubProjection?.publishDocumentStatus(runtimeKey, null)");
    expect(transport).toContain('kind: "hub-document-status"');
    expect(transport).toContain('kind: "hub-document-close"');
    expect(boot).toContain('WGPU_HUB_PROJECTION_GLOBAL = "semioWgpuHubProjection"');
  });
});
