import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { BrowserActorActionMailboxV1 } from "../🟦️.ts";
import fixture from "./🔣️completion.json";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff";
const base = JSON.parse(readFileSync(`${root}/🧪️tests/🧫️fixtures/🔣️.json`, "utf8"));
const schema = JSON.parse(readFileSync(`${root}/🧬️schema/🔣️.json`, "utf8"));

test("observed operation retains only its exact terminal and delivers it once", async () => {
  const { kind, payload, actionSequence, ...owner } = base.request;
  let sent: any;
  const mailbox = new BrowserActorActionMailboxV1(request => { sent = request; });
  try {
    const pending = mailbox.dispatchCommand(owner, base.actionInvocation, base.commandViewState, true);
    expect(new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/request" })(sent)).toBe(true);
    expect(sent.operationCompletion).toBe(true);
    expect(mailbox.settle({ ...base.acknowledged, ...owner, actionSequence: sent.actionSequence, commit: null, started: fixture.started })).toBe(true);
    const reply = await pending;
    const terminal = { kind: "browser-actor-operation-completion", ...owner, actionSequence: sent.actionSequence, started: fixture.started, fault: fixture.fault };
    expect(mailbox.acceptOperationCompletion({ ...terminal, started: fixture.foreignGeneration })).toBe(false);
    expect(mailbox.acceptOperationCompletion({ ...terminal, activationGeneration: "42" })).toBe(false);
    expect(mailbox.acceptOperationCompletion({ ...terminal, extra: true })).toBe(false);
    expect(mailbox.acceptOperationCompletion(terminal)).toBe(true);
    const received: unknown[] = [];
    mailbox.watchOperationCompletion(reply, value => received.push(value));
    expect(received).toEqual([terminal]);
    expect(mailbox.acceptOperationCompletion(terminal)).toBe(false);
  } finally { mailbox.close("done"); }
});
