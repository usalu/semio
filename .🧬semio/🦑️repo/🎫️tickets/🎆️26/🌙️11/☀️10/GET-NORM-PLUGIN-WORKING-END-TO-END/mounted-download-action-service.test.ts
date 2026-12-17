import { expect, test } from "bun:test";
import Ajv from "ajv";
import { resolve } from "node:path";
import { readFile } from "node:fs/promises";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { parseBrowserActorActionRequestV1 } from "@semio-tech/framework/browser-bundle/action-handoff";

const actor = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation");
const { ReservationPollLanes } = await import(resolve(actor, "🛤️poll-lanes/🟦️.ts"));
const { ReservationActionDispatch } = await import(resolve(actor, "🎯️action-dispatch/🟦️.ts"));
const fixture = JSON.parse(await readFile(resolve(actor, "🎯️action-dispatch/🧪️tests/🔣️.json"), "utf8"));
const schema = JSON.parse(await readFile(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json"), "utf8"));

test("mounted actions cross the addressed serialized actor and preserve page and closure receipts", async () => {
  const calls: unknown[] = [];
  const child = { async invoke(path: string[], args: unknown[]) {
    calls.push([path, args]);
    const action = args[5];
    return action === "read" ? { chunk: { offset: 0n, bytes: Uint8Array.from([1, 2, 3]), outputClosed: false }, acknowledged: false, sourceClosed: false }
      : action === "acknowledge" ? { chunk: undefined, acknowledged: true, sourceClosed: false }
      : { chunk: undefined, acknowledged: false, sourceClosed: true };
  } };
  const session = { pendingUiPatch: null, viewRefresh: null, child, closed: false, pollTail: Promise.resolve(), turnTail: Promise.resolve(), lease: { fields: () => ({ scope: fixture.owner.scope, surface: { surfaceId: fixture.owner.verifiedSurfaceId, windowKindId: "terrain" } }) }, renderedSurfaceRevisions: new Map([["terrain", 3]]), generation: BigInt(fixture.owner.activationGeneration), lastActionSequence: 0 };
  const hub: any = { session, backbone: { assertDocumentOwnerCurrent() {} } };
  hub.lanes = new ReservationPollLanes(hub); const dispatch = new ReservationActionDispatch(hub);
  const ajv = new Ajv({ strict: true }); ajv.addSchema(schema);
  const requestSchema = ajv.getSchema(schema.$id + "#/definitions/request")!;
  const resultSchema = ajv.getSchema(schema.$id + "#/definitions/result")!;
  let mailbox: BrowserActorActionMailboxV1;
  mailbox = new BrowserActorActionMailboxV1(request => {
    expect(requestSchema(request)).toBe(true);
    void dispatch.dispatchAction(request).then(result => { expect(resultSchema(result)).toBe(true); expect(mailbox.settle(result)).toBe(true); });
  });
  const owner = parseBrowserActorActionRequestV1({ ...fixture.owner, actionSequence: 1, kind: "browser-actor-action", payload: { kind: "segmented-download", operationId: fixture.operationId } });
  const operation = BigInt(fixture.operationId);
  expect(await mailbox.mountedDownloadStep(owner, operation, 7n, 0n, 0, "read")).toEqual({ chunk: { offset: 0n, bytes: Uint8Array.from([1, 2, 3]), outputClosed: false }, acknowledged: false, sourceClosed: false });
  expect((await mailbox.mountedDownloadStep(owner, operation, 7n, 0n, 3, "acknowledge")).acknowledged).toBe(true);
  expect((await mailbox.mountedDownloadStep(owner, operation, 7n, 3n, 0, "close")).sourceClosed).toBe(true);
  expect(calls).toEqual([[ ["jobs", "mountedDownloadStep"], [0, operation, 7n, 0n, 0, "read"] ], [ ["jobs", "mountedDownloadStep"], [0, operation, 7n, 0n, 3, "acknowledge"] ], [ ["jobs", "mountedDownloadStep"], [0, operation, 7n, 3n, 0, "close"] ]]);
});


test("mounted receipts reject foreign operation and offset before settling", async () => {
  let request: any;
  const mailbox = new BrowserActorActionMailboxV1(value => { request = value; });
  const owner = parseBrowserActorActionRequestV1({ ...fixture.owner, actionSequence: 1, kind: "browser-actor-action", payload: { kind: "segmented-download", operationId: fixture.operationId } });
  const operation = BigInt(fixture.operationId);
  const pending = mailbox.mountedDownloadStep(owner, operation, 7n, 0n, 0, "read");
  const reply = { ...request, kind: "browser-actor-action-result", outcome: "guest-applied", mutationCount: 0, commit: null, hostEffects: [], historyPatches: [], mountedDownload: { operationId: String(operation + 1n), chunk: { offset: "0", bytes: [1], outputClosed: false }, acknowledged: false, sourceClosed: false } };
  delete reply.payload;
  expect(mailbox.settle(reply)).toBe(false);
  reply.mountedDownload.operationId = String(operation);
  reply.mountedDownload.chunk.offset = "1";
  expect(mailbox.settle(reply)).toBe(false);
  reply.mountedDownload.chunk.offset = "0";
  expect(mailbox.settle(reply)).toBe(true);
  expect((await pending).chunk?.bytes).toEqual(Uint8Array.from([1]));
});
