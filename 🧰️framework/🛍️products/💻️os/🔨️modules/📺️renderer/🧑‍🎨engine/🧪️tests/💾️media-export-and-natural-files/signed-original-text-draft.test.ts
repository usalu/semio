import { expect, it } from "vitest";
import Ajv from "ajv";
import law from "./original-text-draft.json";
import cases from "./signed-original-text-draft.json";
import { captureOriginalTextDraftV1, claimOriginalTextDraftV1 } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-text-draft.ts";

it("binds a signed zero-instance loan to the exact mounted owner and action", async () => {
  for (const row of cases.cases) {
    const owner = { active: true, identity: { pluginId: "plugin", appId: "app", sessionInstanceId: 4, runtimeKey: "runtime", clientInstanceId: "client" }, subscribeRetirement: () => () => {} };
    const origin = { pluginId: "plugin", appId: "app", controllerId: "controller", sessionInstanceId: 4, document: { runtimeKey: "runtime", clientInstanceId: "client", scope: { spaceId: "space", documentId: "doc" } } };
    const request = { kind: 1, maximumFileBytes: 4096, loan: { operationId: "0000000000000005", generation: "0000000000000003", instanceId: 0, documentId: "doc", baseRevision: "000000000000002a" + "00".repeat(24) }, source: { kind: "text-draft" as const, publicationRevision: law.publicationRevision, destinationDigest: law.digest } };
    const capture = captureOriginalTextDraftV1({ owner, controllerId: "controller", scope: "scope", token: {}, path: law.path, revision: law.publicationRevision, text: "draft", current: () => true });
    expect(capture.bindSigned(request, { ...origin, controllerId: "other" }, 9)).toBe(false);
    expect(capture.bindSigned(request, origin, 9)).toBe(true);
    const changed = structuredClone(request), target = structuredClone(origin);
    if (row.field === "kind") changed.kind++;
    if (row.field === "operation") changed.loan.operationId = "0000000000000006";
    if (row.field === "generation") changed.loan.generation = "0000000000000004";
    if (row.field === "instance") changed.loan.instanceId = 4;
    if (row.field === "document") changed.loan.documentId = "other";
    if (row.field === "revision") changed.source.publicationRevision = "43";
    if (row.field === "digest") changed.source.destinationDigest = "ff".repeat(32);
    if (row.field === "session") target.sessionInstanceId++;
    if (row.field === "controller") target.controllerId = "other";
    if (row.field === "runtime") target.document.runtimeKey = "other";
    if (row.field === "client") target.document.clientInstanceId = "other";
    if (row.field === "space") target.document.scope.spaceId = "other";
    expect(await claimOriginalTextDraftV1(request, origin)).toBeUndefined();
    const actionSequence = row.field === "actionSequence" ? 10 : 9;
    const oracle = new Ajv().compile({ const: { request, origin, actionSequence: 9 } });
    expect(oracle({ request: changed, origin: target, actionSequence }), row.field).toBe(row.accepted);
    const claim = await claimOriginalTextDraftV1(changed, target, { kind: "signed", actionSequence });
    expect(claim !== undefined, row.field).toBe(row.accepted);
    if (claim) {
      expect(claim.source.text).toBe("draft");
      expect(await claimOriginalTextDraftV1(request, origin, { kind: "signed", actionSequence: 9 })).toBeUndefined();
      capture.close();
      expect(claim.current()).toBe(false);
    } else capture.close();
  }
});
