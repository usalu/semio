import { expect, it } from "vitest";
import law from "./original-text-draft.json";
import { captureOriginalTextDraftV1, claimOriginalTextDraftV1 } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-text-draft.ts";

it("matches only the exact pending owner and actor source", async () => {
  for (const row of law.cases) {
    let active = true, current = true;
    const owner = { get active() { return active; }, identity: { pluginId: "plugin", appId: "app", sessionInstanceId: 4, runtimeKey: "runtime", clientInstanceId: "client" }, subscribeRetirement: () => () => {} };
    const origin = { pluginId: "plugin", appId: "app", controllerId: "controller", sessionInstanceId: 4, document: { runtimeKey: "runtime", clientInstanceId: "client", scope: { spaceId: "space", documentId: "doc" } } };
    const capture = captureOriginalTextDraftV1({ owner, controllerId: "controller", scope: "scope", token: {}, path: law.path, revision: law.publicationRevision, text: "draft", current: () => current });
    expect(capture.bind({ operationId: "5", generation: "3" })).toBe(true);
    const request = { kind: 1, maximumFileBytes: 4096, loan: { operationId: "0000000000000005", generation: "0000000000000003", instanceId: 4, documentId: "doc", baseRevision: "000000000000002a" + "00".repeat(24) }, source: { kind: "text-draft" as const, publicationRevision: law.publicationRevision, destinationDigest: law.digest } };
    if (row.change === "operation") request.loan.operationId = "0000000000000006";
    if (row.change === "generation") request.loan.generation = "0000000000000004";
    if (row.change === "instance") request.loan.instanceId = 5;
    if (row.change === "document") request.loan.documentId = "other";
    if (row.change === "controller") origin.controllerId = "other";
    if (row.change === "digest") request.source.destinationDigest = "ff".repeat(32);
    if (row.change === "publication") request.source.publicationRevision = "43";
    if (row.change === "canonical") request.loan.baseRevision = "000000000000002b" + "00".repeat(24);
    if (row.change === "superseded") current = false;
    if (row.change === "retired") active = false;
    const claim = await claimOriginalTextDraftV1(request, origin);
    expect(claim !== undefined, row.name).toBe(row.accepted);
    if (claim) { expect(claim.source.text).toBe("draft"); current = false; expect(claim.current()).toBe(false); }
    capture.close();
  }
});
