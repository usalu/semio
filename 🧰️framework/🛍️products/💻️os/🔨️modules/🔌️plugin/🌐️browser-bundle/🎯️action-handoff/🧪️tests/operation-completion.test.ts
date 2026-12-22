import { expect, test } from "bun:test";
import Ajv from "ajv";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { parseBrowserActorOperationCompletionV1, type BrowserActorActionRequestV1, type BrowserActorOperationCompletionV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const { kind: _kind, payload: _payload, ...owner } = fixture.request;
const started = { operationId: "18446744073709551615", generation: "0" };
const clientInstanceId = "2ed849c7-6e0c-44be-9acf-3b2dc555bbfa";
const terminal = {
  ...owner, appChannelVersion: 26, kind: "browser-actor-operation-completion", started,
} satisfies BrowserActorOperationCompletionV1;

test("operation completions have a closed schema and survive the Backbone wire", () => {
  const validate = new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/operationCompletion" });
  const fault = { ...terminal, fault: "interactive-job.cancelled: Abgebrochen" };
  for (const response of [terminal, fault]) {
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
  ]) {
    expect(validate(response)).toBe(false);
    expect(() => parseBrowserActorOperationCompletionV1(response)).toThrow();
  }
  expect(() => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...terminal, clientInstanceId: "" }))).toThrow();
});

function command(observeOperation = true) {
  let sent!: BrowserActorActionRequestV1;
  const mailbox = new BrowserActorActionMailboxV1(request => { sent = request; });
  const admitted = mailbox.dispatchCommand({ ...owner, appChannelVersion: 26 }, fixture.actionInvocation, fixture.commandViewState, observeOperation);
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
