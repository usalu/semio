import {BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION} from "@semio-tech/framework/browser-bundle/action-handoff";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { parseBrowserActorOperationCompletionV1, type BrowserActorActionRequestV1, type BrowserActorOperationCompletionV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import capacity from "./🧫️fixtures/operation-capacity.json" with { type: "json" };

const { kind: _kind, payload: _payload, ...owner } = fixture.request;
const started = { operationId: "18446744073709551615", generation: "0" };
const clientInstanceId = "2ed849c7-6e0c-44be-9acf-3b2dc555bbfa";
const terminal = {
  ...owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, kind: "browser-actor-operation-completion", started,
} satisfies BrowserActorOperationCompletionV1;

test("operation completions have a closed schema and survive the Backbone wire", () => {
  const validate = new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/operationCompletion" });
  const fault = { ...terminal, fault: "interactive-job.cancelled: Abgebrochen" };
  for (const response of [terminal, fault, { ...terminal, artifactPublished: true }]) {
    expect(validate(response)).toBe(true);
    expect(parseBrowserActorOperationCompletionV1(response)).toEqual(response);
    const workerMessage = { ...response, clientInstanceId };
    expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(workerMessage))).toEqual(workerMessage);
  }
  for (const response of [
    { ...terminal, started: { ...started, operationId: "0" } },
    { ...terminal, started: { ...started, operationId: "18446744073709551616" } },
    { ...terminal, started: { ...started, generation: "00" } },
    { ...terminal, fault: "x".repeat(4097) },
    { ...terminal, revision: "9" },
    { ...terminal, artifactPublished: false },
    { ...terminal, artifactPublished: "true" },
  ]) {
    expect(validate(response)).toBe(false);
    expect(() => parseBrowserActorOperationCompletionV1(response)).toThrow();
  }
  expect(() => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...terminal, clientInstanceId: "" }))).toThrow();
});

function command(observeOperation = true) {
  let sent!: BrowserActorActionRequestV1;
  const mailbox = new BrowserActorActionMailboxV1(request => { sent = request; });
  const admitted = mailbox.dispatchCommand({ ...owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION }, fixture.actionInvocation, fixture.commandViewState, observeOperation);
  const response = { ...fixture.acknowledged, commit: null, actionSequence: sent.actionSequence, started };
  return { mailbox, sent, admitted, response, event: { ...terminal, actionSequence: sent.actionSequence } };
}

test("one authenticated admission can claim its early completion once", async () => {
  const { mailbox, sent, admitted, response, event } = command();
  try {
    const validate = new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/request" });
    expect(sent.operationCompletion).toBe(true);
    expect(validate(sent)).toBe(true);
    expect(validate({ ...sent, operationCompletion: false })).toBe(false);
    expect(validate({ ...fixture.request, operationCompletion: true })).toBe(false);
    const workerMessage = { ...sent, clientInstanceId };
    expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(workerMessage))).toEqual(workerMessage);
    expect(mailbox.acceptOperationCompletion({ ...event, activationGeneration: "42" })).toBe(false);
    expect(mailbox.acceptOperationCompletion(event)).toBe(true);
    expect(mailbox.settle(response)).toBe(true);
    const reply = await admitted;
    const received: BrowserActorOperationCompletionV1[] = [];
    mailbox.watchOperationCompletion({ ...reply }, completion => received.push(completion));
    expect(received).toEqual([]);
    mailbox.watchOperationCompletion(reply, completion => received.push(completion));
    expect(received).toEqual([event]);
    expect(mailbox.acceptOperationCompletion(event)).toBe(false);
  } finally {
    mailbox.close("test settled");
  }
});

test("admission without operation observation cannot receive a completion", async () => {
  const { mailbox, sent, admitted, response, event } = command(false);
  try {
    expect(sent.operationCompletion).toBeUndefined();
    expect(mailbox.acceptOperationCompletion(event)).toBe(false);
    expect(mailbox.settle(response)).toBe(true);
    await admitted;
    expect(mailbox.acceptOperationCompletion(event)).toBe(false);
  } finally {
    mailbox.close("test settled");
  }
});

test("a terminal must match both operation and generation and cannot outlive its subscriber", async () => {
  const { mailbox, admitted, response, event } = command();
  try {
    expect(mailbox.acceptOperationCompletion({ ...event, started: { ...started, generation: "7" } })).toBe(true);
    expect(mailbox.settle(response)).toBe(true);
    const received: BrowserActorOperationCompletionV1[] = [];
    const stop = mailbox.watchOperationCompletion(await admitted, completion => received.push(completion));
    expect(received).toEqual([]);
    expect(mailbox.acceptOperationCompletion({ ...event, started: { ...started, generation: "7" } })).toBe(false);
    expect(mailbox.acceptOperationCompletion({ ...event, started: { ...started, operationId: "1" } })).toBe(false);
    expect(mailbox.acceptOperationCompletion({ ...event, surfaceRevision: event.surfaceRevision + 1 })).toBe(false);
    stop();
    expect(mailbox.acceptOperationCompletion(event)).toBe(false);
    expect(received).toEqual([]);
  } finally {
    mailbox.close("test settled");
  }
});

test("completion capacity refuses fresh work before send and preserves all admitted terminals", async () => {
  const sent: BrowserActorActionRequestV1[] = [];
  const mailbox = new BrowserActorActionMailboxV1(request => sent.push(request));
  const dispatch = (observe = true) => mailbox.dispatchCommand({ ...owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION }, fixture.actionInvocation, fixture.commandViewState, observe);
  let oldest: Awaited<ReturnType<typeof dispatch>> | undefined;
  let latest: Awaited<ReturnType<typeof dispatch>> | undefined;
  const received: BrowserActorOperationCompletionV1[] = [];
  try {
    for (let index = 0; index < capacity.maximumObserved; index += 1) {
      const admitted = dispatch();
      const request = sent.at(-1)!;
      expect(mailbox.settle({ ...fixture.acknowledged, actionSequence: request.actionSequence, started })).toBe(true);
      latest = await admitted;
      if (index === 0) {
        oldest = latest;
        mailbox.watchOperationCompletion(oldest, completion => received.push(completion));
      }
    }
    const blocked = dispatch();
    void blocked.catch(() => {});
    expect(sent).toHaveLength(capacity.maximumObserved);
    await expect(blocked).rejects.toThrow(capacity.refusal);

    const control = dispatch(false);
    expect(sent).toHaveLength(capacity.maximumObserved + 1);
    expect(mailbox.settle({ ...fixture.acknowledged, actionSequence: sent.at(-1)!.actionSequence })).toBe(true);
    await control;

    const first = { ...terminal, actionSequence: oldest!.actionSequence };
    expect(mailbox.acceptOperationCompletion(first)).toBe(true);
    expect(received).toEqual([first]);
    const replacement = dispatch();
    expect(sent).toHaveLength(capacity.maximumObserved + 2);
    expect(mailbox.settle({ ...fixture.acknowledged, actionSequence: sent.at(-1)!.actionSequence, started })).toBe(true);
    await replacement;

    expect(mailbox.releaseOperationCompletion({ ...latest! })).toBe(false);
    expect(mailbox.releaseOperationCompletion(latest!)).toBe(true);
    expect(mailbox.acceptOperationCompletion({ ...terminal, actionSequence: latest!.actionSequence })).toBe(false);
  } finally {
    mailbox.close("test settled");
  }
});

test("publication acknowledgement belongs to the exact observed result and is posted once", async () => {
  let sent!: BrowserActorActionRequestV1;
  const receipts: unknown[] = [];
  const mailbox = new BrowserActorActionMailboxV1(request => { sent = request; }, 30_000, 32, undefined,
    (receipt) => { receipts.push(receipt); return true; });
  try {
    const admitted = mailbox.dispatchCommand({ ...owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION }, fixture.actionInvocation, fixture.commandViewState, false, true);
    void admitted.catch(() => {});
    expect(sent.publicationReceipt).toBe(true);
    expect(mailbox.settle({ ...fixture.acknowledged, actionSequence: sent.actionSequence })).toBe(true);
    const result = await admitted;
    expect(mailbox.acknowledgePublication({ ...result }, "applied")).toBe(false);
    expect(mailbox.acknowledgePublication(result, "unavailable")).toBe(true);
    expect(mailbox.acknowledgePublication(result, "applied")).toBe(false);
    expect(receipts).toEqual([{ ...owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, actionSequence: sent.actionSequence, kind: "browser-actor-publication-receipt", status: "unavailable" }]);

    const plain = mailbox.dispatchCommand({ ...owner, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION }, fixture.actionInvocation, fixture.commandViewState);
    expect(sent.publicationReceipt).toBeUndefined();
    expect(mailbox.settle({ ...fixture.acknowledged, actionSequence: sent.actionSequence })).toBe(true);
    expect(mailbox.acknowledgePublication(await plain, "applied")).toBe(false);
    expect(receipts).toHaveLength(1);
  } finally { mailbox.close("test settled"); }
});
