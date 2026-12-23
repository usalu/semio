/** 🧪️ A replacement an agent's dispatch causes is held until approved, however late it arrives; a person's is not. */
import { describe, expect, test } from "bun:test";

import fixture from "./🧫️fixtures/🧵️follow-up.json" with { type: "json" };
import { agentDispatchAnswerV1, declareAgentDispatchV1, noteShellInputCauseV1, refusesAgentDirectLoadV1, noteShellOperationCauseV1, openAgentWorkV1, refusesAgentReplacementV1, settleShellOperationCauseV1 } from "../🟦️";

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

  test.each(fixture.cases)("$name", (row) => {
    const args = {};
    const inputSeq = row.inputSeq;
    const dispatch = declareAgentDispatchV1(args, row.approved, { expectsLoad: row.expectsLoad });
    noteShellInputCauseV1({ inputSeq, origin: "agent", causedBy: null }, args);
    let close = () => {};
    const seen = row.steps.map((step) => {
      if (step === "start") noteShellOperationCauseV1("plugin", 9, BigInt(inputSeq), inputSeq);
      if (step === "settle") settleShellOperationCauseV1("plugin", 9, BigInt(inputSeq), false);
      if (step === "fail") settleShellOperationCauseV1("plugin", 9, BigInt(inputSeq), true);
      if (step === "open") close = openAgentWorkV1(inputSeq);
      if (step === "close") close();
      const personSeq = inputSeq + 1000;
      if (step === "person-start") {
        noteShellInputCauseV1({ inputSeq: personSeq, origin: "user", causedBy: null }, {});
        noteShellOperationCauseV1("plugin", 9, BigInt(personSeq), personSeq);
      }
      if (step === "person-load") return refusesAgentReplacementV1("plugin", 9, personSeq, BigInt(personSeq), [load]) ? "dropped" : "loaded";
      if (step === "late-load") return refusesAgentReplacementV1("plugin", 9, null, BigInt(inputSeq), [load]) ? "dropped" : "loaded";
      if (step === "direct") return refusesAgentDirectLoadV1("plugin", 9, inputSeq) ? "dropped" : "loaded";
      if (step === "load") return refusesAgentReplacementV1("plugin", 9, inputSeq, undefined, [load]) ? "dropped" : "loaded";
      return dispatch.state();
    });
    expect(seen).toEqual(row.seen);
  });

  test.each(fixture.answers)("$name", async (row) => {
    const args = {};
    const run = declareAgentDispatchV1(args, row.approved);
    noteShellInputCauseV1({ inputSeq: row.inputSeq, origin: "agent", causedBy: null }, args);
    const outcome = row.outcome === "open" ? new Promise<never>(() => {}) : Promise.resolve({ kind: row.outcome, reason: "dispatch-failed" });
    if (row.load) refusesAgentReplacementV1("plugin", 9, row.inputSeq, undefined, [load]);
    expect((await agentDispatchAnswerV1(run, outcome, 5))?.split(":")[0] ?? null).toBe(row.answer);
  });

  test("a held run says when nobody approved it in time, and an approved rerun cancels that", async () => {
    let expired = 0;
    for (const [inputSeq, approveRerun] of [[201, false], [202, true]] as const) {
      const args = {};
      declareAgentDispatchV1(args, false, { key: `run-${inputSeq}`, holdMs: 5 });
      noteShellInputCauseV1({ inputSeq, origin: "agent", causedBy: null }, args);
      expect(refusesAgentReplacementV1("plugin", 1, inputSeq, undefined, [load], () => void (expired += 1))).toBe(true);
      if (approveRerun) declareAgentDispatchV1({}, true, { key: `run-${inputSeq}` });
    }
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(expired).toBe(1);
  });
});
