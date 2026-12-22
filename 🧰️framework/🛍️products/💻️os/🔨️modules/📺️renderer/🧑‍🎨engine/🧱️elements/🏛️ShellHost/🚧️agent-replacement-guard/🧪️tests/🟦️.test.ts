/** 🧪️ A replacement an agent's dispatch causes is held until approved, however late it arrives; a person's is not. */
import { describe, expect, test } from "bun:test";

import { declareAgentDispatchV1, noteShellInputCauseV1, noteShellOperationCauseV1, refusesAgentReplacementV1 } from "../🟦️";

const load = { loadDocument: { pack: [1], spr: [2] } };
const notice = { notify: { message: "loaded" } };

function agentInput(inputSeq: number, approved: boolean) {
  const args = { exampleId: "a" };
  const dispatch = declareAgentDispatchV1(args, approved);
  noteShellInputCauseV1({ inputSeq, origin: "agent", causedBy: null }, args);
  return dispatch;
}

describe("agent replacement guard", () => {
  test("the dispatch's own batch is held whole, other batches pass", () => {
    const dispatch = agentInput(1, false);
    expect(refusesAgentReplacementV1("plugin", 1, 1, undefined, [notice])).toBe(false);
    expect(dispatch.refused()).toBe(false);
    expect(refusesAgentReplacementV1("plugin", 1, 1, undefined, [notice, load])).toBe(true);
    expect(dispatch.refused()).toBe(true);
  });

  test("a late completion and a later operation origin stay bound to the dispatch", () => {
    agentInput(2, false);
    noteShellOperationCauseV1("plugin", 1, 7n, 2);
    expect(refusesAgentReplacementV1("plugin", 1, null, 7n, [load])).toBe(true);
    expect(refusesAgentReplacementV1("plugin", 1, null, undefined, [{ ...load, operationOrigin: { operation: 7n } }])).toBe(true);
    expect(refusesAgentReplacementV1("plugin", 2, null, 7n, [load])).toBe(false);
  });

  test("a follow-up input, such as a picked file, inherits the cause", () => {
    agentInput(3, false);
    noteShellInputCauseV1({ inputSeq: 4, origin: "user", causedBy: 3 }, {});
    noteShellInputCauseV1({ inputSeq: 5, origin: "guest", causedBy: 4 }, {});
    expect(refusesAgentReplacementV1("plugin", 1, 5, undefined, [load])).toBe(true);
  });

  test("an approved run and a person's own load are applied", () => {
    agentInput(6, true);
    expect(refusesAgentReplacementV1("plugin", 1, 6, undefined, [load])).toBe(false);
    noteShellInputCauseV1({ inputSeq: 7, origin: "user", causedBy: null }, {});
    expect(refusesAgentReplacementV1("plugin", 1, 7, undefined, [load])).toBe(false);
    expect(refusesAgentReplacementV1("plugin", 1, null, 99n, [load])).toBe(false);
  });
});
